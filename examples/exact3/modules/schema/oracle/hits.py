"""Witness calls made by each independent adapter process after its K call."""
import json, os, re, tempfile
from pathlib import Path


def instrument(d, exports):
    seen=set()
    def mark(m):
        name=m[1]
        seen.add(name)
        return m[0]+'''
    if let Some(dir) = std::env::var_os("SCHEMA_HITS") {
        std::fs::write(std::path::Path::new(&dir).join("'''+name+'''"), b"1").unwrap();
    }'''
    text=(d/'schema.rs').read_text()
    pattern=r'(?m)^    let st = unsafe \{ laser_ms_(\w+)\(.*\n    LaserError::from_status\(st\)\?;'
    code,count=re.subn(pattern,mark,text)
    assert seen==exports and count==len(exports)
    (d/'witness.rs').write_text(code)


class MissingK(RuntimeError):
    pass


def observed(d, invoke, *args):
    # Neither a previous run, direct vector calls nor a different package
    # can populate this invocation's empty directory.
    with tempfile.TemporaryDirectory(dir=d,prefix='calls-') as tmp:
        os.environ['SCHEMA_HITS']=tmp
        try:
            result=invoke(*args)
        finally:
            del os.environ['SCHEMA_HITS']
        hits=sorted(p.name for p in Path(tmp).iterdir() if p.read_bytes()==b'1')
    return result,hits


def require_hits(label,hits):
    if not hits:
        raise MissingK(f'{label} returned without executing K')
    required=json.loads(Path(__file__).with_name("required.json").read_text())
    missing=set(required[label])-set(hits)
    if missing:
        raise MissingK(f'{label} skipped K entries {sorted(missing)}')
    print(label,'used',','.join(hits),flush=True)
    return hits
