"""The flow group shares the lead's pinned Cargo workspace and command recorder."""
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import shutil
import struct
import sys

here = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(here.parent / "oracle"))
from run import run, test, literal, commands, scratch, rust_pin, compiler_pin, laser, release
from workspace import dependency_paths, prepare
from groups import fragment, members
import paragraph
import item_cases

oracle = here / "oracle"
root = here.parent


def record():
    stock = prepare("stock")
    deps = dependency_paths(run, stock)
    suite = (stock / "text/engine/tests/collapse_normal.rs").read_text()
    assert suite.count("#[test]") == 2
    code = (oracle / "record.rs").read_text() + suite[suite.index("#[test]"):].replace("#[test]", "")
    shutil.copyfile(oracle / "adapter/meta.rs", scratch / "meta.rs")
    code += (oracle / "paragraph.rs").read_text() + (oracle / "items.rs").read_text() + (oracle / "index.rs").read_text() + (oracle / "views.rs").read_text() + (oracle / "inline.rs").read_text() + (oracle / "edges.rs").read_text()
    code = code.replace('fn main() {', 'fn main() { paragraph_cases(); item_cases(); index_cases(); publication(); view_cases(); inline_cases(); edge_cases();')
    (scratch / "record.rs").write_text(code)
    run("rustc", "--edition=2021", "-O", "-C", "panic=abort", "-C", "lto=thin", "-C", "codegen-units=1",
        *deps, "--extern", f"exact_text={release}/libexact_text.rlib",
        "--extern", f"exact_layout={release}/libexact_layout.rlib", "record.rs", "-o", "record")
    run("./record")


def cases():
    data = (scratch / "normal.bin").read_bytes()
    modes = (scratch / "modes.bin").read_bytes()
    p = 0
    count = 0
    rows = [b""]
    while p < len(data):
        n, m = struct.unpack_from("<II", data, p)
        if count and count % 32 == 0:
            rows.append(b"")
        end = p+9+n+m
        rows[-1] += data[p:end]
        p = end
        count += 1
    assert p == len(data) and count == 185 and len(modes) == 18, count
    body = (oracle / "normal.lsrk").read_text()
    for i, row in enumerate(rows + [modes]):
        fn = "te_flow_modes" if row == modes else "te_flow_replay"
        body += (f"\n@export_abi\nfn test_te_normal_{i}() -> bool:\n\tfacets no_gc, fuel\n"
                 f"\treturn {fn}({literal(row)})\n")
    return body, dict(normal=count, modes=6)


def build(source):
    info = {}
    (scratch / "flow.lsrk").write_text(source)
    for target in ("native64", "wasm32"):
        v = json.loads(run(laser, "verify", "flow.lsrk", "--target="+target, "--lean", "--json"))
        assert v["ok"] and v["lean_certify_ok"] and v["counterexamples"] == 0, v
        info[target] = dict(approved=v["lean_approved_sites"], residual=v["lean_total_sites"]-v["lean_approved_sites"])
        output = ["--emit-abi", "abi"] if target=="native64" else ["-o", "flow.wasm"]
        run(laser, "build", "flow.lsrk", "--target="+target, "--lean", "--release", *output)
    for p in (root / "shared.lsrk", root / "vendor/base/007/text.lsrk", here / "whitespace.lsrk"):
        shutil.copyfile(p, scratch / p.name)
    log = run(laser, "build", "whitespace.lsrk", "--lean", "--release", "--emit-abi", "siblings")
    approved, total = map(int, re.search(r"LEAN (\d+)/(\d+)", log).groups())
    info["sibling"] = dict(approved=approved, residual=total-approved)
    return info


def mutations():
    return [
        ("normal_lead", "not seen or space", "space"),
        ("normal_tail", "space or dirty", "dirty"),
        ("normal_adj", "not seen or space", "not seen"),
        ("normal_zwsp", "prev==0x200b", "prev==0x200a"),
        ("normal_next", "next==0x200b", "next==0x200a"),
        ("normal_cr", "ch==10 or ch==13", "ch==10"),
        ("normal_ctrl", "if text[i]>=128:", "if text[i]>240:"),
        ("normal_edge", "and next!=0xffffffff", "and next==0xffffffff"),
        ("normal_end", "if cp==0xffffffff: return -1\n\t\tpos=", "if cp==0xffffffff: return 0\n\t\tpos="),
        ("normal_room", "dst.len<text.len", "dst.len<=text.len"),
        ("modes_pre", "mode==0 or mode==1 or mode==4", "mode==0 or mode==1"),
        ("modes_wrap", "mode!=1 and mode!=2", "mode!=1"),
        ("modes_hang", "if mode==3:", "if mode==2:"),
    ]


def sources():
    return "\n".join(fragment(p) for p in [root / "vendor/base/007/text.lsrk", root / "shared.lsrk", *(p for p in members("flow") if p.name != "edges.lsrk")])


def inline_suite(source):
    data = (scratch / "inline.bin").read_bytes()
    p = 0
    suite = source + "\n" + (oracle/"inline.lsrk").read_text()
    for i in range(24):
        start = p
        for _ in range(4):
            n, = struct.unpack_from("<I", data, p)
            p += 4 + n * 24
        suite += (f"\n@export_abi\nfn test_te_inline_{i}() -> bool:\n\tfacets no_gc, fuel\n"
                  f"\treturn te_inline_replay({literal(data[start:p])})\n")
    assert p == len(data)
    return suite


def edges_suite():
    data = (scratch / "edges.bin").read_bytes()
    p = 0
    suite = (here/"edges.lsrk").read_text() + "\n" + (oracle/"edges.lsrk").read_text()
    for i in range(20):
        start = p
        for _ in range(8):
            p += 19 + data[p+8]*10 + data[p+18]
        suite += (f"\n@export_abi\nfn test_te_edges_{i}() -> bool:\n\tfacets no_gc, fuel\n"
                  f"\treturn te_edge_replay({literal(data[start:p])})\n")
    assert p == len(data)
    return suite


def main():
    evidence = here / "evidence.json"
    evidence.write_text('{"ok":false}\n')
    pin = compiler_pin()
    rustc = run("rustc", "--version").strip()
    assert rustc.startswith("rustc 1.100.1 ")
    record()
    source = sources()
    body, counts = cases()
    item_tests, item_counts = item_cases.cases(literal)
    counts.update(item_counts)
    index_tests, counts["indices"] = item_cases.indices(literal)
    passed = test(source + body + item_tests, "flow_tests")
    passed += test(source + index_tests,"index_cases")
    inline = inline_suite(source)
    passed += test(inline, "inline_cases")
    counts["inline"] = 96
    trace, counts["paragraph"] = paragraph.cases(literal)
    publication, counts["publication"] = paragraph.publication(literal)
    views, counts["views"] = paragraph.cases(literal, views=True)
    passed += test(paragraph.source()+views, "view_tests")
    passed += test(paragraph.source()+trace, "paragraph_tests")
    passed += test(paragraph.source()+publication, "publish_tests")
    item_owner = item_cases.store_source()
    item_vectors = item_cases.store_cases(literal)
    passed += test(item_owner+item_vectors, "store_cases")
    replay = commands.copy()
    commands.clear()
    proof = build(source+"\n"+(here/"edges.lsrk").read_text())
    proof["byte_queries"] = item_cases.check_index(run)
    proof["owner"] = paragraph.owner(run)
    proof["store"] = item_cases.store_build(run)
    run("rustc", "--edition=2021", "-O", "-L", "native=.", "-l", "static=paragraph",
        oracle / "owner.rs", "-o", "flow_owner")
    proof["cancellations"] = int(run("./flow_owner"))
    assert proof["cancellations"] == 11
    run("rustc", "--edition=2021", "-O", "-L", "native=.", "-l", "static=paragraph",
        oracle / "pages.rs", "-o", "project_pages")
    proof["page_replays"] = run("./project_pages").splitlines()
    assert len(proof["page_replays"]) == 8
    wasm = 0
    for unit in ("flow_tests.lsrk","index_cases.lsrk","inline_cases.lsrk"):
        run(laser, "build", unit, "--target=wasm32", "--lean", "--release", "-o", "replay.wasm")
        wasm += int(run("node", root / "oracle/wasm.mjs"))
    build_commands = commands.copy()
    commands.clear()
    refused = {}
    for key, old, new in [
        ("inline_epoch", "row.generation==generation", "true"),
        ("inline_decoration", "rows[depth-1].decorated!=0", "false"),
        ("inline_drain", "return as_i64(at)", "return as_i64(at)+1"),
        ("inline_neighbor", "row.position==position-1", "row.position<position"),
        ("inline_place", "kind==4 and outside", "kind==4 or outside"),
    ]:
        assert inline.count(old) == 1, key
        refused[key] = test(inline.replace(old, new), key, True)
    for key, old, new in mutations():
        assert source.count(old)==1, key
        refused[key] = test(source.replace(old, new)+body, key, True)
    for key, old, new in item_cases.index_mutations():
        assert source.count(old)==1, key
        refused[key] = test(source.replace(old, new)+index_tests, key, True)
    for key, old, new in item_cases.mutations():
        assert source.count(old)==1, key
        refused[key] = test(source.replace(old, new)+item_tests, key, True)
    for key, old, new in (
        ("store_byte","batch[at]", "batch[0]"),
        ("store_span","r.end=bytes.len","r.end=origin"),
        ("store_offset","if byte==length:", "if byte>length:"),
        ("store_match","if opening.node==node:", "if opening.node!=node:"),
        ("store_empty","payload: opening.decorated","payload: 0"),
        ("store_room","text.len>limit-bytes.len","text.len>=limit-bytes.len"),
        ("store_fail","if state.state!=1 or at>bytes.len","if state.state==1 or at>bytes.len"),
    ):
        assert item_owner.count(old)==1, key
        refused[key] = test(item_owner.replace(old,new)+item_vectors, key, True)
    short_views, _ = paragraph.cases(literal, short=True, views=True)
    for key, old, new in paragraph.view_mutations():
        assert paragraph.source().count(old)==1, key
        data = views if key=="view_index" else short_views
        refused[key] = test(paragraph.source().replace(old, new)+data, key, True)
    small, _ = paragraph.cases(literal, short=True)
    for key, old, new in paragraph.mutations():
        assert paragraph.source().count(old)==1, key
        refused[key] = test(paragraph.source().replace(old, new)+small+publication, key, True)
    # Keep these independent tests out of the earlier mutation units.
    edges = edges_suite()
    counts["edges"] = 160
    passed += test(edges, "edge_cases")
    run(laser, "build", "edge_cases.lsrk", "--target=wasm32", "--lean", "--release", "-o", "replay.wasm")
    wasm += int(run("node", root / "oracle/wasm.mjs"))
    assert pin == compiler_pin()
    rungs = {"1": dict(commands=build_commands, lean=proof, wasm=wasm),
             "2": dict(commands=replay+commands, vectors=counts, passed_per_arm=passed, mutations_refused=refused,
                       sha256={k:hashlib.sha256((scratch / (k+".bin")).read_bytes()).hexdigest() for k in counts})}
    evidence.write_text(json.dumps(dict(ok=True, compiler_pin=pin, rust_pin=rust_pin, rustc=rustc,
                                        host=platform.platform(), rungs=rungs), indent=2)+"\n")
    print(counts, passed, len(refused))


if __name__ == "__main__":
    main()
