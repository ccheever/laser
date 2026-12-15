"""Install only the finished modules in a disposable copy."""
import shutil

def install(src,group,original_src):
    for p in (group/"oracle/adapter").glob("*.rs"):
        shutil.copy(p,src/p.name)
    with (src/"lib.rs").open("a") as f:f.write("\nmod ev;\n")
