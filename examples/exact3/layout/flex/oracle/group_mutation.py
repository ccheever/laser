"""Run one mutated source tree with fresh local Wasm output."""
import os
import sys
import tempfile

scratch=tempfile.TemporaryDirectory(dir=os.environ["CARGO_TARGET_DIR"])
os.environ["CARGO_TARGET_DIR"]=scratch.name
from groups import replay
from pathlib import Path

if __name__=="__main__":
    replay(sys.argv[1],Path(sys.argv[2]).read_bytes(),True)
