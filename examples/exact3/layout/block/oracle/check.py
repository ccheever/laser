"""Reproduce block evidence and run landed groups. Build mode needs no Rust tree."""
import hashlib
import json
import lzma
import os
from pathlib import Path
import platform
import re
import sys

import bench
from bypass import check_bypass
import groups
import snapshots
from mutations import changes
import vectors
from run import binding, commands, compiler_pin, laser, laser_tests, modules, native, owner, portable, portable_owner, reference, run, suite, tmp, workspace

evidence = Path("evidence.json")
mode = sys.argv[1] if len(sys.argv)>1 else "check"


def inputs():
    # A coordinator merge can land during a long check. Discard mixed runs.
    digest = hashlib.sha256()
    sources = []
    skip = {tmp.parent/("layout-block"+part) for part in ("","-geometry","-bench","-corpus")}
    for root, dirs, files in os.walk("."):
        dirs[:] = [name for name in dirs if name not in (".git","__pycache__") and
                   (Path(root)/name).resolve() not in skip]
        sources.extend(Path(root)/name for name in files)
    for path in sorted(sources):
        if path.name not in ("SOURCES","GROUPS.tsv","coverage.csv","PLAN.md") and path.suffix not in (
                ".lsrk",".rs",".py",".mjs",".sh",".txt",".xz"):
            continue
        if not path.is_file():
            continue
        digest.update(str(path).encode()+b"\0")
        digest.update(hashlib.sha256(path.read_bytes()).digest())
    return digest.hexdigest()


def verify(target):
    r = json.loads(run(laser,"verify",tmp/"library.lsrk","--target="+target,"--lean","--json"))
    assert r["ok"] and r["lean_certify_ok"]
    n, total = r["lean_approved_sites"], r["lean_total_sites"]
    return dict(approved=n, total=total, residual=total-n)


def test(name, source, expected, mutation=False):
    path = tmp / (name+".lsrk")
    path.write_text(source)
    r = laser_tests(path, fail=mutation)
    assert r["arms"] == ["native-o3","native-asan-ubsan","pilot"]
    assert r["failed"]+r["passed"] == expected and (r["failed"]>0)==mutation
    return {k:r[k] for k in ("arms","passed","failed")}


def differential(library, fixture):
    stock_counts, _ = suite("reference","block")
    workspace("recording")
    counts, log = suite("recording","block")
    assert stock_counts == counts
    data = vectors.harvest(log)
    stock = vectors.batch(data)
    assert stock == lzma.decompress(Path("oracle/stock.bin.xz").read_bytes())
    extra = vectors.fixture(fixture)
    (tmp/"extra.bin").write_bytes(vectors.batch(extra))
    (tmp/"stock.bin").write_bytes(stock)
    replay = library+Path("bands/tests.lsrk").read_text()+vectors.tests(extra)
    expected = len(extra) + len(re.findall(r"^pub fn test_lb_", Path("bands/tests.lsrk").read_text(), re.M))
    report = {
        "stock_block_tests": stock_counts,
        "block_tests_with_recorder": counts,
        "operation_counts": {k:len(re.findall(rb"(?:lb-trace |\|)"+k.encode()+rb" ",log))
                             for k in ["add","free","edge","next"]},
        "sessions": len(data),
        "stock_sha256":hashlib.sha256(stock).hexdigest(),
        "extended_sha256":hashlib.sha256(fixture).hexdigest(),
        "extended_adds": fixture.count(b"add "),
        "extended_queries": fixture.count(b"query "),
        "extended_sessions":len(extra),
        "fixture_and_private":test("extra", replay, expected),
        "suite":test("stock", library+vectors.tests(data,400), (len(data)+399)//400),
        "mutations":{},
    }
    print(report, flush=True)
    for name,(old,new) in changes.items():
        assert replay.count(old)==1, name
        changed = replay.replace(old,new)
        failures = test("mutant", changed, expected, True)["failed"]
        report["mutations"][name] = dict(before=old,after=new,failed=failures)
    return report


def integration(link):
    workspace("parity")
    out = {}
    for package in ("block", "columns", "flex", "parity"):
        counts, _ = suite("parity", package, link)
        if package in ("block", "parity"):
            assert all(counts["calls"].get(op,0)>0 for op in ("add","edges","next_bottom","free"))
        out[package] = counts
    return out


def corpus(link, full):
    # The additional corpus is not a green dependent. Preserve the failure.
    workspace("reference")
    workspace("integrated")
    args = [] if full else ["controls::paragraph_edges::"]
    errors = []
    for which, binding_path in [("reference",None),("integrated",link)]:
        counts, log = suite(which, "corpus", binding_path, args, True)
        assert counts["failed"]==2
        details = re.findall(rb"(?m)^(?:controls-paragraph-line-edges-differing|block-seeds/kept-space-prefix-level).*?\nFAILED",
                             log, re.S)
        assert len(details)==2
        errors.append(details)
        print(b"\n".join(details).decode())
    assert errors[0]==errors[1]
    raise SystemExit("Two paragraph-edge failures on both stock Rust and K adapter")


def main():
    if mode not in ("build","bench","check","corpus","paragraph"):
        raise SystemExit("Usage: check.sh [build|bench|corpus|paragraph]")
    if mode=="check":
        evidence.unlink(missing_ok=True)
        started = inputs()
    pin = compiler_pin()
    shared_inputs = snapshots.audit()
    library, built = native()
    if mode=="bench":
        reference()
        bench.bench(run, binding(), tmp/"target-reference/release")
        return
    if mode in ("corpus","paragraph"):
        groups.combined()
        corpus(binding(combined=True), mode=="corpus")
    builds = {"base":shared_inputs,"native_owner":built, "native_modules":modules(),
              "schema":groups.schema(), "alignment_dispatch":groups.dispatch(),
              "block_providers":groups.providers(),
              "combined":groups.combined(mode=="check"),
              "native64":verify("native64"), "wasm32_verification":verify("wasm32")}
    if mode=="build":
        builds["wasm32_owner"] = portable_owner(library, False)
        builds["wasm32_fixed"]=portable(library, False)
        print(builds)
        return
    replay = differential(library, reference())
    builds["wasm32_owner"] = portable_owner(library, True)
    builds["wasm32_fixed"] = portable(library, True)
    link = binding(combined=True)
    integrated = integration(link)
    sys.path.insert(0,"geometry/oracle")
    from vertical_integrate import integrated_driver
    vertical_extra = integrated_driver(link)
    assert {k:integrated["block"][k] for k in ("passed","failed","ignored")} == {
        k:replay["stock_block_tests"][k] for k in ("passed","failed","ignored")}
    calls = integrated["block"]["calls"]
    for tag, key in (("next","next_bottom"),("edge","edges"),("add","add"),("free","free")):
        assert replay["operation_counts"][tag] == calls[key]
    report = {
        "exact3_pin":"fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f",
        "compiler_pin":pin, "host":platform.platform(), "rustc":run("rustc","--version").decode().strip(),
        "inputs_sha256":started,
        "scope":builds["combined"]["production"],
        "group_evidence":{name:name+"/evidence.json" for name in builds["combined"]["group_checks"]},
        "supplemental_vertical":vertical_extra,
        "adapter_bypasses":check_bypass(link),
        "commands":commands, "rung1":builds, "rung2":replay, "rung3":integrated,
        "limitations":["Wasm owners live inside a batch. Separate bounded tables test storage refusal.",
                       "Darwin cannot run the GNU link-map test. Both builds are checked with Mach-O maps.",
                       "Three ignored instruction tests fail in both builds. See bounds/readings.json.",
                       "An ignored insertion test fails on seed 1 in both builds. See reuse/README.md.",
                       "Separate layout-corpus comparison fails two paragraph-edge checks. See research.md."],
    }
    assert compiler_pin()==pin
    assert inputs()==started, "Block sources changed during check. Rerun in a stable checkout."
    for name,digest in builds["combined"]["group_report_sha256"].items():
        data=(tmp/(name+"-evidence.json")).read_bytes()
        assert hashlib.sha256(data).hexdigest()==digest
        assert json.loads(data)["compiler_pin"]==pin
        Path(name,"evidence.json").write_bytes(data)
    Path("aggregate.csv").write_bytes((tmp/"aggregate.csv").read_bytes())
    evidence.write_text(json.dumps(report,indent=2)+"\n")
    print("Wrote",evidence)


if __name__ == "__main__":
    main()
