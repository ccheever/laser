"""Bypass selected bodies in an isolated copy. Never edit tests."""
from pathlib import Path
import ast,os,re,shutil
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
table=ast.literal_eval(re.search(r'CS_DECL_DIRECTIONS: Slice\[u8\]=(b".*?")',k)[1])
items=[('Some("'+word.decode()+'")' if word else "None",flag==b'\x01') for word,flag in re.findall(rb'([^\x00\x01]*)([\x00\x01])',table)]
decl="pub(super) const ORDER_DIRECTIONS:&[(Option<&str>,bool)]=&["+",".join(f"({w},{str(f).lower()})" for w,f in items)+"];"
p.write_text("#[cfg(test)] use super::*;\n"+decl+"\n"+s[s.index("#[cfg(test)]"):])
if os.environ.get("CS_DECL_TRACE"):
    d=parser/"decl_k.rs"
    s=d.read_text().replace("p.pos = d.base + d.a[1] as usize;", "record(&d,op,&replies,&dst,r.status,r.value);\n            p.pos = d.base + d.a[1] as usize;")
    s=s.replace("// RECORD_LOOKUP","record(self,op,replies,&dst,r.status,r.value);")
    d.write_text(s+"\n"+(path/"record.rs").read_text())
    # Only the differential copy has fault switches and private observers.
    with (src/"parser.rs").open("a") as out:
        out.write((path.parent/"probe.rs").read_text())
    with (src/"migrate.rs").open("a") as out:
        out.write((path.parent/"observe_edit.rs").read_text())
    def inject(match):
        name=match[1]
        answer={"at_write":"false", "clause_ahead":"false",
                "view_write_error":"error", "implicit_collection_key":"None"}.get(
                    name,'Err(SyntaxError{id:"skipped", message:String::new(), span:self.peek().span})')
        return match[0]+'\nif std::env::var("CS_DECL_SKIP").as_deref()==Ok("'+name+'"){return '+answer+';}'
    entries=r'pub\(super\) fn (\w+)\([^{}]*\) -> [^{]+\{'
    instrumented=re.sub(entries,inject,d.read_text())
    Path("entries").write_text("".join(name+"\n" for name in re.findall(entries,driver)))
    d.write_text(instrumented+"""
pub(super) fn verify_wire_lengths() {
    let span=Span::point(1,1);
    let max=u32::MAX as usize;
    assert_eq!(count(max,span).unwrap(),u32::MAX);
    assert_eq!(count(max+1,span).unwrap_err().id,"syntax-declaration-capacity");
}
""")
    with (src/"parser.rs").open("a") as out:
        out.write("\n/// Check the ABI length boundary without allocating a huge loan.\npub fn verify_wire_lengths(){decl_k::verify_wire_lengths()}\n")
