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
(src/"routes.rs").write_text("")
path=Path(__file__).parent
driver=(path/"decl_k.rs").read_text()+(path/"component.rs").read_text()
k=Path('joined.lsrk').read_text()
ids=set(re.findall(r'b"([a-z0-9-]+)\|',k))
driver+="\nfn static_id(id:&str)->&'static str{match id{\n"+''.join(f'"{id}"=>"{id}",\n' for id in sorted(ids))+'_=>panic!("unknown id {id}"),}}\n'
(parser/"decl_k.rs").write_text(driver)
with (src/"parser.rs").open("a") as f:f.write("\nmod decl_k;\n")
for file in ["component","params","source_decl","decls","properties","sequence","tool"]:
    (parser/(file+".rs")).write_text("")
p=parser/"collections.rs"
s=p.read_text()
p.write_text("use super::*;\n"+s[s.index("pub(super) const ORDER_DIRECTIONS"):s.index("impl Parser")]+s[s.index("#[cfg(test)]"):])
if os.environ.get("CS_DECL_TRACE"):
    d=parser/"decl_k.rs"
    s=d.read_text().replace("d.publish(p);","record(&d,op,&replies,&dst,r.status,r.value);\n            d.publish(p);")
    d.write_text(s+"\n"+(path/"record.rs").read_text())
