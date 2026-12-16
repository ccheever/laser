from pathlib import Path as P
import os, shutil, runpy
here=P(__file__).resolve().parent
root=P(os.environ["RUST_TREE"])
if not P("work").exists():
    shutil.copytree(root,"work",symlinks=True,ignore=shutil.ignore_patterns(".git","target"))
src=P("work/contract/syntax/src")
orig=root/"contract/syntax/src"
runpy.run_path(str(here/"codec.py"))
header="#![allow(dead_code,unused_imports,missing_docs)]\n"
(src/"lib.rs").write_text((orig/"lib.rs").read_text()+"\nmod su_codec;\n")
(src/"su_codec.rs").write_text(header+P("su_codec.rs").read_text())
for name in ("subst","calls","derives","share"):
    if (here/(name+".rs")).exists():
        path=P("share.rs") if name=="share" else P("inline")/(name+".rs")
        extra=""
        if name=="share":
            text=(orig/path).read_text()
            extra=text[text.index("#[cfg(test)]"):]
        (src/path).write_text(header+(here/(name+".rs")).read_text()+"\n"+extra)
