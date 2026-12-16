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
import re
actions=(here.parents[1]/"actions.lsrk").read_text()
constants=re.findall(r"const CS_SU_(MARK|LIMIT|AMBIGUOUS): [^=]+=b?([^\n]+)",actions)
assert len(constants)==3
(src/"inline/constants.rs").write_text("".join("pub const "+k+":"+("usize" if k=="LIMIT" else "&str")+"="+v+";\n" for k,v in constants))
# Mutation of the single dispatch boundary, confined to the scratch bridge.
bridge=src/"su_codec.rs"
code=bridge.read_text()
at=code.index("{",code.index("pub fn invoke("))+1
bridge.write_text(code[:at]+"""
        if std::env::var("SU_SKIP").ok().and_then(|s|s.parse::<u32>().ok())==Some(self.p[5]){
            let mut d=self.clone();
            d.p[16]=self.p[6];
            d.p[17]=0;
            d.p[21]=0;
            d.p[22]=d.list(vec![]);
            d.p[23]=d.p[22];
            if matches!(self.p[5],5|8){d.p[16]=d.p[22];}
            return d;
        }
""" +code[at:])
