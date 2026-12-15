from pathlib import Path
import struct
from run import join, tmp
from sizing_check import sources

def source():
    return join(sources+['vendor/layout/api/lengths/positioned.lsrk','shared/alignment.lsrk']+["flow/"+s for s in Path("flow/SOURCES").read_text().splitlines()]+["flow/oracle/replay.lsrk"])

def delta(old, row):
    changed=[struct.pack("<BI",i,v) for i,v in enumerate(row) if old[i]!=v]
    return bytes([len(changed)])+b"".join(changed)

def chunks(rows,n=96):
    align=[r for r in rows if len(r)==52]
    for i in range(0,len(align),n*4):
        yield b"".join(b"\0"+r for r in align[i:i+n*4])
    relative=[r for r in rows if len(r) not in (52,1416)]
    for i in range(0,len(relative),n//2):
        yield b"".join(b"\2"+struct.pack("<I",len(r)-12)+r for r in relative[i:i+n//2])
    child=sorted((r for r in rows if len(r)==1416),key=lambda r:r[:4]+r[300:308]+r)
    for i in range(0,len(child),n):
        prior=result=[0]*177
        buf=bytearray()
        for r in child[i:i+n]:
            words=struct.unpack("<354I",r)
            a,b=words[:177],words[177:]
            buf.extend(b"\1"+delta(prior,a)+delta(result,b))
            prior,result=a,b
        yield bytes(buf)
