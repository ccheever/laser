"""Fast independent check of the sorted byte index."""
import os,pathlib,subprocess,tempfile
env=os.environ.copy()
env["N"]="4096"
with tempfile.TemporaryDirectory(dir=env["TMPDIR"]) as tmp:
    w=pathlib.Path(tmp)
    env["TINY_ABI"]=str(w/"registry.rs")
    subprocess.run([env["LASER"],"build","registry.lsrk","--release","--lean","--static-lib",w/"libregistry.a","--emit-abi",w],check=True)
    subprocess.run(["rustc","--edition=2021","-O","oracle/registry.rs","-L","native="+tmp,"-l","static=registry","-o",w/"oracle"],env=env,check=True)
    subprocess.run([w/"oracle"],env=env,check=True)
