from pathlib import Path
import sys,os,subprocess,tempfile
from join import join,sources,src
group=sys.argv[1]
sys.path.insert(0,str(src/group/"oracle"))
import harvest
source=join(["types"]+getattr(harvest,"dependencies",[])+sources(group))
with tempfile.TemporaryDirectory(dir=os.environ["TMPDIR"]) as tmp:
    path=Path(tmp)/"audit.lsrk"
    path.write_text(source+Path(sys.argv[2]).read_text())
    subprocess.run([os.environ["LASER"],"test",path,"--target=native64"],check=True,cwd=tmp)
