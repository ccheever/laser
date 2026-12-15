import shutil
import sys
from workspace import HERE,OUT,FLEX,mirror,suite
from geo import wrap,project
sys.path.append(str(HERE/"measure/oracle"))
import measure
BASE=HERE/"layout/oracle"
def resume(src):
    path=src/"resume.rs"
    body=path.read_text()
    for op,name,args in [(0,"column","column_request(c,s)"),(1,"item","item_request(s,parent)"),(2,"contained","overflow_request(f,s,x,c)")]:
        body=wrap(body,name,0,"",f"let mut r=[0;16];r[0]=answer as u32;save_resume({op},&{args},r);")
    body=body.replace("let list = ctx.children;","before=Some(start_request(&ctx,&c));let list = ctx.children;")
    body=wrap(body,"new",0,"let mut before=None;","""
if let Some(input)=before{
    let mut r=[0;16];
    if let Some(s)=&answer{r[0]=1;r[1..8].copy_from_slice(&s.words());}
    save_resume(3,&input,r);
}""")
    body=body.replace("solve.push_back(key, self.end.saturating_sub(i));","""solve.push_back({r[11]=key.index;r[12]=key.generation;key},{let hint=self.end.saturating_sub(i);r[10]=hint as u32;hint});""")
    body=wrap(body,"check",1,"""
let (before,_)=check_request(ctx,c,&self.words(),self.first+self.rows.len());
let mut r=[0;16];""","""
r[0]=status(answer);
r[1..8].copy_from_slice(&self.words());
if answer==Some(false){
    if let Some(p)=self.rows.last().unwrap(){r[8]=1;r[9]=p.offset.x.raw() as u32;}else{r[8]=2;}
}
save_resume(4,&before,r);""")
    body=body.replace("let kept = if i >= self.end {","let kept = if i >= self.end {source=1;").replace("= self.rows[i - self.first] {","= self.rows[i - self.first] {source=2;").replace("let p = *solved.get","source=3;let p = *solved.get")
    body=wrap(body,"place",1,"""
let (before,_)=place_request(ctx,c,&self.words(),&self.list,&self.rows,solved);
let mut source=0;""","""
let mut r=[0;16];r[0]=status(answer);r[1..8].copy_from_slice(&self.words());
if answer==Some(false){
    let p=self.list.get(self.next-1).unwrap();
    r[8]=source;r[9]=p.offset.x.raw() as u32;r[10]=p.offset.y.raw() as u32;r[11]=(self.list.len()!=before[8] as usize) as u32;
}
save_resume(5,&before,r);""")
    body=wrap(body,"finish",1,"let before=finish_request(ctx,c,&self.list);","""
let mut r=[0;16];
if let Some((_,h,b))=&answer{
    r[0]=1;r[1]=h.raw() as u32;r[2]=raw(b.first);r[3]=raw(b.last);r[4]=bits([b.first.is_some(),b.last.is_some()]);
}
save_resume(6,&before,r);""")
    path.write_text(body+"\n"+(BASE/"adapter/resume_wire.rs").read_text()+"\n"+(BASE/"resume_observe.rs").read_text())

def observe():
    work=mirror("geolayoutref")
    project(work)
    src=work/"layout/flex/src"
    measure.item.project_geometry(src)
    resume(src)
    with (src/"item.rs").open("a") as f:
        t=(measure.item.BASE/"adapter/tree.rs").read_text()
        f.write("\n"+t[t.index("fn keyword_bits"):t.index("fn tree_words")])
    import start
    start.trace(src)
    import lines
    lines.trace(src,measure.item)
    import placement
    placement.trace(src)
    import finish
    finish.trace(src)
    import choice
    choice.trace(src)
    import advance
    advance.trace(src)
    import dispatch
    dispatch.trace(src)
    import inline
    inline.trace(src)
    with (src/"layout.rs").open("a") as f: f.write("\n"+(BASE/"inline_observe.rs").read_text())
    import cold
    cold.trace(src)
    with (src/"layout.rs").open("a") as f: f.write("\n"+(BASE/"position_observe.rs").read_text())
    with (src/"layout.rs").open("a") as f: f.write("\n"+(BASE/"cold_observe.rs").read_text())
    import position
    position.trace(src)
    import positioned
    positioned.trace(src)
    import order
    order.trace(src)
    import route
    route.trace(src)
    with (work/"layout/api/src/incremental/children.rs").open("a") as f:
        f.write("\n"+(BASE/"prior.rs").read_text())
    with (work/"layout/api/src/incremental.rs").open("a") as f:
        f.write("\npub use children::fx_with_prior;\n")
    shutil.copyfile(BASE/"trace.rs",src/"trace.rs")
    with (src/"lib.rs").open("a") as f:f.write("\nmod trace;\n")
    raw=OUT/"layout.tsv"
    raw.write_text("")
    return suite(work,env={"FX_TRACE":str(raw)})
if __name__=="__main__":observe()
