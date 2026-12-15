"""Return zero before each K call in a separate test build of the adapter."""
import os
from pathlib import Path
import re
import subprocess

root=Path(os.environ["D"])
copy=root/"skipped"
(copy/"k").mkdir(exist_ok=True,parents=True)
source=(root/"k/md.rs").read_text()
names={"request","video","range","caret","empty"}
for name in names:
    source,n=re.subn(rf"^pub fn md_{name}\(.*\) -> Result<.*> \{{",lambda m:m[0]+"\n    return Ok(0);",source,flags=re.M)
    if n!=1:raise ValueError(name)
(copy/"k/md.rs").write_text(source)
subprocess.run(["rustc","--edition","2021","-Awarnings","--crate-type","rlib","--crate-name","port",
                Path(os.environ['OVERLAY'])/"markdown/src/lib.rs","-o",copy/"libport.rlib"],
               env=dict(os.environ,D=str(copy)),check=True)
for path,expected in [(root,"ok"),(copy,"FAILED")]:
    subprocess.run(["rustc","--edition","2021","--test","oracle/bypass.rs",
                    "--extern","stock="+(root/"rlib").read_text(),
                    "--extern","port="+str(path/"libport.rlib"),"-L",f"native={root}/k","-o",path/"probe"],check=True)
    result=subprocess.run([path/"probe","--test-threads=1"],stdout=subprocess.PIPE,text=True)
    if (result.returncode==0)!=(path==root) or set(re.findall(rf"^test (\w+) \.\.\. {expected}$",result.stdout,re.M))!=names:
        raise SystemExit(result.stdout)
print("refused",len(names),"adapter bypasses against stock Rust")
