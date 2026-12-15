"""Create an additional stream from deterministic combinations of syntax."""
from check import D,read_row
from vectors import packed
import os,subprocess
from pathlib import Path

def generate():
    lib=(D/'rlib').read_text()
    subprocess.run(['rustc','--edition','2021','--test','-O','oracle/edges.rs',
                    '--extern',f'exact_markdown={lib}','-o',D/'gen'],check=True)
    log=D/'generated.fixtures'
    log.write_bytes(b'')
    subprocess.run([D/'gen','--exact','generated'],env=dict(os.environ,LOG=str(log)),check=True)
    count=0
    data=D/'generated.bin'
    with log.open('rb') as f,data.open('wb') as out:
        while header:=f.read(16):
            row=read_row(f,header)
            if f.read(4)!=bytes(4):raise ValueError('unexpected oversize input')
            out.write(packed(row))
            count+=1
    if count!=198656:raise ValueError(count)
    print(count,'vectors from 65536 generated documents')
    return data,str(count)

if __name__=='__main__':
    data,count=generate()
    subprocess.run(["clang","-O3","-ffp-contract=off","-I",D/"k",D/"k/md.c","oracle/replay.c","-o",D/"optimized"],check=True)
    for cmd in [[D/'optimized'],[D/'checked-test'],["node","oracle/wasm.js",D/'md.wasm']]:
        subprocess.run([*cmd,data,"1048576",count],check=True)
