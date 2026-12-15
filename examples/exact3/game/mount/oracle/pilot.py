"""Link a mutation-only driver with the local checkout's Pilot libraries."""
from pathlib import Path
import json,os,subprocess as sp

def make(tmp):
    checkout=Path(__file__).resolve().parents[5]
    build=sp.check_output(["cargo","build","--locked","--offline","--release",
                           "--message-format=json","-p","laser-pilot","-p","laser-ir","-p","laser-syntax"],
                          cwd=checkout,env=dict(os.environ,CARGO_PROFILE_RELEASE_LTO="off"),text=True)
    libs={}
    for line in build.splitlines():
        info=json.loads(line)
        for file in info.get("filenames",[]):
            if file.endswith(".rlib"):
                libs[info["target"]["name"]]=file
    out=tmp/"mutation-pilot"
    flags=[]
    for name in ["laser_pilot","laser_ir","laser_syntax"]:
        path=libs[name]
        flags+=["--extern",name+"="+path,"-Ldependency="+str(Path(path).parent)]
    sp.run(["rustc","--edition=2024","-O","oracle/pilot.rs",*flags,"-o",out],check=True)
    return out

if __name__=="__main__":
    print(make(Path(os.environ["TMPDIR"])))
