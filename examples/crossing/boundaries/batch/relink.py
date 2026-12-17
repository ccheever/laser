#!/usr/bin/env python3
"""Use the same Rust LTO result for four orders of the seven K archives."""
import subprocess
import sys

args = sys.argv[1:]
indices = [i for i, s in enumerate(args) if s.endswith("/lib.a")]
assert len(indices) == 7
libs = [args[i] for i in indices]
out = args.index("-o")+1
target = args[out]
for i, order in enumerate([libs, libs[::-1], libs[3:]+libs[:3], libs[::2]+libs[1::2]]):
    for index, item in zip(indices, order):
        args[index] = item
    args[out] = target if i == 0 else f"order{i}"
    subprocess.run(["cc", *args], check=True)
