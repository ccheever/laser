import json, os, platform, re, shutil, subprocess, sys, tempfile
from pathlib import Path
from stage import stage
from replay import lit, parser

root = Path.cwd()
env = os.environ
work = Path(env['CARGO_TARGET_DIR']).resolve()/'cli'
laser = env['LASER']
tree = Path(env['RUST_TREE']).resolve()
cargo = ['cargo','test','--offline','--locked','-p','exact-loop']

def run(args, cwd=root, **extra):
    p = subprocess.run(args, cwd=cwd, env=dict(env, **extra), text=True,
                       stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    if p.returncode:
        print(p.stdout[-3500:])
        raise RuntimeError(args)
    return p.stdout

def replay(data):
    result = []
    for j,line in enumerate(data):
        rows,expected = json.loads(line)
        # A truncated prefix must never count as a successful replay.
        assert len(rows)<=32 and len(expected)<=3
        assert all(len(row)==4 for row in rows+expected)
        assert all(0<=row[0]<len(rows) for row in expected)
        text = b''
        words = []
        for name,*cost in rows:
            raw = name.encode()
            words.extend([len(text)<<32|len(raw),*cost])
            text += raw
        result.append(f"""
pub fn test_lo_cli_rank_{j}() -> bool:
	facets no_gc, fuel
	var rows: FixedArray[u64, 128]=fixed_new()
	var totals: FixedArray[u64, 96]=fixed_new()
	var slots: FixedArray[u32, 32]=fixed_new()
	var dst: FixedArray[u64, 12]=fixed_new()
""")
        for i,x in enumerate(words):
            result.append(f'\trows[{i}]={x}')
        result.append(f'\tlet count=lo_cli_rank(text: {lit(text)}, rows: rows.as_slice().take({len(words)}), checked: true, edit slots: slots.as_mut_slice().take_mut({len(rows)}), edit totals: totals.as_mut_slice().take_mut({3*len(rows)}), edit dst: dst.as_mut_slice())')
        result.append(f'\tif count!={len(expected)}: return false')
        for i,x in enumerate(sum(expected,[])):
            result.append(f'\tif dst[{i}]!={x}: return false')
        result.append('\treturn true')
    return '\n'.join(result)+'\n'
