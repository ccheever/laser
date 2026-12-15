import json, os, platform, re, shlex, shutil, subprocess, sys
from pathlib import Path

root = Path.cwd()
target = Path(os.environ["CARGO_TARGET_DIR"]).resolve()
work = target / "cp_catalogue"
work.mkdir(parents=True, exist_ok=True)
os.environ["TMPDIR"] = str(work)
laser = os.environ["LASER"]
evidence = {"host": platform.platform(), "rungs": {"1": [], "2": [], "3": []}}

def run(rung, *cmd, cwd=work, **kwargs):
    label = shlex.join(map(str,cmd))
    for k in ["RUST_TREE","LASER","CARGO_TARGET_DIR"]:
        if os.getenv(k):
            label = label.replace(os.environ[k], "$"+k)
    label = label.replace(str(target), "$CARGO_TARGET_DIR").replace(str(root), ".")
    p = subprocess.run(cmd, cwd=cwd, capture_output=True, text=True, **kwargs)
    log = p.stdout + p.stderr
    if rung:
        step = dict(command=label, exit=p.returncode)
        evidence["rungs"][str(rung)].append(step)
        m = re.search(r'(\d+)/(\d+) sites', log)
        if m:
            step.update(approved=int(m[1]), residual=int(m[2])-int(m[1]))
    if p.returncode:
        print(log[-3000:])
        raise RuntimeError(label)
    if cmd[0]==laser: print(log[-400:])
    return p.stdout

def harvest():
    tree = Path(os.environ["RUST_TREE"]).resolve()
    env = dict(os.environ, CARGO_TARGET_DIR=str(target/"catalogue"))
    raw = run(2,"cargo","build","--offline","--locked","--config",'profile.dev.package."*".opt-level=0',
              "-p","exact-core-plan","--message-format=json", cwd=tree, env=env)
    items = [json.loads(line) for line in raw.splitlines()]
    libs = [Path(f) for i in items for f in i.get("filenames",[]) if f.endswith((".rlib",".so",".dylib"))]
    modules = ["exact_core_plan", "exact_plan"]
    args = sorted({f"-Ldependency={f.parent}" for f in libs})
    for name in modules:
        lib, = [f for f in libs if f.stem.split("-")[0]=="lib"+name]
        args.extend(["--extern",f"{name}={lib}"])
    env["OUT_DIR"], = [i["out_dir"] for i in items if "out_dir" in i and "exact-core-plan" in i["package_id"]]
    src = (root/"oracle/harvest.rs").read_text().replace('"src/',f'"{tree}/engine/core-plan/src/')
    (work/"harvest.rs").write_text(src)
    run(2,"rustc","--edition=2021",*args,"harvest.rs","-o","harvest",env=env)
    return run(2,"./harvest")

def join():
    return (root/"../types.lsrk").read_text()+"\n"+(root/"catalog.lsrk").read_text().split("\n",1)[1]

def tests(data):
    code = "\npub fn test_cp_catalogue_hosts() -> bool:\n"
    for row in data.splitlines():
        op, h, c, want = row.split()
        assert op=="viewport"
        code += f"\tif cp_catalogue_uikit_viewport(host: {h}, column: {c})!={want}: return false\n"
    return code+"\treturn true\n"

def main(mode):
    vectors = root/"oracle/vectors.tsv"
    if mode=="harvest":
        print(harvest(),end="")
        return
    evidence["rustc"]=run(None,"rustc","--version").strip()
    evidence["exact3"]=os.environ.get("EXACT3_PIN") or run(None,"git","rev-parse","HEAD",cwd=os.environ["RUST_TREE"]).strip()
    evidence["compiler"]=os.environ.get("LASER_PIN") or (Path(os.environ["KPORT"])/"compiler-pin").read_text().strip()
    data = vectors.read_text()
    assert harvest()==data, "reference vectors changed"
    shutil.copy(root/"../types.lsrk",work)
    shutil.copy(root/"catalog.lsrk",work)
    run(1,laser,"check","catalog.lsrk")
    src=join()
    (work/"catalogue.lsrk").write_text(src)
    run(1,laser,"build","catalogue.lsrk","--release","--lean","--emit-abi","abi","--static-lib","abi/libcatalogue.a")
    (work/"tests.lsrk").write_text(src+tests(data))
    run(2,laser,"test","tests.lsrk")
    evidence["vectors"]=len(data.splitlines())
    (root/"evidence.json").write_text(json.dumps(evidence,indent=2)+"\n")

if __name__=="__main__":
    main(sys.argv[1] if len(sys.argv)>1 else "all")
