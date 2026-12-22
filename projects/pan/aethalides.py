"""Aethalides ranks a bounded list of basenames on Intel AI Boost, then exits."""
import json
import sys
from pathlib import Path

import numpy as np
import openvino as ov
from tokenizers import Tokenizer

root = Path(__file__).resolve().parent
topic, names = json.loads(sys.stdin.buffer.read())
tokenizer = Tokenizer.from_file(str(root / "tokenizer.json"))
tokenizer.enable_truncation(max_length=32)
tokenizer.enable_padding(length=32)
core = ov.Core()
model = core.read_model(str(root / "openvino_model.xml"))
model.reshape({port: [1, 32] for port in model.inputs})
try:
    net = core.compile_model(model, "NPU", {"CACHE_DIR": str(root / "compiled")})
except RuntimeError:
    # A missing or unwritable cache must not prevent an NPU search.
    net = core.compile_model(model, "NPU")
request = net.create_infer_request()


def embed(text):
    tokens = tokenizer.encode(text)
    mask = np.array([tokens.attention_mask], dtype=np.int64)
    output = request.infer({
        "input_ids": np.array([tokens.ids], dtype=np.int64),
        "attention_mask": mask,
        "token_type_ids": np.zeros_like(mask),
    })[0][0]
    vector = output[mask[0] != 0].mean(axis=0)
    return vector / np.linalg.norm(vector)


query = embed(topic)
scores = [float(embed(Path(name).stem.replace("_", " ").replace("-", " ")) @ query)
          for name in names]
print(json.dumps(sorted(range(len(names)), key=scores.__getitem__, reverse=True)))
