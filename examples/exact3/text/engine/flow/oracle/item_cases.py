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
        ("item_endpoint", "source>0xffffffff-text.len", "source>=0xffffffff-text.len"),
        ("item_break", "cp==11 or cp==12", "cp==11 or cp==14"),
        ("item_tab", "if cp==9: return 6", "if cp==9: return 5"),
        ("item_payload", "if tag==8: payload=cp", "if tag==7: payload=cp"),
        ("item_source", "source_end: source+i", "source_end: source+start"),
        ("item_utf16", "if cp>=65536: units", "if cp>=65535 and cp<66000: units"),
        ("item_map", "if at==byte: return", "if at>byte: return"),
        ("item_end", "if n==pairs.len: return -2\n\tpairs", "if n==pairs.len: return -1\n\tpairs"),
        ("item_virtual", "if kind==3: return 0x2060", "if kind==3: return 0x2061"),
        ("item_control", "payload<=0x10ffff", "payload<0x2066"),
        ("cell_tag", "return te_slot_place(te_slot(index: 0, byte: 0, packed: word))", "return (word>>24)>=7"),
        ("cell_char", "return te_slot_scalar(te_slot(index: 0, byte: 0, packed: word))", "return word&0x7f"),
        ("cell_mark", "kind==8 and (cp==0x200e", "kind==8 and (cp==0x200c"),
    ]


def store_source():
    from groups import fragment
    from assemble import here
    import re
    import retire
    unit = retire.source() + "\n" + "\n".join(fragment(here / p) for p in (
        "vendor/base/007/text.lsrk", "shared.lsrk", "flow/whitespace.lsrk",
        "shared/flow.lsrk", "shared/columns.lsrk", "shared/item_rows.lsrk",
        "shared/mapped_sources.lsrk", "shared/retirement.lsrk", "flow/items.lsrk", "flow/store.lsrk"))
    return re.sub("^@export_abi\n", "", unit, flags=re.M).replace("pub fn ", "fn ")


def store_cases(literal):
    data = (scratch / "items.bin").read_bytes()
    p = 0
    batches = [b""]
    while p<len(data):
        n, = struct.unpack_from("<I",data,p)
        if len(batches[-1])+n>3200:
            batches.append(b"")
        batches[-1]+=data[p:p+4+n]
        p+=4+n
    tests = Path(__file__).with_name("store.lsrk").read_text()
    for i, row in enumerate(batches):
        tests += (f"\npub fn test_te_store_{i}() -> bool:\n\tfacets no_gc, fuel\n"
                  f"\treturn te_store_cases({literal(row)})\n")
    return tests


def store_library(run):
    from assemble import here
    import json
    import os
    (scratch/"store.lsrk").write_text(store_source()+"\n"+(here/"flow/item_owner.lsrk").read_text())
    result = json.loads(run(os.environ["LASER"], "build", "store.lsrk", "--owner", "TeItemsOwner", "--release",
                            "--lean", "--emit-abi", "store", "--static-lib", "libstore.a", "--json"))
    info=result["lean_ir"]
    assert result["verification_mode"]=="lean4"
    (scratch / "store-lean.json").write_text(json.dumps(info))
    return info


def store_build(run, reuse=False):
    from assemble import here
    import json
    info = json.loads((scratch / "store-lean.json").read_text()) if reuse else store_library(run)
    run("rustc", "--edition=2021", "-O", "-L", "native=.", "-l", "static=store",
        here / "flow/oracle/store.rs", "-o", "store_test")
    events=int(run("./store_test"))
    assert events==6
    return dict(approved=info["approved"], residual=info["total"]-info["approved"],retirement_traces=events)


def indices(literal):
    tests=Path(__file__).with_name("index.lsrk").read_text()
    data=(scratch/"indices.bin").read_bytes()
    p=0
    count=0
    while p<len(data):
        size,=struct.unpack_from("<I",data,p)
        p+=4
        tests+=(f"\n@export_abi\nfn test_te_index_{count}() -> bool:\n\tfacets no_gc, fuel\n"
                f"\treturn te_index_case({literal(data[p:p+size])})\n")
        count+=1
        p+=size
    assert p==len(data) and count==7
    return tests,count


def check_index(run):
    run("clang", "-std=c11", "-O3", "-ffp-contract=off", "-c", "abi/flow.c", "-o", "flow.o")
    run("rustc", "--edition=2021", "-O", "-C", "link-arg=flow.o",
        Path(__file__).with_name("index_driver.rs"), "-o", "index_test")
    return int(run("./index_test"))


def index_mutations():
    return [
        ("flow_threshold","and count>1024","and count>=1024"),
        ("flow_mapped","dst[at]=i\n\t\t\tat+=1","dst[at]=i-1\n\t\t\tat+=1"),
        ("flow_clean","(b==32 and space)","(b==33 and space)"),
        ("flow_page","dst[count*2]=cell.byte","dst[count*2]=count"),
        ("flow_style_limit","styles[i]>=available","styles[i]>available"),
        ("flow_index_mask","(text[i]&192)!=128","(text[i]&192)==128"),
    ]
