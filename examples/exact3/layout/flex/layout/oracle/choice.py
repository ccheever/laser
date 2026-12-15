from geo import wrap
from pathlib import Path
BASE=Path(__file__).resolve().parent

def trace(src):
    p=src/"layout.rs"
    body=p.read_text().replace("let q = if natural_row {","record[1]=if natural_row{3}else if natural_col{2}else{1};let q = if natural_row {")
    for i,key in [(167,"width"),(168,"height")]:
        for name in ("item","it"):
            needle=f"natural_{key}_item(ctx.tree, ctx.arena, {name}.node, style)"
            body=body.replace(needle,f"{{let b={needle};request[{i}]=b as u32;b}}")
    start=body.index("&& !ctx\n                    .tree\n                    .leaf_source(item.node)")
    end=body.index("&& {let b=natural_width_item",start)
    body=body[:start]+"&& !{let b=ctx.tree.leaf_source(item.node).flatten().is_some_and(|s|!s.natural_block_is_final());request[166]=b as u32;b} "+body[end:]
    body=wrap(body,"measure_base",0,"let mut request=self.choice_input(ctx,parent,self.items.last().unwrap(),style,fitted_inline.is_some(),ZERO);let mut record=[0;7];","""
record[0]=match self.phase{Phase::Base=>5,Phase::BaseAnswer(n)=>{assert_eq!(n,record[1]>1);7},_=>panic!()};save_choice(24,&request,&record);""")
    body=body.replace("self.phase = Phase::CrossAnswer(measure);","""self.phase = Phase::CrossAnswer(measure);
let q=record_stretch(15,measure,item.natural_cross,stretch,item.uses_ratio_content_floor(style)&&!style.leaf_sizing.is_replaced());save_choice(25,&request,&q);""")
    body=wrap(body,"ask_cross",0,"let it=&self.items[self.i];let mut request=self.choice_input(ctx,parent,it,ctx.tree.style(it.node),false,ZERO);","")
    body+="""
fn save_choice(op:u64,d:&[u32],q:&[u32]){
 if !cfg!(target_arch="wasm32"){
 let mut row=vec![op,d.len() as u64,q.len() as u64];
 row.extend(d.iter().chain(q).map(|&x|x as u64));
 crate::trace::save(&row);
 }
}
fn record_stretch(tag:u32,measure:bool,natural:bool,stretch:Option<(U,bool)>,floor:bool)->[u32;7]{
 [tag,measure as u32,natural as u32,stretch.is_some() as u32,raw(stretch.map(|v|v.0)),stretch.is_some_and(|v|v.1) as u32,floor as u32]
}
"""
    p.write_text(body+"\n"+(BASE/"adapter/choice_wire.rs").read_text()+"\n"+(BASE/"choice_observe.rs").read_text())
    p=src/"layout/cold.rs"
    body=p.read_text().replace("self.phase = Phase::PlaceAnswer;","""self.phase = Phase::PlaceAnswer;
let d=self.choice_input(ctx,parent,item,style,false,line_cross);
save_choice(26,&d,&record_stretch(18,false,false,stretch,ratio_content_floor));""",1)
    p.write_text(body)

def adapt(src,replace):
    p=src/"layout.rs"
    body=p.read_text()
    body=replace(body,"measure_base","""
let item=self.items.last().unwrap();
let r=choose(24,ctx,item,style,self.choice_input(ctx,parent,item,style,fitted_inline.is_some(),ZERO));
self.phase=match r[0]{5=>Phase::Base,7=>Phase::BaseAnswer(r[1]>1),_=>unreachable!()};
match r[1]{
 0=>{self.add_to_line(parent,style);None},
 1=>Some(item.content_question(style,&self.c,ctx,self.space.env,fitted_inline)),
 2=>{
   let mut q=item.content_question(style,&self.c,ctx,self.space.env,fitted_inline);
   let QuestionKind::Measure(mut space)=q.kind else{unreachable!()};
   space.ignore_own_size[1]=false;
   q.kind=QuestionKind::Layout(space);
   Some(q)
 },
 3=>Some(Question{solver:solver(style),node:item.node,kind:QuestionKind::Layout(item.base_space(style,&self.c,self.space.env))}),
 _=>unreachable!()
}""")
    body=replace(body,"ask_cross","""
let it=&self.items[self.i];
let style=ctx.tree.style(it.node);
let r=choose(25,ctx,it,style,self.choice_input(ctx,parent,it,style,false,ZERO));
let item=&mut self.items[self.i];
item.natural_cross=r[2]!=0;
self.phase=match r[0]{15=>Phase::CrossAnswer(r[1]!=0),_=>unreachable!()};
let mut question=item.layout_question(style,&self.c,self.space.env,self.targets[self.i].size,read_stretch(&r),r[1]!=0,r[6]!=0);
if let Some(offer)=item.wrapped_cross_fit(style,&self.c,ctx.tree,&self.space,&mut question.kind){
    self.phase=Phase::CrossFitAnswer(offer);
}
FrameStep::Ask(question)""")
    p.write_text(body+"\n"+(BASE/"adapter/choice_wire.rs").read_text()+"""
fn choose(op:u32,ctx:&StepContext<'_>,it:&Item,s:&BoxStyle,mut d:Vec<u32>)->[u32;7]{
 let mut r=[0;7];
 loop{
 flex_k::fx_layout_choice(op,&d,&mut r).unwrap();
 match r[0]{
 100=>d[166]=ctx.tree.leaf_source(it.node).flatten().is_some_and(|x|!x.natural_block_is_final()) as u32,
 101=>d[167]=natural_width_item(ctx.tree,ctx.arena,it.node,s) as u32,
 102=>d[168]=natural_height_item(ctx.tree,ctx.arena,it.node,s) as u32,
 _=>return r,
 }
 }
}
fn read_stretch(r:&[u32])->Option<(U,bool)>{(r[3]!=0).then_some((u(r[4]),r[5]!=0))}
""")
    p=src/"layout/cold.rs"
    p.write_text(replace(p.read_text().replace("pub(super) fn ask_place","pub(crate) fn ask_place"),"ask_place","""
let it=&self.items[self.i];
let style=ctx.tree.style(it.node);
let r=choose(26,ctx,it,style,self.choice_input(ctx,parent,it,style,false,line_cross));
self.phase=match r[0]{18=>Phase::PlaceAnswer,_=>unreachable!()};
FrameStep::Ask(it.layout_question(style,&self.c,self.space.env,self.targets[self.i].size,read_stretch(&r),r[1]!=0,r[6]!=0))
""").replace("pub(crate) fn ask_place","pub(super) fn ask_place"))
