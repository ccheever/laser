"""Build the native storage owner and replay pinned work, cell and edge traces."""
import json
import os
from pathlib import Path
import re
import struct
from groups import fragment
from assemble import here, scratch

flow = here / "flow"
oracle = flow / "oracle"


def source():
    paths = (here / "vendor/base/003/text.lsrk", here / "shared.lsrk", here / "core/work.lsrk",
             flow / "whitespace.lsrk", flow / "paragraph.lsrk")
    unit = "\n".join(fragment(p) for p in paths)
    return re.sub("^@export_abi\n", "", unit, flags=re.M).replace("pub fn ", "fn ")


def owner(run):
    unit = source() + "\n" + (flow / "owner.lsrk").read_text()
    (scratch / "paragraph.lsrk").write_text(unit)
    info = json.loads(run(os.environ["LASER"], "build", "paragraph.lsrk", "--owner", "TeFlowOwner",
                          "--lean", "--release", "--emit-abi", "paragraph",
                          "--static-lib", "libparagraph.a", "--json"))
    assert info["verification_mode"] == "lean4"
    n = info["lean_ir"]["approved"]
    return dict(approved=n, residual=info["lean_ir"]["total"]-n)


def cases(literal, short=False):
    data = (scratch / "paragraph.bin").read_bytes()
    p = 0
    count = 0
    batches = [b""]
    while p<len(data):
        size, = struct.unpack_from("<I", data, p)
        if batches[-1] and len(batches[-1])+size>5500:
            batches.append(b"")
        batches[-1] += data[p:p+4+size]
        p+=4+size
        count+=1
        if short and count == 135: break
    assert (short or p==len(data)) and count>=135
    tests = (oracle / "paragraph.lsrk").read_text()
    for i, batch in enumerate(batches):
        tests += (f"\npub fn test_te_paragraph_{i}() -> bool:\n\tfacets no_gc, fuel\n"
                  f"\treturn te_flow_cases({literal(batch)})\n")
    return tests, count


def mutations():
    return [
        ("flow_yield", "if j.phase!=4:", "if j.phase==4:"),
        ("flow_look", "if j.phase==8:", "if j.phase==9:"),
        ("flow_crlf", "and rows.at(j.i).cp==10", "and rows.at(j.i).cp==13"),
        ("flow_leaf", "cell.tag=4+j.decorated", "cell.tag=4"),
        ("flow_edge", "at: j.bytes, item: e.item", "at: j.i, item: e.item"),
        ("flow_place", "(flags&1)!=0", "(flags&1)==0"),
        ("flow_pre", "mode==4 and (j.previous", "mode==5 and (j.previous"),
        ("flow_spans", "space.hi=v.hi", "space.hi=v.lo"),
        ("flow_style", "v.mode!=space.mode", "v.mode==space.mode"),
        ("flow_supplementary", "if cp<65536", "if cp<0x110000"),
        ("flow_capacity", "rows.len>=limit", "rows.len>limit"),
        ("flow_publish", "j.phase!=10 or start>j.written", "j.phase==10 or start>j.written"),
    ]
