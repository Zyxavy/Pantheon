"""Calypso: local CPU RAG specialist (EmbeddingGemma 300M + BGE-Reranker-v2-M3 via llama.cpp)."""

from __future__ import annotations

import argparse
import json
import math
import pathlib
import socket
import subprocess
import sys
import time
import urllib.request


def find_free_port() -> int:
    with socket.socket(socket.AF_INET, socket.SOCK_STREAM) as s:
        s.bind(("127.0.0.1", 0))
        return s.getsockname()[1]


def wait_health(port: int, proc: subprocess.Popen, timeout: float = 60.0) -> None:
    deadline = time.monotonic() + timeout
    url = f"http://127.0.0.1:{port}/health"
    while time.monotonic() < deadline:
        if proc.poll() is not None:
            raise RuntimeError(f"llama-server exited early with code {proc.returncode}")
        try:
            with urllib.request.urlopen(url, timeout=1.5) as resp:
                data = json.loads(resp.read().decode("utf-8"))
                if data.get("status") == "ok":
                    return
        except Exception:
            time.sleep(0.25)
    raise RuntimeError("Timed out waiting for llama-server health check.")


def post_json(port: int, path: str, payload: dict) -> dict:
    req = urllib.request.Request(
        f"http://127.0.0.1:{port}{path}",
        data=json.dumps(payload).encode("utf-8"),
        headers={"Content-Type": "application/json"},
        method="POST",
    )
    with urllib.request.urlopen(req, timeout=120) as resp:
        return json.loads(resp.read().decode("utf-8"))


def run_ephemeral_server(server_exe: pathlib.Path, model_path: pathlib.Path, extra_args: list[str], fn):
    port = find_free_port()
    cmd = [
        str(server_exe),
        "--model", str(model_path),
        "--host", "127.0.0.1",
        "--port", str(port),
        "--threads", "3",
        "--ctx-size", "2048",
        "--load-mode", "none",
        *extra_args,
    ]
    proc = subprocess.Popen(
        cmd,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
        creationflags=getattr(subprocess, "CREATE_NO_WINDOW", 0),
    )
    try:
        wait_health(port, proc)
        return fn(port)
    finally:
        proc.terminate()
        try:
            proc.wait(timeout=5)
        except subprocess.TimeoutExpired:
            proc.kill()


def cosine(a: list[float], b: list[float]) -> float:
    dot = sum(x * y for x, y in zip(a, b))
    na = math.sqrt(sum(x * x for x in a))
    nb = math.sqrt(sum(y * y for y in b))
    return dot / (na * nb) if na and nb else 0.0


def main() -> int:
    root = pathlib.Path(__file__).resolve().parents[2]
    server_exe = root / "runtime" / "llama-server.exe"
    embed_model = root / "tools" / "rag" / "embeddinggemma-300M-Q8_0.gguf"
    rerank_model = root / "tools" / "rag" / "bge-reranker-v2-m3-Q4_K_M.gguf"

    parser = argparse.ArgumentParser(description="Calypso local CPU embedding and reranking CLI.")
    sub = parser.add_subparsers(dest="cmd", required=True)

    p_embed = sub.add_parser("embed", help="Rank candidate texts by cosine similarity to a query.")
    p_embed.add_argument("query", help="Search query")
    p_embed.add_argument("documents", nargs="+", help="Candidate strings to rank")

    p_rerank = sub.add_parser("rerank", help="Rerank candidate texts with Jina Reranker v3.")
    p_rerank.add_argument("query", help="Search query")
    p_rerank.add_argument("documents", nargs="+", help="Candidate strings to rerank")
    p_rerank.add_argument("--top", type=int, default=5, help="Number of top results to return")

    args = parser.parse_args()
    if not server_exe.is_file():
        print(f"Missing llama-server.exe at {server_exe}", file=sys.stderr)
        return 1

    if args.cmd == "embed":
        if not embed_model.is_file():
            print(f"Missing embedding model at {embed_model}", file=sys.stderr)
            return 1

        def _do_embed(port: int):
            inputs = [args.query, *args.documents]
            res = post_json(port, "/v1/embeddings", {"input": inputs})
            vecs = [item["embedding"] for item in sorted(res["data"], key=lambda x: x["index"])]
            q_vec = vecs[0]
            scored = [
                {"index": i, "score": round(cosine(q_vec, vecs[i + 1]), 4), "document": doc}
                for i, doc in enumerate(args.documents)
            ]
            scored.sort(key=lambda x: x["score"], reverse=True)
            return scored

        out = run_ephemeral_server(server_exe, embed_model, ["--embedding", "--pooling", "mean"], _do_embed)
        print(json.dumps(out, ensure_ascii=False, indent=2))
        return 0

    if args.cmd == "rerank":
        if not rerank_model.is_file():
            print(f"Missing reranker model at {rerank_model}", file=sys.stderr)
            return 1

        def _do_rerank(port: int):
            res = post_json(
                port,
                "/v1/rerank",
                {"query": args.query, "documents": args.documents, "top_n": min(args.top, len(args.documents))},
            )
            results = res.get("results", [])
            out_items = []
            for item in results:
                idx = item["index"]
                out_items.append({
                    "index": idx,
                    "score": round(float(item["relevance_score"]), 4),
                    "document": args.documents[idx],
                })
            return out_items

        out = run_ephemeral_server(server_exe, rerank_model, ["--reranking"], _do_rerank)
        print(json.dumps(out, ensure_ascii=False, indent=2))
        return 0

    return 1


if __name__ == "__main__":
    raise SystemExit(main())
