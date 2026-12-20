"""Extra evidence on the saved frame and tuned Rust control. Darwin Arm64."""
import json
import re
import struct
from compare import O4, OUT, WORK, build, command, save


def section(headers, name):
    s = headers.split("sectname "+name+"\n",1)[1].split("flags",1)[0]
    assert "segname __TEXT\n" in s
    return [int(re.search(r"\b"+k+r"\s+(\w+)",s)[1],0) for k in ("addr","size","offset")]


def frame(words):
    # add x29, sp, #imm and sub sp, sp, #imm, both unshifted
    a,b = words[6:8]
    assert a & 0xffc003ff == 0x910003fd and b & 0xffc003ff == 0xd10003ff
    return ((a >> 10) & 4095) + ((b >> 10) & 4095)


def parser(exe, raw, headers, leaf):
    base,size,pos = section(headers,"__text")
    nm = command("nm","-n",exe)
    symbols = [(int(at,16),sym) for at,sym in re.findall(r"^([0-9a-f]+) [tT] (\S+)$",nm,re.M)]
    starts = [at for at,s in symbols if s.endswith("Parser11parse_value")]
    start, = starts
    end = min(at for at,_ in symbols if at>start)
    assert base<=start<end<=base+size and start+32<=end
    assert all(start+32<int(site,16)<end for site in leaf["bl"])
    words = struct.unpack_from("<8I",raw,pos+start-base)
    assert frame(words)==752
    assert frame([*words[:7],words[7]^(1<<10)])!=752
    return dict(start=hex(start),prologue=[hex(w) for w in words],distance=frame(words))


def tuned(raw, headers, leaf, reference):
    # Pinned prior interval differs only in three relocated LDR Q
    # offsets. Validate the literal itself at each linked address.
    addr = int(leaf["address"],16)
    actual = bytes.fromhex(leaf["hex"])
    assert len(actual)==len(reference)==1056
    base,size,offset = section(headers,"__const")
    literal = bytes([0,0,34,0,0,0,0,0,0,0,0,0,92,0,0,31])
    witnesses = []
    for i,((a,),(b,)) in enumerate(zip(struct.iter_unpack("<I",actual),struct.iter_unpack("<I",reference))):
        if i not in (14,54,104):
            assert a==b
            continue
        mask = 4095<<10
        assert a&~mask==b&~mask and a>>22==0x3dc00000>>22
        page, = struct.unpack_from("<I",actual,(i-1)*4)
        assert page&0x9f000000==0x90000000 and page&31 == (a>>5)&31 != 31
        imm = ((page>>5)&0x7ffff)*4 + ((page>>29)&3)
        pc = addr+4*(i-1)
        slot = (pc&~4095)+(((imm^0x100000)-0x100000)<<12)+((a>>10)&4095)*16
        assert base<=slot<=base+size-16
        assert raw[offset+slot-base:offset+slot-base+16]==literal
        witnesses.append(dict(word=i,load=hex(a),slot=hex(slot),literal=literal.hex()))
    return witnesses


def record():
    rows = json.loads((OUT/"build.json").read_text())
    reference = json.loads((O4/"next/isolated/results/build.json").read_text())
    evidence = {}
    for key,info in rows.items():
        if not key.startswith(("k_","matched_","tuned_")):
            continue
        exe = WORK/key
        assert build.digest(exe)==info["sha256"]
        headers = command("otool","-l",exe)
        raw = exe.read_bytes()
        leaf = info["leaf"]
        base,size,offset = section(headers,"__text")
        i = int(leaf["address"],16)-base
        data = bytes.fromhex(leaf["hex"])
        assert 0<=i<=size-len(data) and raw[offset+i:offset+i+len(data)]==data
        if key.startswith("tuned_"):
            old = bytes.fromhex(reference[key]["linked"]["json"]["bytes_hex"])
            evidence[key] = tuned(raw,headers,leaf,old)
        else:
            evidence[key] = parser(exe,raw,headers,leaf)
    assert len(evidence)==6
    save(OUT/"link.json",evidence)


if __name__=="__main__":
    record()
