"""Use independent Rust outputs for edge cases before fault injection."""
from check import D, read_row
from vectors import packed, minimum
import os
import subprocess
from pathlib import Path


def capture_edges():
    raw=D/'edges.fixtures'
    raw.write_bytes(b'')
    lib=(D/'rlib').read_text()
    subprocess.run(['rustc','--edition','2021','--test','-O','oracle/edges.rs',
                    '--extern',f'exact_markdown={lib}','-o',D/'edges'],check=True)
    subprocess.run([D/'edges','--exact','edges'],env=dict(os.environ,LOG=str(raw)),check=True)
    count=0
    jobs=[]
    batch=bytearray()
    capacity=cost=0
    with raw.open('rb') as f:
        while header:=f.read(16):
            row=read_row(f,header)
            if f.read(4)!=bytes(4):raise ValueError('unexpected companion')
            if batch and cost+len(row[5])+256>4000:
                jobs.append((capacity,bytes(batch)))
                batch.clear()
                capacity=cost=0
            batch.extend(packed(row))
            cost+=len(row[5])+256
            capacity=max(capacity,minimum(row))
            count+=1
    if count<99:raise ValueError('incomplete boundary cases')
    if batch:jobs.append((capacity,bytes(batch)))
    (D/'edge-count').write_text(str(count))
    stream=D/'edges.bin'
    stream.write_bytes(b''.join(data for _,data in jobs))
    return jobs,count

def check_edges():
    jobs,count=capture_edges()
    stream=D/'edges.bin'
    src=D/'edges.lsrk'
    with src.open('w') as f:
        f.write((D/'md.lsrk').read_text()+'\n')
        for test in ['oracle/negative.lsrk','oracle/vendor_test.lsrk','video_test.lsrk','oracle/guards.lsrk']:
            f.write(Path(test).read_text()+'\n')
        for i,(size,data) in enumerate(jobs):
            literal=''.join('\\x%02x'%b for b in data)
            f.write(f'\npub fn test_md_edge_{i}() -> u32:\n\tfacets no_gc, fuel\n\tvar w: FixedArray[u32,{size//4}]=fixed_new()\n\treturn md_replay(data: b"{literal}", edit w: w.as_mut_slice())\n')
    private=11+Path('oracle/guards.lsrk').read_text().count('pub fn test_md_')
    expected=len(jobs)+private
    p=subprocess.run([os.environ['LASER'],'test',src],capture_output=True,text=True)
    (D/'edges.log').write_text(p.stdout+p.stderr)
    print(p.stdout[-850:].replace(str(D),"$D"),p.stderr[-300:])
    if p.returncode or f': {expected}/{expected} passed' not in p.stdout:
        raise SystemExit('boundary tests failed')
    print('matched',count,'additional Rust boundaries in',len(jobs),'batches and',private,'private checks')
    words=max(size for size,_ in jobs)//4
    subprocess.run(['node','oracle/wasm.js',D/'md.wasm',stream,str(words),str(count)],check=True)
    subprocess.run([D/'checked-test',stream,str(words),str(count)],check=True)
