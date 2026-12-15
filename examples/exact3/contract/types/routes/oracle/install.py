"""Replace the listed sibling modules only in a disposable types checkout."""
from pathlib import Path
import shutil

def install(src,group,original_src):
    for p in (group/"oracle/adapter").glob("*.rs"):
        shutil.copy(p,src/p.name)
    for p in (group/"oracle").glob("*_input.rs"):
        shutil.copy(p,src/p.name)
    with (src/"lib.rs").open("a") as f:f.write("\nmod rt;\n")
    # Preserve the original corpus test verbatim.
    raw=(original_src/"routes.rs").read_text()
    with (src/"routes.rs").open("a") as f:f.write("\n"+raw[raw.index("#[cfg(test)]\nmod query_tests"):])
