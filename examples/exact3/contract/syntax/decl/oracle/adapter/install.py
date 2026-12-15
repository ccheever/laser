"""Bypass selected bodies in an isolated copy. Never edit tests."""
from pathlib import Path
import os,re,shutil
root=Path(os.environ["RUST_TREE"])
work=Path.cwd()/"work"
assert work.resolve().is_relative_to(Path(os.environ["CARGO_TARGET_DIR"]).resolve())
if not work.exists():
    shutil.copytree(root,work,symlinks=True,ignore=shutil.ignore_patterns(".git","target"))
src=work/"contract/syntax/src"
shutil.copytree(root/"contract/syntax/src",src,dirs_exist_ok=True)
parser=src/"parser"
path=Path(__file__).parent
driver=(path/"decl_k.rs").read_text()
k=Path('joined.lsrk').read_text()
ids=set(re.findall(r'b"([a-z0-9-]+)\|',k))
driver+="\nfn static_id(id:&str)->&'static str{match id{\n"+''.join(f'"{id}"=>"{id}",\n' for id in sorted(ids))+'_=>panic!("unknown id {id}"),}}\n'
(parser/"decl_k.rs").write_text(driver)
with (src/"parser.rs").open("a") as f:f.write("\nmod decl_k;\n")
for file in ["params","source_decl"]:
    (parser/(file+".rs")).write_text("")
p=parser/"decls.rs"
code=p.read_text()
p.write_text("use super::*;\nimpl Parser<'_>{\n"+code[code.index("    pub(super) fn resource"):code.index("    pub(super) fn clause_ahead")]+code[code.index("    pub(super) fn task"):code.index("    /// A written type.")]+"}\n")
