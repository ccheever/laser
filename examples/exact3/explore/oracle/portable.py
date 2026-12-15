"""Locations common to a standalone check and its integration subprocesses."""
import os, shutil, re, collections
from pathlib import Path

root = Path.cwd()
actor = root.name == 'actor-api'
name = 'actor' if actor else 'explore'
crate = 'exact-data-actor-api' if actor else 'exact-explore'
target = Path(os.environ['CARGO_TARGET_DIR']).resolve()
work = target/'k'/name
rust = Path(os.environ['RUST_TREE']).resolve() if os.environ.get('RUST_TREE') else None
laser = os.environ['LASER']

def prepare(mode):
    global work
    if mode in ('bench', 'k-only'):
        work = work.with_name(name+'-'+mode)
    if mode != 'k-only' and not rust:
        raise SystemExit('Set RUST_TREE to the pinned Exact3 checkout, or use k-only.')
    work.mkdir(parents=True, exist_ok=True)
    os.environ.update(CARGO_NET_OFFLINE='true', PYTHONDONTWRITEBYTECODE='1',
                      CARGO_TARGET_DIR=str(target))
    os.environ.setdefault("TMPDIR", str(target))
    if rust:
        os.environ['RUST_TREE']=str(rust)
    # Darwin's system ar rejects rcsD. Prefer LLVM's deterministic archiver.
    ar = shutil.which('llvm-ar')
    if ar:
        tool_dir = work/'bin'
        tool_dir.mkdir(exist_ok=True)
        link = tool_dir/'ar'
        if not link.is_symlink() or link.resolve()!=Path(ar).resolve():
            link.unlink(missing_ok=True)
            link.symlink_to(ar)
        os.environ['PATH']=str(tool_dir)+os.pathsep+os.environ['PATH']
    return work

def display(text):
    paths={str(target):'$CARGO_TARGET_DIR',str(root):'$CRATE',
           str(Path(__file__).parent):'$EXPLORE_ORACLE',laser:'$LASER'}
    if rust:
        paths[str(rust)]='$RUST_TREE'
    for path in sorted(paths,key=len,reverse=True):
        text=text.replace(path,paths[path])
    return text

def audit(raw):
    # The compiler can silently lower an unresolved name or a dynamic
    # eq_at argument to a constant. Only allow the builtins used here.
    src=re.sub(r'b"(?:[^"\\]|\\.)*"|//.*','',raw)
    names=collections.Counter(re.findall(r'^(?:pub )?(?:fn|const|record|sum|owner) (\w+)',src,re.M))
    dupe=[n for n,v in names.items() if v>1]
    assert not dupe,dupe
    allowed={'and','or','not','if','return','as_u32','as_u64','fixed_new','as_mut_slice','as_slice','read_u32_le'}
    unknown=set(re.findall(r'\b(\w+)\s*\(',src))-names.keys()-allowed
    assert not unknown,unknown
    assert not re.search(r'\.eq_at\s*\(|\b(?:f32|arena_new|Slice\[i64\]|Arena\[)|\b\d+\.\d+',src)
    # Overestimate stack use by summing all fixed arrays of each function.
    frames=[sum(int(bits)//8*int(n) for bits,n in re.findall(r'FixedArray\[[ui](\d+),\s*(\d+)\]',fn))
            for fn in re.split(r'^(?:pub )?fn ',src,flags=re.M)]
    return dict(definitions=len(names),largest_local_arrays_bytes=max(frames))
