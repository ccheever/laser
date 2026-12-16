"""Generate all build products in scratch. Never change the source oracle."""
from collections import Counter
import json
import os
from pathlib import Path
import platform
import re
import shutil
import subprocess
import sys

from replay import replay
from modules import local, native

env = os.environ
work = Path(env["TMPDIR"])
laser = env["LASER"]
mode = sys.argv[1] if len(sys.argv) > 1 else "check"
source = work / "terminal.lsrk"
archive = work / "libterminal.a"
committed = Path("oracle/vectors.txt")
tree = work / "reference"
crate = tree / "host/terminal"
evidence = dict(host=platform.platform(), compiler=env["K_PIN"], rust=env["EXACT3_PIN"],
                rustc=subprocess.check_output(["rustc", "--version"], text=True).strip(),
                commands=[])
assert evidence["rustc"].startswith("rustc 1.100.1 ")

def base_versions():
    snapshots=sorted(Path("../../base/snapshot").glob("[0-9][0-9][0-9]"))
    assert snapshots, "published Exact3 base snapshots required"
    versions={}
    for path in sorted(Path("vendor/base").glob("*.lsrk")):
        matching=[d.name for d in snapshots if (d/path.name).is_file()
                  and (d/path.name).read_bytes()==path.read_bytes()]
        print(path, "matches", matching, flush=True)
        assert matching and matching[-1]==snapshots[-1].name, path
        versions[path.name]=matching[-1]
    return versions

evidence["base"]=base_versions()
from width_bounds import width_bounds
evidence["width_bounds"]=width_bounds()

def run(*args, cwd=None, refuse=False, answer_fault=None):
    label = " ".join(map(str,args)).replace(laser,"laser").replace(str(work),"$TMPDIR")
    label=label.replace(env["CARGO_TARGET_DIR"],"$CARGO_TARGET_DIR")
    child=env
    if answer_fault:
        label="TERM_SKIP="+answer_fault+" "+label
        child=dict(env,TERM_SKIP=answer_fault,TERM_SKIPPED=str(work/"skipped"))
    print(label, flush=True)
    p = subprocess.run(args, env=child, cwd=cwd, text=True, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    evidence["commands"].append([label, p.returncode])
    if ((p.returncode != 0) != bool(refuse or answer_fault)
            or (refuse and p.returncode != 1)
            or (answer_fault and ("test answers ... FAILED" not in p.stdout
                                 or "assertion" not in p.stdout))):
        (work/"failure.log").write_text(label+"\n"+p.stdout+"\n"+p.stderr)
        print(p.stdout[-4000:], p.stderr[-4000:])
        raise RuntimeError(label)
    return p.stdout

def cargo(command, *args):
    return run("cargo",command,"--offline","--locked","-p","exact-terminal",*args,cwd=tree)

def stock():
    if not env.get("RUST_TREE"): raise SystemExit("set RUST_TREE to the pinned reference tree")
    rust = Path(env["RUST_TREE"]).resolve()
    assert (rust/"host/terminal/src/lib.rs").is_file()
    if not tree.exists():
        shutil.copytree(rust, tree, symlinks=True, ignore=shutil.ignore_patterns(".git","target"))
    shutil.rmtree(crate)
    shutil.copytree(rust/"host/terminal", crate)
    (crate/"src/lib.rs").touch()
    (crate/"build.rs").touch()  # retire any cached adapter build script
    (crate/"examples").mkdir(exist_ok=True)

def test(code, vectors):
    file = work / "cases.lsrk"
    file.write_text(native(code,work)+"\n"+replay(vectors))
    result = json.loads(run(laser,"test",file,"--native-timeout-ms","3600000","--json"))
    assert result["ok"] and result["passed"] > 0, result
    assert result["test_report_version"]==2 and not result["entry_errors"]
    entry,=result["entries"]
    assert entry["path"]==str(file) and entry["status"]=="complete",entry
    expected=re.findall(r"^(?:pub )?fn (test_\w+)\(",file.read_text(),re.M)
    assert not entry["imported_tests"] and not entry["error"]
    assert len(expected)==result["passed"] and Counter(expected)==Counter(
        t["name"] for t in entry["tests"] if t["status"]=="passed")
    evidence["replay_entry"]=dict(version=2,status=entry["status"],tests=len(expected))
    return result["passed"]

code = Path("vendor/base/codec.lsrk").read_text()+Path("vendor/base/radix.lsrk").read_text()+Path("vendor/base/table.lsrk").read_text()+Path("vendor/base/text.lsrk").read_text()+"\n"+"\n".join(f.read_text() for f in sorted(Path(".").glob("*.lsrk")))
code="\n".join(f.read_text() for f in sorted(Path("vendor/text/tables").glob("*.lsrk")))+"\n"+code
code=Path("vendor/width/data.lsrk").read_text()+"\n"+code
code=local(code)
if mode=="replay":
    print(test(code, committed.read_text()))
    sys.exit()
source.write_text(native(code,work))
build = json.loads(run(laser,"build",source,"--release","--lean","--emit-abi",work,
                       "--static-lib",archive,"--json"))
assert build["ok"] and build["verification_mode"]=="lean4"
evidence["rung1"] = dict(approved=build["lean_approved"],
                         residual=build["lean_total"]-build["lean_approved"])
env["TERM_BINDINGS"] = str(work/"terminal.rs")
if mode=="build":
    print(evidence["rung1"])
    sys.exit()
stock()
for var in ("TERM_SKIP","TERM_PERTURB","TERM_WATCH"): env.pop(var,None)
if mode=="check" or mode=="record":
    from sweeps import verify
    evidence["sweeps"]=verify()
    stock_log=cargo("test")
    evidence["reference_passed"]=sum(map(int,re.findall(r"test result: ok\. (\d+) passed",stock_log)))
    assert evidence["reference_passed"]
if mode=="bench":
    shutil.copyfile("oracle/bench.rs",crate/"examples/bench.rs")
    cargo("rustc","--config","profile.dev.package.exact-terminal.opt-level=3",
          "--example","bench","--","-Copt-level=3","-L",work,"-lstatic=terminal")
    bench = Path(env["CARGO_TARGET_DIR"])/"debug/examples/bench"
    samples = run(bench)
    if platform.system()=="Linux":
        peaks=[run(bench,arm) for arm in ("rust","k")]
        assert peaks[0].split(",")[-1]==peaks[1].split(",")[-1]==samples.split(",")[-1]
        memory="arm,process_high_water_kib,checksum\n"+"".join(peaks)
        print(memory)
        (work/"memory.csv").write_text(memory)
    print(samples)
    (work/"bench.csv").write_text(samples)
    sys.exit()
if mode in ("width","check","record"):
    output=run("cargo","build","--offline","--locked","-p","unicode-width","--message-format=json",cwd=tree)
    package=next(json.loads(line) for line in output.splitlines() if '"manifest_path"' in line and json.loads(line).get("target",{}).get("name")=="unicode_width")
    width=crate/"examples/width"
    shutil.copytree(Path(package["manifest_path"]).parent/"src",width)
    with (width/"width_info.rs").open("a") as f:
        f.write("\nimpl WidthInfo {pub fn bits(self)->u16{self.0}}\n")
    shutil.copyfile("oracle/width_table.rs",crate/"examples/width_table.rs")
    cargo("rustc","--features","png-images","--example","width_table","--","-Copt-level=3")
    table=run(Path(env["CARGO_TARGET_DIR"])/"debug/examples/width_table")
    committed_width=Path("vendor/width/data.lsrk")
    if mode=="width":
        (work/"data.lsrk").write_text(table)
        sys.exit()
    assert table==committed_width.read_text()
    (crate/"examples/width_table.rs").unlink()
env["TERM_VECTORS"] = str(work/"vectors.txt")
shutil.copyfile("oracle/harvest.rs",crate/"examples/harvest.rs")
def original(module,begin,end):
    s=(crate/("src/"+module+".rs")).read_text()
    start=s.index(begin)
    return s[start:s.index(end,start)]

publication=original("host","let shown_set:", "self.presented = Some(painted);")
(crate/"examples/publication.inc").write_text("{"+publication+"}")
motion=original("input","let len = text.graphemes(true).count();","if self.caret != next {")
(crate/"examples/motion.inc").write_text("{"+motion+"Ok(Some(After::At(next)))}")
edit=original("input","let mut boundaries = value.grapheme_indices","self.field_text.insert(node, value.clone());")
edit=edit.replace("return Ok(());","return None;").replace("self.caret = value","let caret = value")
(crate/"examples/edit.inc").write_text("{"+edit+"Some((value,caret))}")
offer=original("measure","let preserve_ws = matches!", "let mut max_w_cols")
(crate/"examples/offer.inc").write_text("{"+offer+"(max_cols,preserve_ws)}")
scroll=original("host","let max_off = (content_h - ph).max(0.0);\n                    let desired", "if (next - cur)")
paste=original("input","let clean: String", "self.edit_field(node, self.caret..")
queries=original("vt","let queries = out.matches", "if queries > 0")
view=original("inline","let max_app_rows =", "let painted = host.stage_slice(from")
(crate/"examples/scroll.inc").write_text("{"+scroll+"next}")
(crate/"examples/paste.inc").write_text("{"+paste+"clean}")
(crate/"examples/queries.inc").write_text("{"+queries+"queries}")
(crate/"examples/view.inc").write_text("{"+view+"(from,show)}")
raster = (crate/"src/raster.rs").read_text()
(crate/"examples/scalar.inc").write_text(raster[raster.index("fn fast_single_width("):raster.index("/// Blit a 12-byte")])
(crate/"examples/blit.inc").write_text(original("raster","fn blit_cells_raw(","/// Compute "))
(crate/"examples/fit.inc").write_text(raster[raster.index("fn fit_rect("):raster.index("/// Map a 6-bit")])
shutil.copyfile("oracle/adapter/pack.rs",crate/"examples/pack.inc")
paint = (crate/"src/paint.rs").read_text()
(crate/"examples/field.inc").write_text(paint[paint.index("pub struct FieldHits"):paint.index("#[allow(clippy::too_many_arguments)]",paint.index("struct FieldCell"))])
viewport=original("paint","let width = rect.w.max(1) as usize;\n    let FieldLayout","\n}\n\n#[cfg(test)]")
(crate/"examples/viewport.inc").write_text("{"+viewport+"}")
link = original("grid","    pub fn link(&mut self, url:", "    /// Switch the open hyperlink")
(crate/"examples/link.inc").write_text("impl Links {"+link+"}")
grid = (crate/"src/grid.rs").read_text()
(crate/"examples/sgr.inc").write_text(grid[grid.index("fn sgr_colors("):grid.index("#[cfg(test)]",grid.index("fn sgr_colors("))])
image = (crate/"src/image.rs").read_text()
fixtures = (crate/"src/image_tests.rs").read_text()
unix = (crate/"src/term/unix.rs").read_text()
poll_head=unix[unix.index("let readable = PollFlags"):unix.index("let wfd = wake_raw")]
poll_body=unix[unix.index("let stdin_ready = fds[0]"):unix.index("        }\n        Ok(_) => Ok(Some")]
(crate/"examples/poll.inc").write_text("{"+poll_head+poll_body+"}")
(crate/"examples/osc.inc").write_text(unix[unix.index("fn parse_osc11_dark"):unix.index("/// Best-effort")])
private = image[image.index("use crate::grid::Rgb;"):]
private += fixtures[fixtures.index("fn crc32"):fixtures.index("/// The header cases")]
(crate/"examples/image_private.inc").write_text(private)
if mode!="harvest":
    shutil.copyfile("oracle/adapter/keys.rs",crate/"examples/decoder.inc")
    metrics=original("measure","let mut max_w_cols = 0;","\n    }\n}")
    (crate/"examples/metrics.inc").write_text("{"+metrics.replace("Metrics::new(","[",1).rstrip()[:-1]+"]}")
    cap=original("keys","const MAX_PASTE_BYTES:", ";")+";\n"
    (crate/"examples/expanded.inc").write_text(cap+Path("oracle/expanded.rs").read_text())
    shutil.copyfile("oracle/adapter/clusters.rs",crate/"examples/clusters.inc")
    shutil.copyfile("oracle/generated.rs",crate/"examples/generated.rs")
    cargo("rustc","--features","png-images","--example","generated","--","-Copt-level=3","-Coverflow-checks=yes","-L",work,"-lstatic=terminal")
    counts=run(Path(env["CARGO_TARGET_DIR"])/"debug/examples/generated")
    print(counts,flush=True)
    evidence["generated"]={op:int(n) for op,n in map(str.split,counts.splitlines())}
    assert set(evidence["generated"])==set("stream decoder parse chord format fit mode link paste query cluster header osc color protocol grapheme width rows glyph edit shortcut scalar blit piece trim field viewport motion publication cache overlay fixture line metrics reduce write hit scroller primary digit columns offer room window".split())
    assert min(evidence["generated"].values())>=1_000_000
    (crate/"examples/generated.rs").unlink()
    from floats import compare
    floating=compare(crate,work,run)
    assert not (floating.keys() & evidence["generated"].keys())
    evidence["generated"].update(floating)
    print(floating,flush=True)
    if mode=="generated": sys.exit()
# Compile a carrier fixture in the existing sibling Cargo package. The
# terminal package and its dependency graph are left unchanged.
env["TERM_MODULE"]=str(work/"terminal.ibc")
builder=tree/"js/ibex-compile/examples/terminal_fixture.rs"
builder.parent.mkdir(exist_ok=True)
shutil.copyfile("oracle/ibex_build.rs",builder)
run("cargo","run","--offline","--locked","-p","exact-js-ibex-compile","--example","terminal_fixture",cwd=tree)
builder.unlink()
shutil.copyfile("oracle/ibex_calls.rs",crate/"examples/ibex_calls.rs")
def vm_calls():
    return cargo("run","--features","ibex","--example","ibex_calls").splitlines()
carrier=vm_calls()
assert carrier and all(row.startswith("ibex ") for row in carrier)
assert {row.split()[1] for row in carrier}=={"echo","missing","fail"}
cargo("run","--features","png-images","--example","harvest")
# Use the exact method bodies under the two reference arithmetic profiles.
probe=work/"rect.rs"
probe.write_text(original("grid","pub struct CellRect","/// The screen.")+Path("oracle/rectangles.rs").read_text())
edge=[]
for checks in ("no","yes"):
    run("rustc","-O","-Coverflow-checks="+checks,probe,"-o",work/"rect")
    edge.append(run(work/"rect").splitlines())
assert len(edge[0])==len(edge[1]) and edge[0]
with Path(env["TERM_VECTORS"]).open("a") as f:
    for a,b in zip(*edge):
        assert a.split()[:-1]==b.split()[:-1]
        if a.startswith("edge "):
            assert a.split()[-1]!="2"
            print(a,b.split()[-1],file=f)
        else:
            assert a.startswith("intersection ") and int(a.split()[-1])&0xffffffff < 1<<31
            checked=int(b.split()[-1])
            fault={2**64-1:1,2**64-2:2}.get(checked,0)
            assert fault or a==b
            print(a,fault,file=f)
with Path(env["TERM_VECTORS"]).open("a") as f:
    for call in carrier:
        print(*call.split()[:5],file=f)
vectors = Path(env["TERM_VECTORS"]).read_text()
if mode=="harvest": sys.exit()
assert committed.read_text()==vectors, "reference drift"
count = test(code,vectors)
evidence["rung2"] = dict(three_arm_tests=count, vectors=Counter(l.split()[0] for l in vectors.splitlines()))
run(laser,"build",work/"cases.lsrk","--target=wasm32","--release","--lean","-o",work/"terminal.wasm")
evidence["wasm"] = int(run("node","oracle/wasm.js",work/"terminal.wasm"))
assert evidence["wasm"]==count
from adapter import adapt
import profiles
stock_profile=profiles.profile_source(crate,False)
env["TERM_LIB"] = str(work)
(crate/"examples/harvest.rs").unlink()
adapt(crate, work)
evidence["overflow_profiles"]=profiles.compare(stock_profile,crate,work,run)
from adapter.perturb import consumers
consumers(crate)
for name in ("keys","measure"):
    production=(crate/f"src/{name}.rs").read_text().split("#[cfg(test)]",1)[0]
    assert not re.search(r"vte::|unicode_(width|segmentation)::|Unicode(Segmentation|WidthStr)::|\.(graphemes|grapheme_indices|width)\(",production), name
from adapter.trace import answer_controls, trace, calls, negative_controls, require_witnesses
env["TERM_BINDINGS"]=trace(env["TERM_BINDINGS"], work)
evidence["integration"] = {}
for package in ("exact-terminal","llp-terminal"):
    witness=work/(package+".calls")
    witness.write_text("")
    env["TERM_WITNESS"]=str(witness)
    log = run("cargo","test","--offline","--locked","-p",package,cwd=tree)
    totals = re.findall(r"test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored",log)
    passed, failed, ignored = map(sum,zip(*[map(int,row) for row in totals]))
    assert passed and not failed
    if package=="exact-terminal": assert evidence["reference_passed"]==passed
    exercised=calls(log,witness)
    assert len(exercised)==passed and any(exercised.values()), (passed,exercised)
    require_witnesses(exercised,package)
    bypass=negative_controls(exercised,package,tree,work,run)
    evidence["integration"][package] = dict(passed=passed,ignored=ignored,negative_controls=bypass,
        through_k=sum(bool(v) for v in exercised.values()),calls=exercised)
    print(package,passed,"passed",evidence["integration"][package]["through_k"],"called K",flush=True)


evidence["answer_controls"]=answer_controls(evidence["integration"],work,run)
controls=[c for pkg in evidence["integration"].values() for c in pkg["negative_controls"].values()]
evidence["answer_perturbations"]=dict(entries=len(controls),
    detected=Counter(c["perturbed"]["refused_by"] for c in controls),
    trace_only_skips=Counter(c["perturbed"]["refused_by"] for c in controls if c["refused_by"]=="trace"))

# Additional opt-in path. Keep the default Cargo counts separate.
env["TERM_WITNESS"]=str(work/"ibex.calls")
(work/"ibex.calls").write_text("")
actual=vm_calls()
assert actual==carrier, "Ibex return, public error or fault count differs"
assert "term_ibex_next" in (work/"ibex.calls").read_text()
evidence["ibex_calls"]=dict(Counter(call.split()[1] for call in actual))
(crate/"examples/ibex_calls.rs").unlink()
ibex_log=cargo("test","--features","ibex")
evidence["with_ibex_feature"]=sum(map(int,re.findall(r"test result: ok\. (\d+) passed",ibex_log)))
assert evidence["with_ibex_feature"]
from mutations import seeds
from subset import subset

evidence["rung2"]["mutations_refused"]=[]
for label,(old,new) in seeds.items():
    name=label.split("_")[0]
    target = local(Path(name+".lsrk").read_text())
    assert code.count(target)==1 and target.count(old)==1, name
    mutated = code.replace(target,target.replace(old,new))
    file = work/("fault_"+label+".lsrk")
    file.write_text(subset(mutated,vectors,name))
    fault=json.loads(run(laser,"test",file,"--native-timeout-ms","3600000","--json",refuse=True))
    assert fault["test_report_version"]==2 and not fault["ok"] and fault["failed"]>0, label
    entry,=fault["entries"]
    assert not fault["entry_errors"] and entry["status"]=="complete" and entry["path"]==str(file),label
    assert any(t["status"]=="failed" and t["name"].startswith("test_") for t in entry["tests"]),label
    evidence["rung2"]["mutations_refused"].append(label)
(work/"evidence.json").write_text(json.dumps(evidence,indent=2)+"\n")
print(evidence["rung1"],evidence["rung2"])
