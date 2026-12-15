from pathlib import Path
import os,sys,re,subprocess,shutil,json,platform
env=os.environ
root=Path.cwd()
work=Path(env["TMPDIR"]).resolve()
mode=sys.argv[1:]
laser=env["LASER"]
commands=[]
def run(*args,cwd=work):
    args=list(map(str,args))
    commands.append(" ".join("laser" if a==laser else a.replace(str(work),"$WORK") for a in args))
    print(commands[-1],flush=True)
    result=subprocess.run(args,cwd=cwd,text=True,capture_output=True)
    if result.returncode:
        print(result.stdout[-1400:],result.stderr[-1400:])
        raise SystemExit(result.returncode)
    return result.stdout
src="\n".join(Path(p).read_text() for p in Path("order").read_text().splitlines())
unit="ordering.lsrk"
(work/unit).write_text(src)
path=Path("oracle/vectors.lsrk")
if mode!=["mutant"]:
    tree=Path(env["RUST_TREE"]).resolve()
    shutil.copyfile(tree/"apple/tool/src/build/order_file.rs",work/"order_file.rs")
    shutil.copyfile("oracle/reference.rs",work/"reference.rs")
    run("rustc","--edition=2021","--cfg","standalone","reference.rs","-o","reference")
    raw=run("./reference")
    if mode==["record"]: path.write_text(raw)
    if raw!=path.read_text(): sys.exit("Rust vectors differ")
tests=path.read_text()+"\n"+Path("oracle/private.lsrk").read_text()
(work/"cases.lsrk").write_text(src+"\n"+tests)
result=run(laser,"test","cases.lsrk","--json")
(work/"tests.json").write_text(result)
print(result[:250])
if mode==["mutant"]: sys.exit(0)
log=run(laser,"build",unit,"--release","--lean","--static-lib","libordering.a","--emit-abi","abi")
ok,total=map(int,re.search(r"(\d+)/(\d+) CheckIr",log).groups())
evidence=dict(exact3=env["EXACT3_PIN"],compiler=env["K_PIN"],host=platform.platform(),rustc=run("rustc","--version").strip(),
              commands=commands,lean=dict(approved=ok,residual=total-ok),tests=json.loads(result)["passed"],oracle="unchanged order_file module")
Path("evidence.json").write_text(json.dumps(evidence,indent=2)+"\n")
