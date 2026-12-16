#!/usr/bin/env python3
"""Keep the same verified translation unit for the Rust wasm link."""
import os, subprocess, sys
from pathlib import Path

source=sys.stdin.buffer.read()
Path(os.environ["K_WASM_C"]).write_bytes(source)
sys.exit(subprocess.run([os.environ["PORT_CLANG"],*sys.argv[1:]],input=source).returncode)
