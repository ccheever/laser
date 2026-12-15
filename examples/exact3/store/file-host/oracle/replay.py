from pathlib import Path
import struct

tags = "unit light constant options record admit service match fault tally draw latch publish transfer account stream metadata read_event control".split()
widths = [1, 3, 2, 2, 3, 10, 38, 4, 9, 9, 4, 9, 17, 20, 14, 12, 4, 7, 14]


def encode(n):
    if n < 254:
        return bytes([n])
    if n < 2**32:
        return struct.pack("<BI", 254, n)
    return struct.pack("<BQ", 255, n)


def test(i, data, expr):
    literal = 'b"' + ''.join(f'\\x{b:02x}' for b in data) + '"'
    return (f"@export_abi\npub fn test_fh_case_{i}() -> bool:\n\tfacets no_gc, fuel\n"
            f"\treturn {expr.replace('DATA',literal)}\n")


def tests(rows):
    code = [Path("core/oracle/replay.lsrk").read_text()+"\n"+Path("core/oracle/publication.lsrk").read_text()+"\n"+Path("oracle/replay.lsrk").read_text()]
    code.append(Path("core/oracle/made.lsrk").read_text())
    code.append(Path("core/oracle/model.lsrk").read_text())
    code.append(Path("core/oracle/read.lsrk").read_text())
    code.append(Path("core/oracle/metadata.lsrk").read_text())
    code.append(Path("core/oracle/control.lsrk").read_text())
    cases = []
    equal = []
    for row in rows:
        name,*words = row.split()
        if name == "model":
            history,payload,answer=words
            log,data,out=bytes.fromhex(history),bytes.fromhex(payload[1:]),bytes.fromhex(answer)
            assert len(log)%48==0 and len(log)<=120*8 and 0<len(out)<=32
            check=f"fh_probe_model(data: DATA, words: {len(log)//8}, size: {len(data)})"
            code.append(test(len(code),log+data+out,check))
            continue
        if name == "parent":
            size,path = words
            code.append(test(len(code),bytes.fromhex(path[1:]),f"fh_parent_len(DATA)=={size}"))
            continue
        if name == "same":
            expected, *names = words
            a,b=(bytes.fromhex(w[1:]) for w in names)
            equal.append(bytes((len(a),len(b),int(expected)))+a+b)
            continue
        if name == "made":
            op,count,expected=map(int,words[:3])
            names=[bytes.fromhex(w) for w in words[3:]]
            assert len(names)==count+expected<16
            data=bytes(map(len,names))+b"".join(names)
            check=f"fh_probe_made(data: DATA, op: {op}, count: {count}, expected: {expected})"
            code.append(test(len(code),data,check))
            continue
        if name == "stage":
            path, answer = (bytes.fromhex(w[1:]) for w in words)
            check = f"fh_probe_stage(data: DATA, cut: {len(path)})"
            code.append(test(len(code),path+answer,check))
            continue
        if name == "class":
            leaf, parent, category = words
            cut = len(leaf)//2
            check = f"fh_probe_class(data: DATA, cut: {cut}, kind: {category})"
            code.append(test(len(code),bytes.fromhex(leaf+parent),check))
            continue
        values = list(map(int,words))
        if name == "measure":
            size,n,*pairs = values
            assert len(pairs) == n*2
            buf = struct.pack("<"+"I"*len(pairs),*pairs)
            code.append(test(len(code),buf,f"fh_replay_measure(data: DATA, bytes: {size}, entries: {n})"))
            continue
        index = tags.index(name)
        assert len(values) == widths[index], row
        cases.append(bytes([index+1,len(values)]) + b''.join(map(encode,values)))
    for first in range(0,len(equal),64):
        part=equal[first:first+64]
        code.append(test(len(code),b"".join(part),f"fh_probe_equal(data: DATA, rows: {len(part)})"))
    for start in range(0,len(cases),128):
        group = cases[start:start+128]
        code.append(test(len(code),b''.join(group),f"fh_replay(data: DATA, count: {len(group)})"))
    return "\n".join(code)
