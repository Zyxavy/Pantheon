"""Aethalides ranks filenames or short texts on Intel AI Boost NPU.

Supports one-shot stdin/stdout mode (default) and a warm --daemon NDJSON loop
that exits automatically after AETHALIDES_IDLE_SECS (default 180) idle seconds.
"""
import json
import os
import sys
import threading
import time
from pathlib import Path

import numpy as np
import openvino as ov
from tokenizers import Tokenizer

ROOT = Path(__file__).resolve().parent


class NpuEmbedder:
    def __init__(self, core: ov.Core, length: int, cache_name: str):
        self.length = length
        self.tokenizer = Tokenizer.from_file(str(ROOT / "tokenizer.json"))
        self.tokenizer.enable_truncation(max_length=length)
        self.tokenizer.enable_padding(length=length)
        model = core.read_model(str(ROOT / "openvino_model.xml"))
        model.reshape({port: [1, length] for port in model.inputs})
        cache_dir = str(ROOT / cache_name)
        try:
            net = core.compile_model(model, "NPU", {"CACHE_DIR": cache_dir})
        except RuntimeError:
            # A missing or unwritable cache must not prevent an NPU search.
            net = core.compile_model(model, "NPU")
        self.request = net.create_infer_request()

    def embed(self, text: str) -> np.ndarray:
        tokens = self.tokenizer.encode(text)
        mask = np.array([tokens.attention_mask], dtype=np.int64)
        output = self.request.infer({
            "input_ids": np.array([tokens.ids], dtype=np.int64),
            "attention_mask": mask,
            "token_type_ids": np.zeros_like(mask),
        })[0][0]
        active = output[mask[0] != 0]
        vector = active.mean(axis=0) if len(active) else output.mean(axis=0)
        norm = float(np.linalg.norm(vector))
        return vector / norm if norm > 0.0 else vector


class Engine:
    def __init__(self):
        self.core = ov.Core()
        self.short = NpuEmbedder(self.core, 32, "compiled")
        self._long = None

    def long(self) -> NpuEmbedder:
        if self._long is None:
            self._long = NpuEmbedder(self.core, 128, "compiled_128")
        return self._long

    def rank_filenames(self, topic: str, names: list[str]) -> list[int]:
        query = self.short.embed(topic)
        scores = [
            float(self.short.embed(Path(name).stem.replace("_", " ").replace("-", " ")) @ query)
            for name in names
        ]
        return sorted(range(len(names)), key=scores.__getitem__, reverse=True)

    def rank_texts(self, query_text: str, items: list[str]) -> list[dict]:
        embedder = self.long()
        query = embedder.embed(query_text)
        scored = [
            {"index": idx, "score": round(float(embedder.embed(item) @ query), 4)}
            for idx, item in enumerate(items)
        ]
        scored.sort(key=lambda row: row["score"], reverse=True)
        return scored


def run_daemon() -> None:
    idle_secs = max(15.0, float(os.environ.get("AETHALIDES_IDLE_SECS", "180")))
    engine = Engine()
    state = {"last": time.monotonic(), "busy": False}
    lock = threading.Lock()

    def watchdog() -> None:
        while True:
            time.sleep(5.0)
            with lock:
                if not state["busy"] and (time.monotonic() - state["last"]) >= idle_secs:
                    os._exit(0)

    threading.Thread(target=watchdog, daemon=True).start()

    for raw in sys.stdin:
        line = raw.strip()
        if not line:
            continue
        with lock:
            state["busy"] = True
            state["last"] = time.monotonic()
        t0 = time.monotonic()
        try:
            req = json.loads(line)
            mode = req.get("mode", "filenames")
            if mode == "ping":
                resp = {"ok": True}
            elif mode == "filenames":
                order = engine.rank_filenames(req["topic"], req["names"])
                resp = {"order": order, "worker_ms": round((time.monotonic() - t0) * 1000, 1)}
            elif mode == "texts":
                ranked = engine.rank_texts(req["query"], req["items"])
                resp = {"ranked": ranked, "worker_ms": round((time.monotonic() - t0) * 1000, 1)}
            else:
                resp = {"error": f"Unknown mode: {mode}"}
        except Exception as exc:
            resp = {"error": str(exc)}
        finally:
            with lock:
                state["busy"] = False
                state["last"] = time.monotonic()
        sys.stdout.write(json.dumps(resp) + "\n")
        sys.stdout.flush()


def run_oneshot() -> None:
    payload = json.loads(sys.stdin.buffer.read())
    engine = Engine()
    if isinstance(payload, list):
        topic, names = payload
        print(json.dumps(engine.rank_filenames(topic, names)))
    elif isinstance(payload, dict) and payload.get("mode") == "texts":
        print(json.dumps({"ranked": engine.rank_texts(payload["query"], payload["items"])}))
    else:
        raise ValueError("Expected [topic, names] or {mode:'texts', query, items}")


if __name__ == "__main__":
    if "--daemon" in sys.argv[1:]:
        run_daemon()
    else:
        run_oneshot()
