import re
import shutil
import sys
from workspace import HERE,OUT,FLEX,suite,mirror
from geo import project,wrap
sys.path.append(str(HERE/"fast/oracle"))
import probe as fast
item=fast.item
BASE=HERE/"measure/oracle"

def views(src):
    p=src/"item.rs"
    p.write_text(re.sub(r'(?m)^fn (item_words|new_words|with_tree|kind_words|unpack_question)\(',r'pub(crate) fn \1(',p.read_text()))

def observe():
    work=mirror("geomeasureref")
    project(work)
    src=work/"layout/flex/src"
    item.project_geometry(src)
    with (src/"item.rs").open("a") as f:
        for name in ("wire","space"): f.write("\n"+(item.BASE/f"adapter/{name}.rs").read_text())
        t=(item.BASE/"adapter/tree.rs").read_text()
        f.write("\n"+t[t.index("fn keyword_bits"):t.index("fn tree_words")])
    views(src)
    p=src/"intrinsic.rs"
    body=wrap(p.read_text(),"new",0,"let before=initial(ctx,&input);","""
match &answer{Ok(f)=>{let mut out=vec![0];out.extend(state(f));save(0,&before,&out);},
 Err(e)=>save(0,&before,&[diagnostic(e)])}""")
    body=body.replace("if let Some(key) = self.children.step(ctx.tree) {","""
let current=self.children.step(ctx.tree);
visit=matches!(current,Some(Some(_)));
before.extend(event(ctx,&self.c,current,None,self.measuring_columns));
if let Some(key)=current {""")
    body=wrap(body,"step",0,"""
let mut before=state(self);let mut visit=false;
if let Some(i)=self.pending.as_ref(){before.extend(event(ctx,&self.c,None,Some(i.node),false));}
""","save(1,&before,&outcome(&answer,self,visit));")
    p.write_text(body+"\n"+(BASE/"adapter/wire.rs").read_text()+"\n"+(BASE/"observe.rs").read_text())
    shutil.copyfile(HERE/"oracle/trace.rs",src/"trace.rs")
    p=src/"lib.rs"
    body=p.read_text().replace("let mut limit = 64u32;","""if matches!(self.state, State::Initial(..)) {
            intrinsic::extra(ctx,IntrinsicInput{writing:ctx.tree.style(ctx.node).writing,..Default::default()});
        }
        let mut limit = 64u32;""")
    p.write_text(body+"\nmod trace;\n")
    p=src/"simple_inline.rs"
    p.write_text(wrap(p.read_text(),"try_answer_simple_flex",0,"","""
if answer.is_some(){crate::intrinsic::extra(ctx,IntrinsicInput{writing:ctx.tree.style(ctx.node).writing,..Default::default()});}
"""))
    raw=OUT/"measure.tsv"
    raw.write_text("")
    env={"FX_TRACE":str(raw)}
    release=suite(work,env=env)
    release["debug"]=suite(work,release=False,env=env)
    assert release["debug"]["passed"]==70 and release["debug"]["ignored"]==0
    tests=(FLEX/"tests/support/questions.rs").read_text()
    names=set(re.findall(r"#\[test\]\s*(?:#\[.*?\]\s*)*fn (\w+)",tests))
    with raw.open() as f: threads={line.partition("\t")[0].split("::")[-1] for line in f}
    assert len(names)==15 and names<=threads,names-threads
    return release

if __name__=="__main__":observe()


def adapt(src):
    fast.adapt(src)
    geo=src/"geometry.rs"
    geo.write_text(geo.read_text().replace("    fn read(m: &MetricWords, writing:", "    pub(crate) fn read(m: &MetricWords, writing:"))
    views(src)
    (src/"intrinsic.rs").write_text("\n".join((BASE/f"adapter/{name}.rs").read_text() for name in ("intrinsic","wire")))
