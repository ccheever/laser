"""Build the Loader provider separately to preserve its Plan type identity."""
from pathlib import Path
import hashlib, os, subprocess, json, re, shutil

def source():
    paths=[Path("vendor/loader/types.lsrk"),Path("vendor/base/text.lsrk"),Path("vendor/base/digest.lsrk")]
    paths.extend(Path("vendor/loader")/(n+".lsrk") for n in ("common","digest","exls","plan"))
    paths.append(Path("oracle/adapter/requests.lsrk"))
    return "\n".join(p.read_text() for p in paths).expandtabs(2)

def build(work):
    src=source()
    (work/"launch_provider.lsrk").write_text(src)
    shutil.copyfile("oracle/adapter/loader.rs",work/"loader_adapter.rs")
    (work/"launch.plan").write_bytes(bytes.fromhex(Path("vendor/loader/launch.hex").read_text()))
    cmd=["build","launch_provider.lsrk","--symbol-prefix","at_launch_","--release","--lean","--static-lib","liblaunch_provider.a","--emit-abi","abi"]
    env=dict(os.environ)
    if "AT_SDKROOT" in env:
        env.update(SDKROOT=env["AT_SDKROOT"],CLANG_NO_DEFAULT_CONFIG="1")
    p=subprocess.run([env["LASER"],*cmd],cwd=work,env=env,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    if p.returncode: print(p.stdout[:1200])
    p.check_returncode()
    a,n=map(int,re.search(r"(\d+)/(\d+) CheckIr sites approved by Lean",(work/"abi/launch_provider.rs").read_text()).groups())
    result=dict(command="laser "+" ".join(cmd),approved=a,residual=n-a,sha256=hashlib.sha256(src.encode()).hexdigest())
    (work/"provider.json").write_text(json.dumps(result))
    print(result,flush=True)

if __name__=="__main__":
    build(Path(os.environ["TMPDIR"]))
