"""Offline b3 paths; b0/b1 are read-only inputs. No bytecode in reused pins."""
import sys
sys.dont_write_bytecode = True
from pathlib import Path
import os
import json
import hashlib
sys.path.insert(0, str(Path(__file__).resolve().parent.parent))
import protocol
HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]
WORK = Path.home()/'projects/laser-lanes/_src/b3'
B0 = WORK.parent/'b0'
B1 = WORK.parent/'b1'
RESULTS = HERE/'results'
FIX = WORK/'fixtures'
PYTHON = B0/'bench/tile/.venv/bin/python'
MODEL = B0/'models/gguf/Llama-3.2-1B-Instruct-Q4_0.gguf'
ENV = dict(os.environ, CARGO_TARGET_DIR=str(WORK/'target'), PYTHONDONTWRITEBYTECODE='1')
locked = protocol.locked

def run(argv, output, **kwargs):
    return protocol.run(argv, RESULTS/output, cwd=WORK, env=kwargs.pop('env', ENV), **kwargs)

def save(path, data):
    path.write_text(json.dumps(data, indent=2)+'\n')

def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()
