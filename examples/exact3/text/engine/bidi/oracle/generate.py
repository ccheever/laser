"""Use untouched reference modules only in a second comparison build."""
import os, shutil, re
from pathlib import Path
from integrate import flags_for
from run import run, scratch

def check():
    work=scratch/"comparison"
    if work.exists(): shutil.rmtree(work)
    shutil.copytree(scratch/"integrated",work)
    dest=work/"text/engine/src"
    src=scratch/"stock/text/engine/src"
    (dest/"reference").mkdir()
    shutil.copyfile(src/"bidi.rs",dest/"reference/mod.rs")
    shutil.copyfile(src/"bidi/sequence.rs",dest/"reference/sequence.rs")
    shutil.copyfile(src/"linebreak/css.rs",dest/"linebreak/reference.rs")
    with (dest/"linebreak.rs").open("a") as f: f.write("\n#[cfg(test)] pub(crate) mod reference;\n")
    with (dest/"lib.rs").open("a") as f: f.write("\n#[cfg(test)] mod reference;\n#[cfg(test)] mod generated;\n")
    shutil.copyfile(Path(__file__).with_name("generated.rs"),dest/"generated.rs")
    env=dict(os.environ,**flags_for(True))
    output=run("cargo","test","--locked","--offline","--release","-p","exact-text","--lib","generated::te_",
               "--","--nocapture",cwd=work,env=env)
    n,=re.findall(r"TE_GENERATED (\d+)",output)
    assert int(n)>=1_000_000
    print("Generated per entry",n,flush=True)
    return int(n)

if __name__=="__main__": check()
