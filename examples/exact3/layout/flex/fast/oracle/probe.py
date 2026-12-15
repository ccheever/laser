"""Stock-body taps and native integration of the admission group."""
from pathlib import Path
import shutil
import sys
from workspace import HERE,OUT,suite,mirror
from geo import wrap,project
sys.path.append(str(HERE/"item/oracle"))
import harness as item

BASE=HERE/"fast/oracle"
HOOKS=[
 ("in_flow",0,"","save(0,&[s.position as u32],&[answer as u32]);"),
 ("new",0,"","save(1,&parent_words(node,s,c,space,calc),&admission(&answer));"),
 ("item",0,"let mut input=admission(self); input.extend(child_words(node,parent,s,c,calc));",
  "let mut e=admission(self); e.push(diag(answer.as_ref().err()));save(2,&input,&e);"),
 ("finish",0,"let mut input=admission(&self); input.extend(words(&[key(node)]));","save(3,&input,&words(&property(answer)));"),
 ("add",0,"let mut input=bases(self); input.extend([node.index,node.generation,base.raw() as u32,s.flex_grow.to_bits(),s.flex_shrink.to_bits()]);","save(4,&input,&bases(self));"),
 ("exit",0,"let mut input=bases(self);input.extend(words(&[capacity as u64,hypothetical as u64]));","save(5,&input,&words(&property(answer)));"),
 ("new",1,"let mut input=words(&[capacity as u64,bases.growing_total as u64]);input.push(items.len() as u32);","save(6,&input,&stack(&answer));"),
 ("step",0,"let mut input=stack(self);let t=&items[self.index-1];input.extend([t.css.base.raw() as u32,t.css.grow.to_bits()]);input.extend(words(&[t.through.to_bits()]));",
  "let mut e=stack(self);e.extend([items[self.index].size.raw() as u32,answer as u32]);save(7,&input,&e);"),
 ("diagnose_fast_path_exit",0,"","diagnosis(tree,node,space,&answer);")
]

def common(src):
    p=src/"item.rs"
    p.write_text(p.read_text().replace("fn new_words(","pub(crate) fn new_words("))
    p=src/"geometry.rs"
    p.write_text(p.read_text().replace("fn container_words(","pub(crate) fn container_words("))

def wire():
    return "\n".join((BASE/f"adapter/{name}.rs").read_text() for name in ("names","wire"))

def observe():
    work=mirror("geofastref")
    project(work)
    src=work/"layout/flex/src"
    item.project_geometry(src)
    with (src/"item.rs").open("a") as f:
        f.write("\n"+(item.BASE/"adapter/wire.rs").read_text().split("fn item_words(")[0])
        text=(item.BASE/"adapter/tree.rs").read_text()
        f.write("\n"+text[text.index("fn keyword_bits"):text.index("fn tree_words")])
    common(src)
    # Successful inline transactions can bypass admission entirely.
    # Submit those actual trees and spaces to the stock diagnostic too.
    inline=src/"simple_inline.rs"
    inline.write_text(wrap(inline.read_text(),"try_answer_simple_flex",0,"","""
if answer.is_some() {
    if let QuestionKind::Layout(space)|QuestionKind::Measure(space)=kind{
        let _=crate::fast_path::diagnose_fast_path_exit(ctx.tree,ctx.node,space);
    }
}"""))
    with (src/"distribution.rs").open("a") as f:
        f.write("\nimpl PhaseShares{pub(crate) fn fx_remaining(&self)->i64{self.remaining}}\n")
    path=src/"fast_path.rs"
    body=path.read_text()
    for row in HOOKS: body=wrap(body,*row)
    path.write_text(body+"\n"+wire()+"\n"+(BASE/"observe.rs").read_text())
    shutil.copyfile(HERE/"oracle/trace.rs",src/"trace.rs")
    with (src/"lib.rs").open("a") as f: f.write("\nmod trace;\n")
    raw=OUT/"fast.tsv"
    raw.write_text("")
    return suite(work,env={"FX_TRACE":str(raw)})

if __name__=="__main__": observe()

def adapt(src):
    item.adapt(src)
    common(src)
    (src/"fast_path.rs").write_text((BASE/"adapter/fast.rs").read_text()+"\n"+wire())
