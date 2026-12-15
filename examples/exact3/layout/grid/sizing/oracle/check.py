import shutil, struct, hashlib, json, os, platform, re, shlex, subprocess, sys, tempfile
from pathlib import Path

root = Path.cwd()
target = Path(os.environ["CARGO_TARGET_DIR"])
rust = Path(os.environ.get("RUST_TREE", ".")).resolve()
laser = os.environ["LASER"]
work = Path(tempfile.mkdtemp(dir=target, prefix="sizing_"))
evidence = dict(rust="fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f",
                compiler="dc92ac9bdf9c69cb80b57c2959c232341494323a",
                host=platform.platform(), commands=[])

def run(*args, cwd=root, reject=False):
    args = list(map(str, args))
    cmd = shlex.join(args)
    for path, key in [(work,"WORK"),(laser,"LASER"),(target,"CARGO_TARGET_DIR"),(root,"SIZING"),(rust,"RUST_TREE")]:
        cmd=cmd.replace(str(path),"$"+key)
    evidence["commands"].append(cmd)
    print(cmd,flush=True)
    p=subprocess.run(args,cwd=cwd,text=True,capture_output=True)
    if (p.returncode != 0) != reject:
        print(p.stdout[-3000:],p.stderr[-3000:])
        raise RuntimeError(cmd)
    return p.stdout

def harness(tree, name):
    logs=run("cargo","build","--offline","--locked","--release","-p","exact-layout-grid","--message-format=json",cwd=tree)
    deps={}
    for line in logs.splitlines():
        for f in json.loads(line).get("filenames",[]):
            if f.endswith(".rlib"):
                deps[Path(f).stem[3:].split("-")[0]]=Path(f)
    src=tree/"layout/grid/tests/grid_solver"
    tests=src.with_suffix(".rs").read_text().split("fn run_frame(")[0]
    cases=(src/"fractional_tracks.rs").read_text().replace("use super::*;","").replace("#[test]","")
    head,tail=cases.split("fn fractional_tracks_keep")
    (work/"fixture.rs").write_text(tests+head.replace("fn widths(","fn reference(")+"fn fractional_tracks_keep"+tail)
    dest=work/name
    (work/(name+".rs")).write_text(Path("oracle/harvest.rs").read_text())
    run("rustc","--edition=2021","-O","-Cpanic=abort","-Clto=thin",work/(name+".rs"),
        *["-Ldependency="+str(d) for d in sorted({p.parent for p in deps.values()})],
        *["--extern="+n+"="+str(deps[n]) for n in ("exact_layout","exact_layout_grid")],"-o",dest,cwd=tree)
    return dest

def trace():
    logs=run("cargo","build","--offline","--locked","-p","exact-layout-grid","--message-format=json",cwd=rust)
    deps={}
    for line in logs.splitlines():
        for f in json.loads(line).get("filenames",[]):
            if f.endswith(".rlib"):
                deps[Path(f).stem[3:].split("-")[0]]=Path(f)
    src=work/"src"
    shutil.copytree(rust/"layout/grid/src",src)
    shutil.copyfile("oracle/trace.rs",src/"trace.rs")
    (src/"driver.rs").write_text((src/"lib.rs").read_text()+"\nmod trace; fn main() { trace::traces(); }\n")
    run("rustc","--edition=2021","-Cpanic=abort",src/"driver.rs",
        *["-Ldependency="+str(d) for d in sorted({p.parent for p in deps.values()})],
        "--extern=exact_layout="+str(deps["exact_layout"]),"-o",work/"trace",cwd=rust)
    return run(work/"trace")

def source():
    return "\n".join(Path(p).read_text() for p in ["../vendor/layout/unit/lib.lsrk","../shared.lsrk","flex.lsrk","track_math.lsrk","spread.lsrk","axis.lsrk","groups.lsrk","step.lsrk"])

def replay(raw):
    for i,line in enumerate(raw.splitlines()):
        n,bases,bits,expected=map(json.loads,line.split("\t"))
        yield f"""pub fn test_gd_sz_fraction_{i}() -> bool:
	facets no_gc, fuel
	var tracks: Arena[GdTrack]=arena_new(0)
	var candidates: Arena[u32]=arena_new(0)
	var f=gd_sz_find_new(span: GdRange(start: 0, end: {len(bases)}), target: {n}, gaps: 0)
	var carry: f32=0.0"""
        for b,w in zip(bases,bits):
            yield f"\tif not tracks.push(gd_sz_fixture(base: {b}, bits: {w})): return false"
        yield """	while true:
		let status=gd_sz_find_step(edit f:, edit tracks:, edit candidates:, definite: true)
		if status==2: return false
		if status==1: break"""
        for j,(b,y) in enumerate(zip(bases,expected)):
            yield f"\tif gd_sz_expand_weight(edit carry:, q: f.fraction, w: gd_sz_weight(tracks[{j}]), base: {b})!={y}: return false"
        yield f"\tif gd_finalize_simple_tracks(edit tracks:, gap: 0, definite: true, basis: {n}, lower: 0, upper: LU_MAX, align: 0)!={n}: return false"
        for j,y in enumerate(expected):
            yield f"\tlet t{j}=tracks[{j}]"
            yield f"\tif t{j}.base!={y} or t{j}.start!={sum(expected[:j])}: return false"
        yield "\treturn true"

def trace_suite(raw):
    for line in raw.splitlines():
        case,steps,vals=line.split("\t")
        v=json.loads(vals)
        data=struct.pack("<"+"q"*len(v),*v)
        literal="".join("\\x%02x"%b for b in data)
        yield f'pub fn test_gd_sz_axis_{case}() -> u32:\n\tfacets no_gc, fuel\n\treturn gd_sz_replay(v: b"{literal}", steps: {steps})\n'

def main():
    src=work/"sizing.lsrk"
    src.write_text(source())
    proof=json.loads(run(laser,"verify",src,"--lean","--json"))
    assert proof["ok"] and proof["lean_certify_ok"]
    approved=proof["lean_approved_sites"]
    evidence["rung1"]=dict(approved=approved,residual=proof["lean_total_sites"]-approved)
    if sys.argv[1:]==["build"]: return
    raw=run(harness(rust,"harvest"))
    Path("oracle/fractional.tsv").write_text(raw)
    axes=trace()
    Path("oracle/traces.tsv").write_text(axes)
    src.write_text(source()+Path("oracle/fixture.lsrk").read_text()+"\n".join(replay(raw))+"\n"+Path("oracle/replay.lsrk").read_text()+"\n".join(trace_suite(axes)))
    result=json.loads(run(laser,"test",src,"--json"))
    print(result)
    assert result["ok"] and result["passed"]==len(raw.splitlines())+len(axes.splitlines())==64
    evidence["slice"]=result
    Path("evidence.json").write_text(json.dumps(evidence,indent=2)+"\n")

if __name__=="__main__":
    main()
