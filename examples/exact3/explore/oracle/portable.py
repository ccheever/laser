"""Locations common to a standalone check and its integration subprocesses."""
import os, re, collections
from pathlib import Path

root = Path.cwd()
actor = root.name == 'actor-api'
name = 'actor' if actor else 'explore'
crate = 'exact-data-actor-api' if actor else 'exact-explore'
target = Path(os.environ.get('CARGO_TARGET_DIR',root/'target')).resolve()
os.environ.setdefault("LASER_CACHE_DIR", str(target/'laser-cache'))
work = target/'k'/name
tree = os.environ.get('RUST_TREE') or os.environ.get('EXACT3_BASE')
rust = Path(tree).resolve() if tree else None
laser = os.environ['LASER']

def prepare(mode):
    global work,rust
    if mode=='k-only': rust=None
    if mode in ('bench', 'k-only'):
        work = work.with_name(name+'-'+mode)
    if mode != 'k-only' and not rust:
        raise SystemExit('Set RUST_TREE to the pinned Exact3 checkout, or use k-only.')
    work.mkdir(parents=True, exist_ok=True)
    os.environ.update(CARGO_NET_OFFLINE='true', PYTHONDONTWRITEBYTECODE='1',
                      CARGO_TARGET_DIR=str(target),CARGO_PROFILE_RELEASE_LTO='false')
    os.environ.setdefault("TMPDIR", str(target))
    if rust:
        os.environ['RUST_TREE']=str(rust)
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
    allowed={'and','or','not','if','return','as_u32','as_u64','fixed_new','as_mut_slice','as_slice','read_u32_le','tail','take','as_u8','as_i64'}
    unknown=set(re.findall(r'\b(\w+)\s*\(',src))-names.keys()-allowed
    assert not unknown,unknown
    assert not re.search(r'\.eq_at\s*\(|\b(?:f32|arena_new|Slice\[i64\]|Arena\[)|\b\d+\.\d+',src)
    # Overestimate stack use by summing all fixed arrays of each function.
    frames=[sum(int(bits)//8*int(n) for bits,n in re.findall(r'FixedArray\[[ui](\d+),\s*(\d+)\]',fn))
            for fn in re.split(r'^(?:pub )?fn ',src,flags=re.M)]
    return dict(definitions=len(names),largest_local_arrays_bytes=max(frames))
