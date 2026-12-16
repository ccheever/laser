from pathlib import Path
import os,re,runpy,sys
folder=Path(__file__).resolve().parent
sys.path.insert(0,str(folder.parents[1]/"oracle"))
from run import run
from workspace import prepare
from integrate import flags_for

def check(count):
    root=prepare("numbers")
    src=root/"text/engine/src"
    runpy.run_path(str(folder/"stage.py"))["observe"](src)
    with (src/"lines/hyphen.rs").open("a") as f: f.write("\n"+(folder/"numbers.rs").read_text())
    log=run("cargo","test","--locked","--offline","--release","-p","exact-text","--lib",
            "selection_numbers","--","--nocapture",cwd=root,env=dict(os.environ,TE_COUNT=str(count),**flags_for(True)))
    result=int(re.search(r"TE_NUMBERS (\d+)",log)[1])
    assert result==count
    return dict(cases=result,seed="be74678a9152536f")
if __name__=="__main__": print(check(int(sys.argv[1])))
