"""Extend the lead's unchanged present runner with per-module fixed vectors."""
import csv
import json
import os
from pathlib import Path
import re
import shutil
import sys

root = Path.cwd()
sys.path.insert(0, str(root.parent / "oracle"))
import group as g
import fault_run as faults

base = g.S
extra = base / "policy"
extra.mkdir(exist_ok=True)
modules = Path("join.txt").read_text().splitlines()[1:]


def exports(src):
    return re.findall(r"@export_abi\npub fn (gv_\w+)", src)


def radix_source():
    snapshots = Path("../../../base/snapshot")
    vendor, = Path("../vendor/base").glob("*/radix.lsrk")
    body = vendor.read_bytes()
    if not snapshots.is_dir():
        # The combined checker validates every vendor before copying
        # just Vulkan to this directory. Verify the copy too.
        staged = Path(os.environ["CARGO_TARGET_DIR"]).resolve() / "vulkan_join/checkout"
        assert root == staged / "examples/exact3/gpu/vulkan/present", root
        published = json.loads((root/"evidence.json").read_text())["policy"]["radix"]
        assert faults.digest(body) == published["sha256"], vendor
        return published["snapshot"], body
    newest = max(p for p in snapshots.iterdir() if p.is_dir() and p.name.isdigit())
    assert body == (newest / "radix.lsrk").read_bytes(), (vendor, newest)
    return newest.name, body


def formatters():
    radix = radix_source()[1]
    worker = Path("../workers/messages.lsrk").read_bytes().split(b"// A caller lends")[0]
    native = Path("../adapter/reason.lsrk").read_bytes().split(b"fn gv_point_text")[0]
    return b"\n".join((radix,worker,native))


def providers(filename):
    if filename=="picture.lsrk":
        return (b'from "presentation.lsrk" import GvPictureEntry\n'
                b'from "swapchain.lsrk" import GvChainAcquisition, gv_swapchain_hold\n')
    if filename=="reason.lsrk":
        return b'from "shared.lsrk" import GvError\n'+formatters()
    if filename=="timing.lsrk":
        return b'from "shared.lsrk" import GvTiming\n'+Path("../core/timing.lsrk").read_bytes()+b"\n"
    if filename=="ownership.lsrk":
        return b'from "shared.lsrk" import GvAcquireSlot\n'
    if filename=="effects.lsrk":
        return b'from "shared.lsrk" import GvRequest, GvCompletion\n'
    return b""


def join_imports(src):
    imports={}
    body=[]
    for line in src.splitlines(keepends=True):
        if line.startswith('from "'):
            module,names=line.strip().split(" import ")
            imports.setdefault(module,set()).update(names.split(", "))
        else:
            body.append(line)
    return "".join(m+" import "+", ".join(sorted(v))+"\n" for m,v in imports.items())+"".join(body)


def build():
    src = "\n".join(Path(n).read_text() for n in ["present.lsrk", *modules])
    shutil.copyfile("../shared.lsrk",extra/"shared.lsrk")
    shutil.copyfile("../shared/device_fault.lsrk",extra/"device_fault.lsrk")
    for file in ("presentation.lsrk","swapchain.lsrk","surface.lsrk","native_result.lsrk","context.lsrk"):
        shutil.copyfile(Path("../shared",file),extra/file)
    src=providers("picture.lsrk").decode()+('from "shared.lsrk" import GvRequest, GvCompletion, GvAcquireSlot, GvTiming, GvError\n'
         +formatters().decode()+Path("../core/timing.lsrk").read_text()+"\n"+src)
    src=join_imports(src)
    (extra / "unit.lsrk").write_text(src)
    result = g.run([g.laser, "build", extra/"unit.lsrk", "--release", "--lean",
                    "--emit-abi", extra/"abi", "--static-lib", extra/"libpolicy.a"], "policy")
    approved, total = map(int, re.search(r"LEAN (\d+)/(\d+)", result).groups())
    return dict(approved=approved, total=total, residual=total-approved,
                sha256=faults.digest(src.encode()))


def native(focus=None):
    ws = base / "gpu"
    crate = ws / "vulkan"
    src = crate / "src/present.rs"
    shutil.copyfile(g.rust/"gpu/vulkan/src/present.rs", src)
    body=src.read_text()
    left=body[body.index("pub(super) fn left("):body.index("/// The host call a refusal")]
    lifetime=(crate/"tests/support/surface_lifetimes.rs").read_text()
    orders=lifetime[lifetime.index("#[derive(Clone, Copy, Debug)]"):lifetime.index("#[derive(Default)]")]
    orders+=lifetime[lifetime.index("fn permutations("):lifetime.index("struct Order {")]
    recreation=(crate/"tests/support/surface_recreation.rs").read_text()
    loop=recreation[recreation.index("for round in 2..40 {"):recreation.index("    arm(&d, Point::Present, 0, R::ERROR_OUT_OF_DATE_KHR);")]
    schedule=loop[:loop.index("        d.submit")].replace("d.resize_surface(SurfaceId(0), SIZE).unwrap();","resize(&mut d);")
    schedule=schedule.replace("live(&d)","d.cx.ledger.borrow().chains.len()")+"d.show(0).unwrap();\n    }"
    assert schedule.count("resize(&mut d)")==3
    with src.open("a") as handle:
        for filename in modules:
            handle.write("\n" + Path("oracle", Path(filename).stem+".in").read_text().replace("// INSERT_LEFT",left).replace("// INSERT_ORDERS",orders).replace("// RESIZE_SCHEDULE",schedule))
    # Only the fixture changes. Supply a clock and display-timing capability
    # that the portable WSI driver normally keeps disabled.
    driver=crate/"tests/presentation/driver.rs"
    shutil.copyfile(g.rust/"gpu/vulkan/tests/presentation/driver.rs",driver)
    shutil.copyfile(g.rust/"gpu/vulkan/src/timing.rs",crate/"src/timing.rs")
    driver.write_text(driver.read_text().replace("pub struct Context {",
        "pub struct Context { pub timing: Cell<bool>,").replace("Rc::new(Self {\n            handles,",
        "Rc::new(Self { timing: Cell::new(false),\n            handles,").replace(
        "pub fn display_timing(&self) -> bool {\n        false",
        "pub fn display_timing(&self) -> bool { self.timing.get()").replace(
        'unreachable!("this WSI model does not advertise display timing")', '3', 1))
    from driver import observe
    observe(driver)
    from driver import timing
    timing(crate)
    body = (crate / "tests/presentation.rs").read_text()
    android = (crate/"tests/support/surface_android.rs").read_text()
    probes = []
    for name in ("android_platform_enables", "a_missing_window"):
        start = android.index("#[test]\nfn " + name)
        probes.append(android[start:android.index("\n}", start)+2])
    (crate/"tests/gv_policy.rs").write_text(
        Path("../oracle/compare.in").read_text()+body[body.index("use ash::vk;"):]+"\n"+"\n".join(probes))
    (extra/"android.in").write_text("\n".join(probes))
    binding = (extra/"abi/unit.rs").read_text()
    def bypass(match):
        return match[0] + '\n    if std::env::var("GV_BYPASS").as_deref()==Ok("'+match[1]+'"){return Ok(0)}\n'
    (extra/"bridge.rs").write_text(re.sub(r"(?m)^pub fn (gv_\w+)\([^\n]+\{", bypass, binding))
    g.run(["rustc", "--edition=2024", "--crate-type=rlib", "--crate-name", "bridge",
           extra/"bridge.rs", "-L", f"native={extra}", "-lstatic=policy", "-o", extra/"libbridge.rlib"], "policy-bridge")
    output = g.run(["cargo", "rustc", "--offline", "--locked", "--release", "--manifest-path",
                    ws/"Cargo.toml", "-p", "exact-gpu-vulkan", "--test", "gv_policy",
                    "--features", "surface-tests", "--message-format=json", "--", "--extern",
                    f"bridge={extra}/libbridge.rlib"], "policy-cargo")
    binary = next(a["executable"] for a in map(json.loads, output.splitlines())
                  if a.get("executable") and a["target"]["name"]=="gv_policy")
    args = [binary, "--test-threads=1"]
    capture, calls = extra/"capture", extra/"calls"
    for path in (capture, calls):
        path.unlink(missing_ok=True)
    step_path=extra/"lifetime-steps"
    step_path.unlink(missing_ok=True)
    orders_path=extra/"orders"
    orders_path.unlink(missing_ok=True)
    payloads=extra/"payload-total"
    payloads.unlink(missing_ok=True)
    diagnostics=extra/"reason-total"
    diagnostics.unlink(missing_ok=True)
    total=extra/"loader-total"
    total.unlink(missing_ok=True)
    filters = {
        "payload.lsrk":["fault_payloads"],
        "faults.lsrk":["fault_delivery"],
        "frame.lsrk":["acquisition_order","frame_transitions","receipts","notice_lookups"],
        "effects.lsrk":["constructor_effects","closure_effects","paired_fence_closure","release_order"],
        "registry.lsrk":["ordered_views","lifetime_surface_projection"],
        "surface.lsrk":["admission_and_reads","remaining","replacement_and_closure",
                        "renewal_and_recovery","consecutive_replacements","lifetime_surface_projection"],
        "reason.lsrk":["diagnostics"],
        "batch.lsrk":["ordered_pictures"],
        "platform.lsrk":["platform_probes","loader_callbacks","generated_loader_lists",
                         "android_platform_enables","a_missing_window"],
    }
    log = g.run([*args, *filters[focus]] if focus else args, "policy-native", env={
        "GV_PAYLOAD_TOTAL":str(payloads),
        "GV_LIFETIME_STEPS":str(step_path),"GV_REASON_TOTAL":str(diagnostics),
        "GV_LOADER_COUNT":"512" if focus else "1000000","GV_LOADER_TOTAL":str(total),
        "GV_ORDERS":str(orders_path),"GV_CAPTURE":str(capture),"GV_CALLED":str(calls)})
    cases = re.findall(r"^test (.*?) \.\.\. ok$", log, re.M)
    assert len(calls.read_text().splitlines()) == len(capture.read_text().splitlines())
    pairs = list(zip(calls.read_text().splitlines(), capture.read_text().splitlines()))
    seen = {json.loads(row)[0]:case for case,row in pairs if "lifetime_surface_projection" not in case}
    for entry, case in seen.items():
        result = g.run([*args, "--exact", case], "bypass-"+entry, (101,), {"GV_BYPASS":entry})
        assert "differential "+entry in result and " ... FAILED" in result
    for filename in ([focus] if focus else modules):
        names = exports(Path(filename).read_text())
        assert names and set(names) <= seen.keys()
        rows = dict.fromkeys(row for _,row in pairs if json.loads(row)[0] in names)
        saved = Path("oracle", Path(filename).stem+"-vectors")
        data = "\n".join(rows)+"\n"
        if g.mode=="record":
            saved.write_text(data)
        assert saved.read_text()==data, saved
    generated = int(total.read_text()) if total.exists() else 0
    reasons=int(diagnostics.read_text()) if diagnostics.exists() else 0
    stored=int(payloads.read_text()) if payloads.exists() else 0
    if not focus: assert min(generated, reasons, stored) >= 1000000
    return dict(cases=cases, generated_lists=generated, generated_diagnostics=reasons, generated_payloads=stored,
                table_steps=int(step_path.read_text()) if step_path.exists() or not focus else 0,
                projected_orders=int(orders_path.read_text()) if orders_path.exists() or not focus else 0,
                comparisons=len(pairs), bypasses_refused=seen)


def replay(filename, prior):
    stem = Path(filename).stem
    work = extra/stem
    (work/"oracle").mkdir(exist_ok=True, parents=True)
    source = Path(filename).read_bytes()
    prefix = providers(filename)
    suffix=b"\n"+Path("present.lsrk").read_bytes() if filename=="frame.lsrk" else b""
    shutil.copyfile("../shared.lsrk",work/"shared.lsrk")
    shutil.copyfile("../shared/device_fault.lsrk",work/"device_fault.lsrk")
    for file in ("presentation.lsrk","swapchain.lsrk","surface.lsrk","native_result.lsrk","context.lsrk"):
        shutil.copyfile(Path("../shared",file),work/file)
    (work/"unit.lsrk").write_bytes(prefix+source+suffix)
    shutil.copyfile(Path("oracle",stem+"-vectors"),work/"oracle/vectors")
    shutil.copyfile(Path("oracle",stem+".lsrk"),work/"oracle/guards.lsrk")
    g.S = work
    os.chdir(work)
    result = g.replay(exports(source.decode()))
    os.chdir(root)
    g.S = base
    tests = faults.test_exports((work/"tests").read_bytes())
    tests=suffix+tests
    files = {"prefix":prefix, filename:source, "tests":tests,
             "wasm.cjs":Path("../oracle/wasm.cjs").read_bytes()}
    if filename=="frame.lsrk":
        for file in ("native_result.lsrk","shared.lsrk","context.lsrk","swapchain.lsrk"):
            files[file]=(work/file).read_bytes()
    if filename=="registry.lsrk":
        files["surface.lsrk"]=(work/"surface.lsrk").read_bytes()
    if filename=="batch.lsrk":
        files["presentation.lsrk"]=(work/"presentation.lsrk").read_bytes()
    if filename=="picture.lsrk":
        for file in ("presentation.lsrk","swapchain.lsrk"):
            files[file]=(work/file).read_bytes()
    if filename=="faults.lsrk":
        files["device_fault.lsrk"]=Path("../shared/device_fault.lsrk").read_bytes()
    if b'from "shared.lsrk"' in prefix:
        files["shared.lsrk"]=Path("../shared.lsrk").read_bytes()
    (work/"wasm.lsrk").write_bytes(prefix+source+b"\n"+tests)
    g.run([g.laser,"build",work/"wasm.lsrk","--target=wasm32","--release","--lean","-o",work/"wasm.wasm"],stem+"-wasm")
    count = int(g.run(["node","../oracle/wasm.cjs",work/"wasm.wasm"],stem+"-wasm-tests"))
    assert count == result["tests"]
    result["wasm"] = count
    result["vectors_sha256"] = faults.digest((work/"oracle/vectors").read_bytes())
    if g.mode=="test":
        return result
    cmds = faults.commands(f"cat prefix {filename} tests > mutated.lsrk && ")
    if filename=="surface.lsrk":
        # The candidate and the shared module have the same basename.
        # Keep the candidate byte-identical for kmutate. Rename only
        # the sibling in the staged compiler input.
        files["views.lsrk"]=(work/"surface.lsrk").read_bytes()
        cmds=faults.commands("""sed 's/^from "surface.lsrk"/from "views.lsrk"/' surface.lsrk > mutated.lsrk && cat tests >> mutated.lsrk && """)
    key = "present/"+stem
    cache = work/"sweep.json"
    saved = prior.get("mutations")
    if cache.exists() and (not saved or saved["files"]!=faults.inputs(files)):
        saved = json.loads(cache.read_text())
    if saved and faults.matches(key,saved,files,cmds):
        result["mutations"]=saved
    else:
        report, survivors = faults.campaign(key,filename,files,cmds)
        found=[[r[k] for k in ("file","line","was","became","source")] for r in survivors]
        result["mutations"]=dict(report,equivalent=found)
    with Path("oracle/mutation-survivors.tsv").open() as f:
        accepted=[[r[k] for k in ("file","line","was","became","source")]
                  for r in csv.DictReader(f,delimiter="\t") if r["file"]==filename and r["reason"].strip()]
    assert sorted(result["mutations"]["equivalent"])==sorted(accepted), result["mutations"]["equivalent"]
    cache.write_text(json.dumps(result["mutations"]))
    return result


def handoffs():
    import laser_report
    checks=Path("oracle/handoffs.lsrk").read_bytes()
    files={}
    for name in re.findall(rb'^from "(\w+\.lsrk)"',checks,re.M):
        file=name.decode()
        shutil.copyfile(Path("../shared",file),extra/file)
        files[file]=faults.digest((extra/file).read_bytes())
    unit=extra/"handoffs.lsrk"
    unit.write_text(join_imports(checks.decode()+"\n"+(extra/"unit.lsrk").read_text()))
    result=json.loads(g.run([g.laser,"test",unit,"--json"],"handoffs"))
    laser_report.check(result,unit)
    wasm=extra/"handoffs.wasm"
    g.run([g.laser,"build",unit,"--target=wasm32","--release","--lean","-o",wasm],"handoffs-wasm")
    count=int(g.run(["node","../oracle/wasm.cjs",wasm],"handoffs-wasm-tests"))
    assert count==result["passed"]==checks.count(b"pub fn test_")
    return dict(tests=count,arms=result["arms"],wasm=count,modules=files,source=faults.digest(checks))


def repros():
    checks={}
    for name,source in (("loader","platform"),("queue","effects"),("recreation","surface"),
                        ("lifetime","registry"),("fences","effects")):
        unit=extra/(name+"_boundary.lsrk")
        src=source+".lsrk"
        unit.write_bytes(providers(src)+Path(src).read_bytes()+b"\n"+Path("repro",name+".lsrk").read_bytes())
        result=json.loads(g.run([g.laser,"test",unit,"--json"],"boundary-"+name))
        assert result["passed"]>0
        checks[name]=result["passed"]
    return checks


def main():
    version = g.run([g.laser, "--version"], "compiler")
    pin = re.search(r"git=([0-9a-f]+)",version)[1]
    assert pin == os.environ["K_PIN"]
    with Path("coverage.csv").open() as f:
        rows=list(csv.DictReader(f))
    with Path("../GROUPS.tsv").open() as f:
        assigned=next(row for row in csv.DictReader(f,delimiter="\t") if row["group"]=="present")
    assert sorted(r["rust_path"] for r in rows)==sorted(assigned["paths"].split(","))
    for row in rows:
        assert len((g.rust/row["rust_path"]).read_bytes().splitlines())==int(row["rust_lines"])
        assert all(Path(f).is_file() for f in row["k_paths"].split())
    path = root/"evidence.json"
    old = json.loads(path.read_text()).get("policy", {}) if path.exists() else {}
    previous=path.read_bytes() if path.exists() else None
    try:
        g.main()
        data = json.loads(path.read_text()) if g.mode!="test" else {}
    finally:
        if previous is not None:
            path.write_bytes(previous)
    first=base/"primary.lsrk"
    first.write_bytes((base/"unit.lsrk").read_bytes()+b"\n"+faults.test_exports((base/"tests").read_bytes()))
    g.run([g.laser,"build",first,"--target=wasm32","--release","--lean","-o",base/"primary.wasm"],"primary-wasm")
    wasm=int(g.run(["node","../oracle/wasm.cjs",base/"primary.wasm"],"primary-wasm-tests"))
    if g.mode!="test":
        assert wasm==data["replay"]["tests"]
        data["replay"]["wasm"]=wasm
    snapshot,radix=radix_source()
    print("radix matches base",snapshot,flush=True)
    policy = dict(radix=dict(snapshot=snapshot,sha256=faults.digest(radix)),lean=build(), native=native())
    policy["repro"]=repros()
    policy["handoffs"]=handoffs()
    import integrate
    policy["portable"]=integrate.check(g,extra)
    policy["crate"]=integrate.suite(g,extra,policy["portable"]["entries"])
    for filename in modules:
        policy[filename]=replay(filename,old.get(filename,{}))
    if g.mode!="test":
        reports=[data["replay"]]+[policy[f] for f in modules]
        sweeps=[data["mutations"]]+[policy[f]["mutations"] for f in modules]
        counts={field:sum(r[field] for r in reports) for field in ("vectors","tests","wasm")}
        counts["seeded"]=sum(s.get("seeded",s.get("total")) for s in sweeps)
        counts["refused"]=sum(s["refused"] for s in sweeps)
        data.update(policy=policy, commands=g.commands, compiler=pin, totals=counts)
        path.write_text(json.dumps(data,indent=2)+"\n")


if __name__=="__main__":
    main()
