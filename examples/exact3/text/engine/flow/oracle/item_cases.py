import struct
from pathlib import Path
from assemble import scratch


def cases(literal):
    data = (scratch / "items.bin").read_bytes()
    cells = (scratch / "cells.bin").read_bytes()
    pushes = (scratch / "pushes.bin").read_bytes()
    tests = Path(__file__).with_name("items.lsrk").read_text()
    p = 0
    count = 0
    batches = [b""]
    while p < len(data):
        n, = struct.unpack_from("<I", data, p)
        if len(batches[-1])+n > 3600:
            batches.append(b"")
        batches[-1] += data[p:p+n+4]
        p += n+4
        count += 1
    assert count==69 and len(pushes)==24 and len(cells)%19==0 and p==len(data)
    for i, (func, row) in enumerate([("cell",cells), ("push",pushes)]+[("items",v) for v in batches]):
        tests += (f"\n@export_abi\nfn test_te_item_row_{i}() -> bool:\n\tfacets no_gc, fuel\n"
                  f"\treturn te_{func}_cases({literal(row)})\n")
    return tests, dict(items=count, cells=len(cells)//19, pushes=6)


def mutations():
    return [
        ("item_break", "cp==11 or cp==12", "cp==11 or cp==14"),
        ("item_tab", "if cp==9: return 6", "if cp==9: return 5"),
        ("item_payload", "if tag==8: payload=cp", "if tag==7: payload=cp"),
        ("item_source", "source_end: source+i", "source_end: source+start"),
        ("item_utf16", "if cp>=65536: units", "if cp>=65535 and cp<66000: units"),
        ("item_map", "if at==byte: return", "if at>byte: return"),
        ("item_end", "if n==pairs.len: return -2\n\tpairs", "if n==pairs.len: return -1\n\tpairs"),
        ("item_virtual", "if kind==3: return 0x2060", "if kind==3: return 0x2061"),
        ("item_control", "payload<=0x10ffff", "payload<0x2066"),
        ("cell_tag", "return (word>>24)>=8", "return (word>>24)>=7"),
        ("cell_char", "return word&0x1fffff", "return word&0x7f"),
        ("cell_mark", "kind==8 and (cp==0x200e", "kind==8 and (cp==0x200c"),
    ]
