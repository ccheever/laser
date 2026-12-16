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


def core_source():
    paths = (here / "vendor/base/007/text.lsrk", here / "vendor/layout/shared.lsrk",
             here / "vendor/layout/text/paragraph.lsrk", here / "shared.lsrk", here / "shared/checkpoints.lsrk",
             here / "shared/flow.lsrk", here / "shared/columns.lsrk",
             flow / "whitespace.lsrk", flow / "paragraph.lsrk", flow / "publish.lsrk", flow / "index.lsrk", flow / "views.lsrk")
    unit = "\n".join(fragment(p) for p in paths)
    return re.sub("^@export_abi\n", "", unit, flags=re.M).replace("pub fn ", "fn ")


def source():
    # The standalone owner joins the same shared definitions as the
    # lead. Column-only tests and the portable joins need no item arena.
    return core_source()+"\n"+"\n".join(fragment(here/"shared"/name)
        for name in ("item_rows.lsrk", "mapped_sources.lsrk"))


def owner(run):
    unit = source() + "\n" + (flow / "owner.lsrk").read_text()
    (scratch / "paragraph.lsrk").write_text(unit)
    info = json.loads(run(os.environ["LASER"], "build", "paragraph.lsrk", "--owner", "TeFlowOwner",
                          "--lean", "--release", "--emit-abi", "paragraph",
                          "--static-lib", "libparagraph.a", "--json"))
    assert info["verification_mode"] == "lean4"
    # The lead exposes one paragraph_k crate. Link both generated owner
    # bindings under it, keeping their independent session types.
    import runpy
    runpy.run_path(str(oracle / "item_cases.py"))["store_library"](run)
    binding = scratch / "paragraph/paragraph.rs"
    with binding.open("a") as f:
        f.write('\n#[path="../store/store.rs"] pub mod store;\n'
                '#[link(name="store",kind="static")] extern "C" {}\n')
    n = info["lean_ir"]["approved"]
    return dict(approved=n, residual=info["lean_ir"]["total"]-n)


def cases(literal, short=False, views=False, access=False):
    data = (scratch / ("views.bin" if views else "paragraph.bin")).read_bytes()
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
        if short and count == (24 if views else 135): break
    assert (short or p==len(data)) and (count==(24 if short else 64) if views else count>=135)
    tests = (oracle / "paragraph.lsrk").read_text()
    if access:
        assert views
        tests = (oracle / "access.lsrk").read_text() + tests.replace("return p==data.len", "return te_flow_access(rows:, edges:, j:, data: data.tail(p))", 1)
    elif views:
        tests = (oracle / "views.lsrk").read_text() + tests.replace("return p==data.len", "return te_flow_view_case(rows:, edges:, j:, data: data.tail(p))", 1)
    for i, batch in enumerate(batches):
        tests += (f"\npub fn test_te_paragraph_{i}() -> bool:\n\tfacets no_gc, fuel\n"
                  f"\treturn te_flow_cases({literal(batch)})\n")
    return tests, count


def view_mutations():
    return [
        ("view_publish", "j.phase!=10 or start>j.written or dst.len%7", "j.phase==10 or start>j.written or dst.len%7"),
        ("view_index", "bits=bits|16", "bits=bits|8"),
        ("view_shape", "v.tag==2 or v.tag==3", "v.tag==2 and v.tag==3"),
        ("view_bounds", "n>j.written-start: return false\n\tfor i in 0..<n:\n\t\tlet index=start+i", "n>=j.written-start: return false\n\tfor i in 0..<n:\n\t\tlet index=start+i"),
        ("view_payload", "dst[p+5]=te_flow_atomic(v)", "dst[p+5]=0xffffffff"),
        ("view_open", "edge.kind!=1", "edge.kind==1"),
        ("view_item", "edges.at(next).at>right.byte", "edges.at(next).at>=right.byte"),
        ("view_decor", "edge.paint_only!=0", "edge.paint_only==0"),
        ("view_atomic", "return row.item", "return 0xffffffff"),
        ("view_copy", "copy.byte=j.bytes", "copy.byte=source.byte"),
        ("view_source", "return row.hi", "return row.lo"),
        ("view_optional", "if row.style!=0: bits", "if row.style==0: bits"),
        ("view_cell", "return cell.byte", "return 0"),
    ]


def mutations():
    return [
        ("layout_capacity", "capacity: j.bytes", "capacity: 0xffffffff"),
        ("layout_scalar", "ch: row.cp", "ch: 0"),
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
        ("flow_publish", "j.phase!=10 or start>j.written or dst.len%6", "j.phase==10 or start>j.written or dst.len%6"),
    ]


def publication(literal):
    data = (scratch/"publication.bin").read_bytes()
    tests = (oracle/"publish.lsrk").read_text()
    p=0
    count=0
    while p<len(data):
        n,m,h=struct.unpack_from("<IIQ",data,p)
        p+=16
        text=literal(data[p:p+n])
        expected=literal(data[p+n:p+n+m])
        p+=n+m
        tests+=(f"\npub fn test_te_publish_{count}() -> bool:\n\tfacets fuel\n"
                f"\treturn te_flow_layout_case(text: {text}, expected: {expected}, hash: 0x{h:x})\n")
        count+=1
    assert p==len(data) and count==7
    return tests,count


def audit(literal):
    data=(scratch/"audit.bin").read_bytes()
    tests=(oracle/"paragraph.lsrk").read_text()+"\n"+(oracle/"paragraph_bounds.lsrk").read_text()
    p=count=0
    while p<len(data):
        size,=struct.unpack_from("<I",data,p)
        end=p+4+size
        tests+=(f"\npub fn test_te_audit_{count}() -> bool:\n\tfacets no_gc, fuel\n"
                f"\treturn te_flow_cases({literal(data[p:end])})\n")
        p=end
        count+=1
    assert p==len(data) and count==13
    assert tests[tests.index("pub fn test_te_audit_"):] == (oracle/"audit_vectors.lsrk").read_text()
    return tests,count


def audit_mutations():
    return [
        ("audit_a5","for i in j.open_at..<n:", "for i in j.open_at+1..<n:"),
        ("audit_a7","c.cp==10 and c.mode!=4", "c.cp==10 and c.mode!=3"),
        ("audit_a8","cell.hi=meta[5]", "cell.hi=meta[4]"),
        ("audit_a9","j.before=j.last","j.before=0xffffffff"),
        ("audit_a10","if j.decorated!=0 and node==j.root:", "if false:"),
        ("audit_a11","if kind==0 and text.len>0xffffffff-meta[4]: return -1","if false: return -1"),
        ("audit_a12","j.written>0 and rows.at(j.written-1).cp!=32","j.written>1 and rows.at(j.written-1).cp!=32"),
        ("audit_reversed","and c.lo<c.hi:", "and c.lo!=c.hi:"),
    ]
