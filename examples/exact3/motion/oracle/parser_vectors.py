"""Project the existing Rust captures onto the fields promised to contract.

The full motion check first reharvests both files and compares every byte.
This reader also works in a kmutate copy with no Rust tree.
"""
import gzip
from pathlib import Path
import struct


class Capture:
    def __init__(self,entry):
        self.data=gzip.decompress(Path("oracle",entry+".bin.gz").read_bytes())
        self.at=0

    def take(self,n):
        value=self.data[self.at:self.at+n]
        assert len(value)==n
        self.at+=n
        return value

    def byte(self):
        return self.take(1)[0]

    def count(self):
        return int.from_bytes(self.take(4),"little")

    def text(self):
        return self.take(self.count())

    def numbers(self):
        return self.take(8*self.count())

    def rule(self):
        name=self.text()
        fields=self.take(6*8)
        curve=self.numbers()
        return item(0xffffffff,curve[:8],fields[:16],name)


def string(s):
    return struct.pack('<I',len(s))+s


def item(prop,timing,times,name):
    return struct.pack('<II',prop,int(struct.unpack('<d',timing)[0]))+times+string(name)


def records():
    counts=dict(transition=0,animation=0,slots=0,easing=0)
    styles=bytearray()
    slots=bytearray()
    r=Capture("parse")
    while r.at<len(r.data):
        counts["transition"]+=1
        styles+=bytes([0])+string(r.text())
        error=r.byte()
        styles.append(error)
        if error:
            r.text()
        else:
            n=r.byte()
            styles.append(n)
            for _ in range(n):
                row=r.numbers()
                prop=int(struct.unpack('<d',row[:8])[0])
                styles+=item(prop,row[24:32],row[8:24],b"")
    r=Capture("animation_parse")
    while r.at<len(r.data):
        start=r.at
        op=r.byte()
        if op==0:
            counts["animation"]+=1
            styles+=bytes([1])+string(r.text())
            error=r.byte()
            styles.append(error)
            if error:
                r.text()
            else:
                r.text() # Serialized CSS
                n=r.count()
                styles.append(n)
                for _ in range(n):
                    styles+=r.rule()
        elif op==1: # Skip keyframe bodies after reading their complete rows.
            r.text()
            if r.byte():
                r.text()
            else:
                r.text()
                for _ in range(r.count()):
                    r.take(8)
                    r.numbers()
                    r.take((r.count()+r.count())*6*8)
        elif op==2: # A longhand with before and after animations
            r.text()
            r.text()
            r.rule()
            if r.byte():
                r.text()
            r.rule()
        elif op==3:
            counts["slots"]+=1
            for _ in range(r.count()):
                r.text()
            r.byte()
            slots+=r.data[start:r.at]
        elif op==4:
            counts["easing"]+=1
            r.text()
            r.byte()
            slots+=r.data[start:r.at]
        elif op in (5,6):
            r.byte()
            for _ in range(1 if op==5 else 3):
                r.text()
        else:
            raise AssertionError((start,op))
    assert min(counts.values())>0,counts
    return counts,styles,slots


def replay():
    counts,styles,slots=records()
    counts["computed"],extra=computed()
    slots+=extra
    source=Path("oracle/parser_vectors.lsrk").read_text()
    for key,data in (("STYLE",styles),("SLOTS",slots)):
        token="__"+key+"_BYTES__"
        assert source.count(token)==1
        source=source.replace(token,"".join("\\x%02x"%b for b in data))
    return counts,source


def computed():
    data=gzip.decompress(Path("oracle/contract_slots.txt.gz").read_bytes())
    packed=bytearray()
    for line in data.splitlines():
        if line.startswith(b"F "):
            _,bits,role,ok=line.split()
            packed+=struct.pack('<BIBB',5,int(bits),int(role),int(ok))
        elif line.startswith(b"T "):
            _,bits,role,word=line.split(b" ",3)
            packed+=struct.pack('<BIB',6,int(bits),int(role))+string(word)
        elif line.startswith(b"N "):
            _,bits,word=line.split(b" ",2)
            packed+=bytes([7])+string(word)+struct.pack("<Q",int(bits))
        else:
            tag,ok,word=line.split(b" ",2)
            assert tag==b"E"
            packed+=bytes([4])+string(word)+bytes([int(ok)])
    return len(data.splitlines()),packed
