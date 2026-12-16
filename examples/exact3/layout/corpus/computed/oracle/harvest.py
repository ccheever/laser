"""Regenerate only with the original Rust modules and harness additions."""
from group import compile_oracle, run, lzma
from source import modules, folder
exe=compile_oracle("computed_vectors",(folder/"vectors.rs").read_text(),modules)
fresh=run(exe)
(folder/"cases.jsonl.xz").write_bytes(lzma.compress(fresh))
