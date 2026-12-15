"""Use independent Rust outputs for edge cases before fault injection."""
from check import D, read_row
from vectors import packed, minimum
import os
import subprocess
from pathlib import Path


def check_edges():
    raw=D/'edges.fixtures'
    raw.write_bytes(b'')
    libs=list((Path(os.environ['CARGO_TARGET_DIR'])/'release/deps').glob('libexact_markdown*.rlib'))
    lib=max(libs, key=lambda path:path.stat().st_mtime_ns)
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
    if count<90:raise ValueError('incomplete boundary cases')
    if batch:jobs.append((capacity,bytes(batch)))
    src=D/'edges.lsrk'
    with src.open('w') as f:
        f.write((D/'md.lsrk').read_text()+'\n')
        f.write(Path('oracle/negative.lsrk').read_text())
        for i,(size,data) in enumerate(jobs):
            literal=''.join('\\x%02x'%b for b in data)
            f.write(f'\npub fn test_md_edge_{i}() -> u32:\n\tfacets no_gc, fuel\n\tvar w: FixedArray[u8,{size}]=fixed_new()\n\treturn md_replay(data: b"{literal}", edit w: w.as_mut_slice())\n')
    expected=len(jobs)+5
    p=subprocess.run([os.environ['LASER'],'test',src],capture_output=True,text=True)
    (D/'edges.log').write_text(p.stdout+p.stderr)
    print(p.stdout[-850:].replace(str(D),"$D"),p.stderr[-300:])
    if p.returncode or f': {expected}/{expected} passed' not in p.stdout:
        raise SystemExit('boundary tests failed')
    print('matched',count,'additional Rust boundaries in',len(jobs),'batches and five K misuse tests')
    (D/'edge-count').write_text(str(count))
    stream=D/'edges.bin'
    stream.write_bytes(b''.join(data for _,data in jobs))
    words=max(size for size,_ in jobs)//4
    subprocess.run(['node','oracle/wasm.js',D/'md.wasm',stream,str(words),str(count)],check=True)
    subprocess.run([D/'checked-test',stream,str(words),str(count)],check=True)
