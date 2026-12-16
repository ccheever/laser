"""Regenerate observations explicitly. The gate only compares."""
import toolchain
from group import compile_oracle, run, lzma
from source import folder, modules, support, read

exe=compile_oracle('ledger_vectors',support()+read('vectors'),modules)
data=run(exe)
(folder/'cases.jsonl.xz').write_bytes(lzma.compress(data))
print(len(data.splitlines()), 'observations')
