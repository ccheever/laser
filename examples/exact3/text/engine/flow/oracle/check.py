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
from run import run, literal, commands, scratch, rust_pin, compiler_pin, laser, release
from workspace import dependency_paths, prepare
from test_report import checked
from groups import fragment, members
import paragraph
import item_cases
import linked
import receipts

oracle = here / "oracle"
root = here.parent


def test(source, name, failure=False):
    if failure:
        cached = directed.lookup(name, source)
        if cached:
            return cached
    path = name + ".lsrk"
    (scratch / path).write_text(source)
    result = checked(run, laser, path, failure=failure)
    assert not result["fuel_exhausted"], result
    return result["failed" if failure else "passed"]


def record():
    stock = prepare("stock")
    deps = dependency_paths(run, stock)
    suite = (stock / "text/engine/tests/collapse_normal.rs").read_text()
    assert suite.count("#[test]") == 2
    code = (oracle / "record.rs").read_text() + suite[suite.index("#[test]"):].replace("#[test]", "")
    shutil.copyfile(oracle / "audit_cases.rs", scratch / "audit_cases.rs")
    shutil.copyfile(oracle / "meta.rs", scratch / "meta.rs")
    code += (oracle / "paragraph.rs").read_text() + (oracle / "items.rs").read_text() + (oracle / "index.rs").read_text() + (oracle / "views.rs").read_text()
    code = code.replace('fn main() {', 'fn main() { paragraph_cases(); item_cases(); index_cases(); publication(); view_cases();')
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
    return "\n".join(fragment(p) for p in [root / "vendor/base/007/text.lsrk", root / "shared.lsrk", root / "shared/flow.lsrk", *members("flow")])


def access_source():
    return paragraph.core_source() + "\n" + fragment(here / "items.lsrk") + "\n" + fragment(here / "access.lsrk")


def main():
    evidence = here / "evidence.json"
    evidence.write_text('{"ok":false}\n')
    pin = compiler_pin()
    version = run(laser, "--version").strip()
    assert "git="+pin in version, version
    rustc = run("rustc", "--version").strip()
    assert rustc.startswith("rustc 1.100.1 ")
    global directed
    base = receipts.vendor_check()
    env = receipts.common(pin)
    directed = receipts.Directed(env)
    record()
    source = sources()
    body, counts = cases()
    item_tests, item_counts = item_cases.cases(literal)
    counts.update(item_counts)
    index_tests, counts["indices"] = item_cases.indices(literal)
    passed = test(source + body + item_tests, "flow_tests")
    passed += test(source + index_tests,"index_cases")
    trace, counts["paragraph"] = paragraph.cases(literal)
    audit, counts["audit"] = paragraph.audit(literal)
    passed += test(paragraph.core_source()+audit, "audit_tests")
    publication, counts["publication"] = paragraph.publication(literal)
    views, counts["views"] = paragraph.cases(literal, views=True)
    access, _ = paragraph.cases(literal, views=True, access=True)
    passed += test(access_source()+access, "access_tests")
    passed += test(paragraph.core_source()+views, "view_tests")
    passed += test(paragraph.core_source()+trace, "paragraph_tests")
    passed += test(paragraph.core_source()+publication, "publish_tests")
    seal = (here / "owner.lsrk").read_text().split("owner TeFlowOwner:")[0]
    seal_tests = (oracle / "seal.lsrk").read_text()
    passed += test(paragraph.source()+seal+seal_tests, "seal_tests")
    item_owner = item_cases.store_source()
    item_vectors = item_cases.store_cases(literal)
    passed += test(item_owner+item_vectors, "store_cases")
    mapped_guards = (oracle/"mapped_guards.lsrk").read_text()
    passed += test(item_owner+mapped_guards,"guard_endpoints")
    replay = commands.copy()
    commands.clear()
    proof = build(source)
    proof["byte_queries"] = item_cases.check_index(run)
    proof["owner"] = paragraph.owner(run)
    proof["store"] = item_cases.store_build(run, reuse=True)
    run("rustc", "--edition=2021", "-O", "-L", "native=.", "-l", "static=paragraph",
        oracle / "owner.rs", "-o", "flow_owner")
    proof["cancellations"] = int(run("./flow_owner"))
    assert proof["cancellations"] == 11
    run("rustc", "--edition=2021", "-O", "-L", "native=.", "-l", "static=paragraph",
        oracle / "pages.rs", "-o", "project_pages")
    proof["page_replays"] = run("./project_pages").splitlines()
    assert len(proof["page_replays"]) == 8
    wasm = 0
    for unit in ("flow_tests.lsrk","index_cases.lsrk"):
        run(laser, "build", unit, "--target=wasm32", "--lean", "--release", "-o", "replay.wasm")
        wasm += int(run("node", root / "oracle/wasm.mjs"))
    build_commands = commands.copy()
    commands.clear()
    refused = {}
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
    for key, old, new in (
        ("store_full", "let full=(count-1)/256", "let full=count/256"),
        ("store_page_failure", "state.state=2\n\t\t\treturn false", "state.state=1\n\t\t\treturn false"),
        ("store_atomic", "dst[2]=as_u32(cell.width)", "dst[2]=as_u32(cell.height)"),
        ("store_room_empty", "need=3", "need=2"),
        ("store_wrong_id", "item[1]>=cells.len", "item[1]>cells.len"),
    ):
        assert item_owner.count(old)==1
        refused[key] = test(item_owner.replace(old,new)+item_vectors, key, True)
    old="if not virtual_edge and source>0xffffffff-text.len:"
    assert item_owner.count(old)==1
    refused["mapped_source_limit"] = test(item_owner.replace(old,old.replace("not ",""))+mapped_guards,
                                          "mapped_source_limit",True)
    old="dst.len>bytes.len-at"
    assert item_owner.count(old)==1
    refused["mapped_byte_exact"] = test(item_owner.replace(old,"dst.len>=bytes.len-at")+mapped_guards,
                                        "mapped_byte_exact",True)
    access_cases, _ = paragraph.cases(literal, short=True, views=True, access=True)
    for key, old, new in (
        ("access_kind", "payload: tag-4", "payload: tag-3"),
        ("access_edge", "upper and key==byte", "upper and key<byte"),
        ("access_atomic", "keys[pos]!=index", "keys[pos]==index"),
        ("access_style", "style_left!=style_right", "style_left==style_right"),
        ("access_source", "as_u64(end)<<32", "as_u64(start)<<32"),
        ("access_room", "byte>0xffffffff-width", "byte>=0xffffffff-width"),
        ("access_decor", "as_u32(not paint_only)", "as_u32(paint_only)"),
        ("access_shapes", "kind==7: bits=bits|16", "kind==7: bits=bits|8"),
    ):
        unit = access_source()
        assert unit.count(old)==1, key
        refused[key] = test(unit.replace(old, new)+access_cases, key, True)
    for key, old, new in (
        ("seal_oom", "if not te_mapped_column_push(edit rows: columns, row: entry): return false",
                     "if not te_mapped_column_push(edit rows: columns, row: entry): return true"),
        ("seal_reversed", "source_end: row.hi", "source_end: row.lo"),
        ("seal_unchecked", "te_mapped_column_push(edit rows: columns, row: entry)", "columns.push(entry)"),
    ):
        assert seal.count(old)==1
        refused[key] = test(paragraph.source()+seal.replace(old,new)+seal_tests, key, True)
    short_views, _ = paragraph.cases(literal, short=True, views=True)
    for key, old, new in paragraph.view_mutations():
        assert paragraph.core_source().count(old)==1, key
        data = views if key=="view_index" else short_views
        refused[key] = test(paragraph.core_source().replace(old, new)+data, key, True)
    small, _ = paragraph.cases(literal, short=True)
    for key, old, new in paragraph.mutations():
        assert paragraph.core_source().count(old)==1, key
        refused[key] = test(paragraph.core_source().replace(old, new)+small+publication, key, True)
    for key, old, new in paragraph.audit_mutations():
        assert paragraph.core_source().count(old)==1, key
        refused[key] = test(paragraph.core_source().replace(old,new)+audit, key, True)
    assert pin == compiler_pin()
    samples = receipts.verify_samples(env)
    rungs = {"1": dict(commands=build_commands, lean=proof, wasm=wasm),
             "2": dict(commands=replay+commands, vectors=counts, passed_per_arm=passed, mutations_refused=refused,
                       base=base, sweep_inputs=samples, directed=directed.save(refused),
                       sha256={k:hashlib.sha256((scratch / (k+".bin")).read_bytes()).hexdigest() for k in counts})}
    commands.clear()
    results = linked.integrated()
    rungs["3"] = dict(commands=commands, suites=results)
    assert pin == compiler_pin()
    evidence.write_text(json.dumps(dict(ok=True, compiler_pin=pin, compiler=version, rust_pin=rust_pin, rustc=rustc,
                                        host=platform.platform(), rungs=rungs), indent=2)+"\n")
    print(counts, passed, len(refused))


if __name__ == "__main__":
    if sys.argv[1:] == ["bench"]:
        linked.bench(sources())
    elif sys.argv[1:]:
        raise SystemExit("usage: check.sh [bench]")
    else:
        main()
