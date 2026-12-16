"""Exercise the real consumer graph in an isolated checkout."""
import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
from pathlib import Path

root=Path.cwd()
work=Path(os.environ["work"]).resolve()
rust=Path(os.environ["RUST_TREE"]).resolve()
tracing=sys.argv[1:]==["bridge"]
tree=work/("bridge" if tracing else "adapter")
crate=Path("engine/core-layout")
src=tree/crate/"src"
adapter=root/"oracle/adapter"
if not tree.exists():
    shutil.copytree(rust,tree,symlinks=True,ignore=shutil.ignore_patterns(".git","target"))
digest=hashlib.sha256((work/"cl.lsrk").read_bytes()).hexdigest()
def source(name):
    return (rust/crate/"src"/name).read_text()

def save(name,s):
    path=src/name
    if path.read_text()!=s:
        path.write_text(s)

def substitute(text,start,end,body):
    i=text.index(start)
    j=text.index(end,i+len(start))
    return text[:i]+body+"\n"+text[j:]

from adapter.driver import install
install(source, save, substitute, digest)
t=source("templates.rs")
tracks=(adapter/"tracks.rs").read_text()
tracks=substitute(tracks,"pub fn k_tracks(","fn decode_tracks(","")
t=substitute(t,"fn breadth(","impl super::CoreLayoutDriver",tracks.replace("pub fn ","fn "))
save("templates.rs",t.split("impl super::CoreLayoutDriver")[0]+(adapter/"columns.rs").read_text())
t=source("table.rs")
t=substitute(t,"        Some(match kind {","\n    }\n}", """
        match cl_abi::cl_table_part(kind as u32).unwrap() {
            0 => None,
            1 => Some(Self::Table),
            2 => Some(Self::Caption),
            3 => Some(Self::Group),
            4 => Some(Self::Row),
            5 => Some(Self::Cell),
            _ => unreachable!(),
        }""")
t=substitute(t,"    fn table_context(", "    fn table_of(", (adapter/"context.rs").read_text())
t=substitute(t,"            // Active downward-growing","        }\n        let parts = out.iter()", (adapter/"group.rs").read_text())
t=substitute(t,"        for &c in children.iter().filter(|&&c| of(c, Part::Caption))", "let mut input = vec![rows.len() as u32];", (adapter/"section.rs").read_text())
t=substitute(t,"fn place(area","fn anonymous_style(",(adapter/"place.rs").read_text())
save("table.rs",t)
save("terminal.rs",substitute(source("terminal.rs"),"const COL_PX","pub(crate) struct TerminalLayoutDriver",(adapter/"terminal.rs").read_text()))
save("modal.rs",substitute(source("modal.rs"),"fn box_interior(","/// A solver's refusal",(adapter/"interior.rs").read_text()+(adapter/"scroll.rs").read_text()))
from adapter.inline import install as install_inline
install_inline(source,save,substitute,adapter)
leaf=substitute(source("leaf.rs"),"    pub(crate) fn is_measured_leaf","    pub(crate) fn make_leaf","""
    pub(crate) fn is_measured_leaf(kind: LayoutKind) -> bool {
        cl_abi::cl_measured(kind as u32).unwrap()
    }
""")
leaf = leaf.replace("mod reservation;", "pub(crate) mod reservation;")
leaf = leaf.replace("self.reservations.get(&id).cloned()", "self.reservations.get(&id)")
save("leaf.rs",substitute(leaf,"    fn natural_block_is_final","    fn measure(","""
    fn natural_block_is_final(&self) -> bool {
        cl_abi::cl_natural_final(self.kind as u32,self.measurer.borrow().uses_custom_measurer()).unwrap()
    }
"""))
from adapter.sizes import install as install_sizes
install_sizes(src,save,substitute,adapter)
save("math.rs",substitute(source("math.rs"),"pub fn eval_font_ops(","impl MathTable", (adapter/"font.rs").read_text().replace("pub fn","fn")+"\n"+(adapter/"eval.rs").read_text()))
text=substitute(source("text_edit.rs"),"struct TextCopy {","impl TextEdit {",(adapter/"text.rs").read_text())
text=text.replace("use alloc::collections::BTreeMap;","").replace("use exact_core::layout_seam::Collapsed;","")
text=text.replace("if value.is_empty() {","if !cl_abi::cl_text_work(0,value.len() as u64,0,true,false).unwrap() {")
text=substitute(text,"    async fn summarize(","    /// The hostless grid", "")
text=substitute(text,"        let data = self.0.as_ref().filter", "        // d distinct", """
        if !cl_abi::cl_text_work(1,0,self.0.as_ref().map_or(0,|d| d.lengths.len().try_into().unwrap()),
            self.0.is_some(), source.uses_default_grid()).unwrap() {return None;}
        let data=self.0.as_ref().unwrap();
""")
text=substitute(text,"impl TextEdit {","#[cfg(test)]",(adapter/"poll.rs").read_text())
save("text_edit.rs",text)
for name in ["engine/core-layout","engine/core-plan","engine/core-http","engine/core-cost"]:
    for path in (rust/name/"tests").rglob("*"):
        if path.is_file():
            assert (tree/path.relative_to(rust)).read_bytes()==path.read_bytes()
(work/"linked").mkdir(exist_ok=True)
shutil.copyfile(work/"abi/libcl_abi.rlib",work/"linked/libcl_abi.rlib")
if not tracing:
    # Path copies can have the same Cargo workspace identity. Never load
    # the instrumented reference, even when its mtime is newer than stock.
    os.environ["CARGO_TARGET_DIR"]=str(work/"package-target")
    (work/"stock.json").unlink(missing_ok=True)
    subprocess.run([sys.executable,"oracle/stock.py"],check=True)
os.environ["RUSTC_WORKSPACE_WRAPPER"]=str(adapter/"rustc")
if tracing:
    from bridge import probe
    probe(root,work,tree,crate,source,adapter)
    sys.exit()
results={}
cmd=["cargo","rustc","--offline","--locked","-p","exact-core-layout","--lib","--","--cfg","exact_select_control"]
with (work/"select-feature.log").open("w") as log:
    feature=subprocess.run(cmd,cwd=tree,stdout=log,stderr=subprocess.STDOUT)
results["select_build"]=dict(command=" ".join(cmd),exit=feature.returncode)
from stock import packages
results.update(packages(tree,work))
(work/"integration.json").write_text(json.dumps(dict(digest=digest,results=results),indent=2))
sys.exit(int(any(v["exit"] for v in results.values())))
