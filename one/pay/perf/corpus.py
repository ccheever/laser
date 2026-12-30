"""Fixed public runtime inputs, independent first-match oracle, and caller texts.

@ref LLP 0068.037.000#what-to-measure — freeze cases before candidate timing.
"""
from pathlib import Path
import hashlib
import json
import struct
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[3]


def expected(data, start):
    return next((i for i in range(start,len(data)) if data[i] in (34,92) or data[i]<32),len(data))


def make_case(length,start,positions,marker):
    data=bytearray(b'a'*length)
    if start: data[0]=34
    for at in positions:
        if start<=at<length:data[at]=marker
    return bytes(data),start


def generate(dest):
    dest=Path(dest);dest.mkdir(parents=True,exist_ok=True)
    bundles={}
    for name,lengths in [('short',[0,7,15,16,17,31,32,33]),('long_absent',[256,4096]),('boundaries',[15,16,17,31,32,33,64])]:
        cases=[]
        for length in lengths:
            for start in (0,1,7,15):
                if start>length:continue
                if name=='long_absent':cases.append(make_case(length,start,[],0));continue
                offsets=(0,length-start-1) if name=='short' else (0,15,16,31,32,length-start-1)
                cases.append(make_case(length,start,[],0))
                for offset in offsets:
                    if not 0<=offset<length-start:continue
                    for marker in (34,92,0,31):
                        cases.append(make_case(length,start,[start+offset,length-1],marker))
        path=dest/('scan_'+name)
        content=struct.pack('<I',len(cases))+b''.join(struct.pack('<III',len(data),start,expected(data,start))+data for data,start in cases)
        path.write_bytes(content)
        bundles[name]=dict(cases=len(cases),bytes=len(content),sha256=hashlib.sha256(content).hexdigest())
    texts=dest/'texts';texts.mkdir(exist_ok=True)
    subprocess.run([sys.executable,'-B',str(ROOT/'one/json/race/texts.py'),str(texts)],check=True,capture_output=True)
    # Failure classification is the same; numerical fault codes need not match Rust.
    invalid={'invalid_control':b'["aaaa\x01bbbb"]','invalid_escape':b'["aaaa\\qbbbb"]','invalid_tail':b'["'+b'a'*4096}
    for name,data in invalid.items():(texts/name).write_bytes(data)
    documents={p.name:dict(bytes=p.stat().st_size,sha256=hashlib.sha256(p.read_bytes()).hexdigest()) for p in texts.iterdir()}
    return dict(scan=bundles,documents=documents)
