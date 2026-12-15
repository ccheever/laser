"""Refuse drift in both Rust projections and private K frames."""
from pathlib import Path
import gzip
root=Path(__file__).parent
for name in ['answers.sha256','corpus.sha256']:
    if (root/name).read_bytes()!=Path(name).read_bytes():
        raise SystemExit(f'changed {name}, compare with original Rust before updating')
for name in ['inputs.bin','expected','trace.bin']:
    if gzip.decompress((root/(name+'.gz')).read_bytes())!=Path(name).read_bytes():
        raise SystemExit(f'changed {name}')
