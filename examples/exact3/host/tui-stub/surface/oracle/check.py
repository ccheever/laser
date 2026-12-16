"""Reproduce the two surface rows without updating the lead's evidence."""
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import shutil
import subprocess
import sys

sys.path.insert(0, str(Path("oracle").resolve()))
import audit
import controls
import registry
import transport
from faults import FAULTS
from groups import combine
from sources import SURFACE, PLAN, TERMINAL, VALUES, focused, implementation, read, test_file

env = os.environ
tmp = Path(env["TMPDIR"]).resolve()
target = Path(env["CARGO_TARGET_DIR"]).resolve()
laser = env["LASER"]
here = Path("surface")
oracle = here / "oracle"
mode = sys.argv[1] if len(sys.argv) > 1 else "check"
if mode not in ("check", "quick", "bench", "replay", "k", "mutate"):
    sys.exit("usage: ./check.sh [check|quick|bench|replay|k|mutate]")
data = dict(compiler=env["K_PIN"], rust=env["EXACT3_PIN"], host=platform.platform(), commands=[])
shutil.copyfile("types.lsrk", tmp / "types.lsrk")
vectors = read(oracle / "vectors.txt")
modules = [implementation(k) for k in SURFACE]
assert read(here / "order").split() == [p.name for p in modules]
vendors = ["vendor/base/text.lsrk", *TERMINAL, *PLAN, *VALUES]
production = combine([read(*vendors), *(read(p) for p in modules)])
suite = read(*(test_file(k) for k in SURFACE)) + vectors


def run(*cmd, cwd=None, fault=None):
    label = " ".join(map(str, cmd)).replace(laser, "laser")
    label = label.replace(str(tmp), "$TMPDIR").replace(str(target), "$CARGO_TARGET_DIR")
    print(label, flush=True)
    p = subprocess.run(cmd, text=True, capture_output=True, cwd=cwd)
    record = dict(command=label, exit=p.returncode)
    data["commands"].append(record)
    if fault:
        record["fault"] = fault
        if p.returncode == 1 and "FAIL test_" in p.stdout + p.stderr:
            return
    elif p.returncode == 0:
        return p.stdout
    print((p.stdout+p.stderr)[-4000:])
    (tmp / "failure.log").write_text(label+"\n"+p.stdout+p.stderr)
    raise RuntimeError(label)


def replay():
    entry = tmp / "replay.lsrk"
    entry.write_text(production + suite)
    r = json.loads(run(laser, "test", entry, "--json"))
    assert r["ok"] and not r["failed"] and not r["fuel_exhausted"]
    assert set(r["arms"]) == {"native-o3", "native-asan-ubsan", "pilot"}
    assert [item["status"] for item in r["entries"]] == ["complete"]
    assert r["passed"] == suite.count("pub fn test_tui_") > 0
    return dict(per_arm=r["passed"], arms=r["arms"], vectors=vectors.count("if not tui_"),
                vector_sha256=hashlib.sha256(vectors.encode()).hexdigest())


def registry_tests():
    folder = tmp/"registry-tests"
    registry.stage(folder)
    entry = folder/"suite.lsrk"
    entry.write_text(read(here/"storage/registry.lsrk",oracle/"registry.lsrk"))
    result = json.loads(run(laser,"test",entry,"--json"))
    assert result["ok"] and [e["status"] for e in result["entries"]] == ["complete"]
    assert result["passed"] == entry.read_text().count("pub fn test_tui_") > 0
    assert set(result["arms"]) == {"native-o3","native-asan-ubsan","pilot"}
    wasm = folder/"suite.wasm"
    run(laser,"build",entry,"--target=wasm32","--release","--lean","-o",wasm)
    count = int(run("node","oracle/wasm.js",wasm))
    assert count == result["passed"]
    return dict(per_arm=result["passed"],arms=result["arms"],wasm=count)


def archive():
    snapshot = max(p for p in Path("../../base/snapshot").iterdir() if p.name.isdigit())
    for name in [*vendors,*transport.FORMAT]:
        src = Path(name).relative_to(here / "vendor" if isinstance(name, Path) else "vendor")
        path = Path("../..") / src
        if src.parts[0] == "base":
            path = snapshot / src.name
            print(name, "matches snapshot", snapshot.name)
        assert path.read_bytes() == Path(name).read_bytes(), path
    entry = tmp / "joined.lsrk"
    entry.write_text(production)
    report = json.loads(run(laser, "build", entry, "--release", "--lean", "--emit-abi", tmp,
                            "--static-lib", tmp / "libjoined.a", "--json"))
    assert report["ok"] and report["verification_mode"] == "lean4"
    approved = report["lean_approved"]
    env["TUI_ABI"] = str(tmp / "joined.rs")
    return dict(approved=approved, residual=report["lean_total"]-approved,
                base=snapshot.name, checked_vendors=len(vendors)+len(transport.FORMAT))


def challenge():
    counts = dict.fromkeys(SURFACE, 0)
    faults = [f for f in FAULTS if f[0] in SURFACE] + [
        ("properties", "if exists: return", "if not exists: return"),
        ("properties", "0x7000a", "0x70009"),
        ("args", "if tag==6: state[5]=as_u64(n)", "if tag==7: state[5]=as_u64(n)"),
        ("args", "as_u8(size>>(i*8))", "as_u8(size>>(i*7))"),
        ("frames", "if index<0.0: return 0", "if index<=0.0: return 0"),
        ("frames", "names[at+j]=id[j]", "names[at+j]=0"),
        ("frames", "selected[i]=descriptors[slot]", "selected[i]=descriptors[i]"),
        ("session", "prior==4 and result!=0", "prior==4 and result==0"),
        ("session", "if result!=0: request=6", "if result!=0: request=7"),
        ("session", "cursor[2]+=1", "cursor[2]+=2"),
        ("conversion", "w[at+4]=next+1", "w[at+4]=next+2"),
        ("conversion", "reply or fields<count", "reply or fields>count"),
        ("conversion", "request=tag+4", "request=tag+3"),
        ("conversion", "w[at+1]=root", "w[at+1]=0"),
    ]
    for key, old, new in faults:
        prior, tests = focused(key, vectors)
        code = read(implementation(key))
        assert code.count(old) == 1, old
        entry = tmp / "fault.lsrk"
        entry.write_text(prior+code.replace(old, new)+tests)
        run(laser, "test", entry, fault=[key, old, new])
        counts[key] += 1
    folder = tmp/"registry-tests"
    counts["registry"] = 0
    code = read(here/"storage/registry.lsrk")
    for old,new in [("if slot!=0xffffffff:", "if true:"),
                    ("ctx.generation=generation","ctx.generation=0"),
                    ("item.surface=i","item.surface=order[i]"),
                    ("hook: tui_listener_hook(event)","hook: 0"),
                    ("dst[end]=10","dst[end]=0")]:
        assert code.count(old) == 1
        entry = folder/"fault.lsrk"
        entry.write_text(code.replace(old,new)+read(oracle/"registry.lsrk"))
        run(laser,"test",entry,fault=["registry",old,new])
        counts["registry"] += 1
    for key, old, new in [
        ("transport","frame.child=as_u32(words[at+4])","frame.child=0"),
        ("transport","rows[at+3]=row.data.ret_ty","rows[at+3]=0"),
        ("transport","strings.at(as_u32(item.payload)+i)","strings.at(i)"),
        ("messages", 's: b"Option(Some("', 's: b"Option("'),
        ("messages", 'b"plan arg type mismatch: expected "', 'b"wrong type: "'),
    ]:
        folder = tmp/(key+"-tests")
        source = read(folder/(key+".lsrk"))
        assert source.count(old)==1,old
        entry = folder/"fault.lsrk"
        entry.write_text(source.replace(old,new))
        run(laser,"test",entry,fault=[key,old,new])
        counts[key] = counts.get(key,0)+1
    assert all(counts.values())
    return counts


def cargo(verb, *args):
    return run("cargo", verb, "--offline", "--locked", "-p", "exact-tui-stub", *args,
               cwd=sandbox.work)


def tests():
    log = cargo("test", "--tests", "--", "--test-threads=1")
    names = sorted(re.findall(r"^test (\S+) \.\.\. ok$", log, re.M))
    assert len(names) == sum(map(int, re.findall(r"test result: ok\. (\d+) passed", log))) > 0
    return names


def generated():
    env["TUI_MESSAGES"]=str(tmp/"messages.rs")
    path = sandbox.crate / "examples/generated.rs"
    path.write_text('include!(env!("TUI_ABI"));\nmod messages { include!(env!("TUI_MESSAGES")); }\n' + read(oracle / "generated.rs", oracle / "args.rs",oracle/"message_inputs.rs",oracle/"adapter/pieces.rs",oracle/"piece_inputs.rs")
                    + '\nfn main(){println!("{} {} {}",surface_generated(),generated_arguments(|i,r,a,s|{check_pieces(i,r,a,s);check_message(i,r,a,s)}),float_inputs());}\n')
    if mode == "quick":
        path.write_text(path.read_text().replace("1_000_000", "4096"))
    cargo("rustc", "--example", "generated", "--", "-Copt-level=3", "-L", tmp, "-lstatic=joined","-lstatic=messages")
    n, m, f = map(int, run(target / "debug/examples/generated").split())
    assert min(n, m, f) >= (4096 if mode == "quick" else 1_000_000)
    path.unlink()
    return dict(signature=n, format=n, raster=n, fit=n, wire_string=n, listener_id=n, call_args=m, argument_pieces=m, messages=m, mount=f, pixel_width=f, pixel_height=f, cell_cols=f, cell_rows=f, number_reply=f)


def ledger(adapted):
    path=sandbox.crate/"src/surface_js.rs"
    counts="""ctx.pages.iter_mut().fold((0,0),|(rows,bytes),p|{
                let s=p.snapshot();
                (rows+s[5] as usize-usize::from(p.continues),bytes+s[6] as usize)
            })""" if adapted else """(ctx.gen_entries.len(),ctx.gen_entries.iter()
                .map(|r|r.2.as_ref().map_or(0,String::len)).sum())"""
    original=path.read_text()
    path.write_text(original+read(oracle/"ledger.rs").replace("COUNTS",counts))
    return original


def integrate():
    from integrate import replace_between
    from runpy import run_path
    graph = json.loads(run("cargo", "metadata", "--offline", "--locked", "--no-deps",
                           "--format-version", "1", cwd=sandbox.work))
    deps = [p["name"] for p in graph["packages"]
            if any(d["name"] == "exact-tui-stub" for d in p["dependencies"])]
    audit.start(tmp)
    stock = [] if mode == "quick" else tests()
    negative = audit.observe(tmp)
    expected = audit.instrument(tmp, "joined.rs")
    data["registry"] = registry.build(tmp)
    env["TUI_REGISTRY_READY"]="1"
    expected.update(controls.owner(tmp, "registry"))
    expected.update(controls.owner(tmp,"transport"))
    expected.update(audit.instrument(tmp,"messages.rs"))
    env["TUI_WIRE_READY"]="1"
    src = sandbox.crate / "src"
    install = run_path(str(oracle / "adapter/install.py"))
    install["install_wire"](src)
    install["install_surface"](src, replace_between)
    with (src / "lib.rs").open("a") as f:
        f.write('\n#[allow(unused_imports)] mod tui_abi { include!(env!("TUI_ABI")); }\n')
    (sandbox.crate / "build.rs").write_text("""
fn main() {
    let path=std::env::var("TUI_ABI").unwrap();
    let dir=std::path::Path::new(&path).parent().unwrap();
    println!("cargo:rustc-link-search=native={}",dir.display());
    println!("cargo:rustc-link-lib=static=joined");
    println!("cargo:rerun-if-changed={}/libjoined.a",dir.display());
}
""")
    adapted = [] if mode == "quick" else tests()
    assert adapted == stock
    seen = audit.observe(tmp)
    audit.start(tmp)
    ledger(True)
    answers = cargo("run", "--quiet", "--example", "harvest")
    assert answers == original, "adapted VM observations changed"
    if mode == "quick":
        assert expected == audit.observe(tmp), expected - audit.observe(tmp)
        entries = controls.public_entries(src,tmp)
        print(controls.public_controls(tmp, entries, original, cargo),flush=True)
        print("Reduced differential passed", info["generated"], flush=True)
        sys.exit()
    calls = audit.verify(expected, negative, seen, audit.observe(tmp))
    bypass = audit.bypass(tmp, expected, original)
    substitution = controls.substitute(tmp, expected, original)
    entries = controls.public_entries(src, tmp)
    public = controls.public_controls(tmp, entries, original, cargo)
    return dict(public_controls=public, claimed=False, dependents=deps, stock=len(stock), adapted=len(adapted),
                names=stock, calls=calls, bypass=bypass,
                substitution=substitution)


def benchmark():
    env["TRANSPORT"]=str(tmp/"transport.rs")
    env["SIGNATURE"] = str((oracle / "adapter/signature.rs").resolve())
    shutil.copyfile(oracle / "bench.rs", sandbox.crate / "examples/bench.rs")
    cargo("rustc", "--config", "profile.dev.package.exact-tui-stub.opt-level=3",
          "--example", "bench", "--", "-Copt-level=3", "-L", tmp, "-lstatic=joined", "-lstatic=transport")
    rows = ["sample,arm,elapsed_ns,max_rss_bytes,checksum"]
    checks = set()
    for i in range(9):
        arms = ["rust", "control", "k"]
        for arm in arms[i%3:] + arms[:i%3]:
            child = subprocess.Popen([target / "debug/examples/bench", arm],
                                     stdout=subprocess.PIPE, text=True)
            _, status, usage = os.wait4(child.pid, 0)
            child.returncode = os.waitstatus_to_exitcode(status)
            assert not child.returncode
            ns, value = map(int, child.stdout.read().split())
            checks.add(value)
            assert len(checks) == 1
            rss = usage.ru_maxrss * (1024 if platform.system()=="Linux" else 1)
            rows.append(f"{i},{arm},{ns},{rss},{value}")
            print(rows[-1], flush=True)
    (here / "bench.csv").write_text("\n".join(rows)+"\n")


if mode == "replay":
    print(replay())
    sys.exit()
if mode == "mutate":
    from mutations import mutate, report, storage_run
    names = sys.argv[2:] or [*SURFACE,"registry","transport","messages"]
    for name in ("transport","messages"):
        if name in names:
            storage_run(name,tmp,transport.files(name))
            names.remove(name)
    if "registry" in names:
        storage_run("registry", tmp, registry.files())
        names.remove("registry")
    for name in names:
        assert name in SURFACE
        mutate(name, tmp)
    report(names, tmp)
    sys.exit()

if mode == "check":
    from mutations import verify
    data["sweep_inputs"] = verify()
    from link import mach_probe
    data["mach_probe"] = mach_probe(tmp)

data["rustc"] = run("rustc", "--version").strip()
assert data["rustc"].startswith("rustc 1.100.1 ")
if mode=="check":
    run("rustc","--edition=2021","../../plan/oracle/debug_table.rs","-o",tmp/"debug_table")
    table=run(tmp/"debug_table")
    assert table==read(here/"vendor/plan/debug.lsrk")
    data["unicode_debug_sha256"]=hashlib.sha256(table.encode()).hexdigest()
data["rung1"] = archive()
for name in ("transport","messages"):
    data[name] = transport.build(tmp,name)
    if mode!="bench":
        entry = transport.stage(tmp/(name+"-tests"),name,tests=True)
        result = json.loads(run(laser,"test",entry,"--json"))
        assert result["ok"] and [e["status"] for e in result["entries"]] == ["complete"]
        assert result["passed"] == entry.read_text().count("pub fn test_tui_") > 0
        assert set(result["arms"]) == {"native-o3","native-asan-ubsan","pilot"}
        wasm = tmp/(name+".wasm")
        run(laser,"build",entry,"--target=wasm32","--release","--lean","-o",wasm)
        count = int(run("node","oracle/wasm.js",wasm))
        assert count == result["passed"]
        data[name+"_replay"] = dict(per_arm=count,arms=result["arms"],wasm=count)
if mode not in ("bench","quick"):
    data["registry_replay"] = registry_tests()
info = {}
if mode not in ("bench","quick"):
    info = replay()
    wasm = tmp / "surface.wasm"
    run(laser, "build", tmp / "replay.lsrk", "--target=wasm32", "--release", "--lean", "-o", wasm)
    info["wasm"] = int(run("node", "oracle/wasm.js", wasm))
    assert info["wasm"] == info["per_arm"]
    print(data["rung1"], info, flush=True)
if mode == "k":
    sys.exit()

import sandbox
sandbox.prepare()
if mode == "bench":
    benchmark()
    sys.exit()
harvest = sandbox.crate / "examples/harvest.rs"
harvest.write_text(harvest.read_text().replace("    rings();", "    live();\n    rings();")
                   + "\n" + read(oracle / "live.rs"))
stock_source=ledger(False)
original = cargo("run", "--quiet", "--example", "harvest")
(sandbox.crate/"src/surface_js.rs").write_text(stock_source)
assert original.startswith(vectors) and "callback " in original and "wire " in original
info["live"] = [s for s in original.splitlines() if s.startswith(("callback ", "wire "))]
info["generated"] = generated()
data["rung2"] = info
data["rung3"] = integrate()
info["mutations_refused"] = challenge()
(here / "evidence.json").write_text(json.dumps(data, indent=2)+"\n")
print(data["rung1"], info, data["rung3"]["adapted"])
