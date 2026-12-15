import json
import lzma
import os
import sys
from pathlib import Path
import subprocess

BASE=Path(__file__).resolve().parents[1]
ROOT=Path(os.environ['RUST_TREE'])
OUT=Path(os.environ['TMPDIR'])
sys.path.insert(0,os.environ.get('LC_PARENT',str(BASE.parent/'oracle')))
from workspace import tree,put

def harvest():
    recording=tree('inputs')
    src=recording/'layout/corpus/src/controls'
    ref=ROOT/'layout/corpus/src/controls'
    put(src/'mod.rs',(ref/'mod.rs').read_bytes()+b'\nmod lc_tap;\n')
    put(src/'lc_tap.rs',(BASE/'oracle/record.rs').read_bytes()+b'\n'+(BASE/'oracle/events.rs').read_bytes()+b'\n'+(BASE/'oracle/tree.rs').read_bytes())
    from observe import observe
    observe(src,ref)
    trace=OUT/'events.jsonl'
    columns=OUT/'columns.jsonl'
    trace.unlink(missing_ok=True)
    put(src/'paragraph_edges.rs',(ref/'paragraph_edges.rs').read_bytes()+b'\npub(super) fn lc_cases(p:bool)->Vec<(String,Node)>{if p {placed()} else { cases() }}\n')
    raw=OUT/'original.jsonl'
    raw.unlink(missing_ok=True)
    digests=OUT/'digests.jsonl'
    cmd=['cargo','test','--offline','--locked','--target-dir',str(OUT/'reference'),'--bin','exact-layout-corpus','-p','exact-layout-corpus','--','--test-threads=1','lc_original_','controls::paragraph_runs::','controls::text_properties::']
    subprocess.run(cmd,cwd=recording,env={**os.environ,'LC_CASES':str(raw),'LC_DIGESTS':str(digests),'LC_EVENTS':str(trace),'LC_COLUMNS':str(columns)},check=True)
    expected=BASE/'oracle/digests.jsonl.xz'
    if not expected.exists() and __name__=='__main__': expected.write_bytes(lzma.compress(digests.read_bytes()))
    assert digests.read_bytes()==lzma.decompress(expected.read_bytes())
    expected=BASE/'oracle/events.jsonl.xz'
    if not expected.exists() and __name__=='__main__': expected.write_bytes(lzma.compress(trace.read_bytes()))
    assert trace.read_bytes()==lzma.decompress(expected.read_bytes())
    expected=BASE/'oracle/columns.jsonl.xz'
    if not expected.exists() and __name__=='__main__': expected.write_bytes(lzma.compress(columns.read_bytes()))
    assert columns.read_bytes()==lzma.decompress(expected.read_bytes())
    return raw.read_bytes()

if __name__=='__main__':
    values=harvest()
    dest=BASE/'oracle/cases.jsonl.xz'
    if not dest.exists(): dest.write_bytes(lzma.compress(values))
    assert values==lzma.decompress(dest.read_bytes())
    print(len(values.splitlines()),'Rust cases')
