from pathlib import Path
from geo import wrap
BASE=Path(__file__).resolve().parent

def trace(src,item):
    with (src/"item.rs").open("a") as f:
        t=(item.BASE/"adapter/wire.rs").read_text()
        f.write("\npub(crate) "+t[t.index("fn item_words"):t.index("fn request(")])
    p=src/"layout.rs"
    body=p.read_text()
    body=body.replace("item.baseline = item.cross_baseline","aligned=true;item.baseline = item.cross_baseline")
    body=body.replace("self.hold_final(ctx.arena, self.i, id);","kept=true;self.hold_final(ctx.arena, self.i, id);",1)
    for op,name,req,init,out in [
        (19,"add_to_line","add_input(parent,s)","","""
self.lines.last().unwrap().project_line(&mut q);
q[23]=self.natural_main.raw() as u32;
q[24]=self.lines.len() as u32;
let t=self.targets.last().unwrap();
q[25..30].copy_from_slice(&[t.css.base.raw() as u32,t.css.min.raw() as u32,t.css.max.raw() as u32,t.css.grow.to_bits(),t.css.shrink.to_bits()]);
write_long(&mut q,30,t.through.to_bits() as i64);
q[32]=self.targets.len() as u32;
"""),
        (20,"collect_cross","cross_input(ctx,id,keep_new)","let (mut aligned,mut kept)=(false,false);","""
self.lines[self.line].project_line(&mut q);
let item=&self.items[d[48] as usize];
q[23..30].copy_from_slice(&[self.proved as u32,item.natural.raw() as u32,item.baseline.raw() as u32,self.i as u32,match self.phase{Phase::Cross=>13,_=>panic!()},kept as u32,aligned as u32]);
"""),
        (21,"pack","pack_input(s)","","""
self.lines[self.line].project_line(&mut q);
write_long(&mut q,23,self.line_offset);
write_long(&mut q,25,self.cross_cursor);
write_long(&mut q,27,self.main_cursor);
q[29]=self.auto_index as u32;q[30]=self.i as u32;q[31]=match self.phase{Phase::Place=>17,_=>panic!()};
""")
    ]:
        body=wrap(body,name,0,init+"let d=self."+req+";","let mut q=[0;33];"+out+f"""
let mut row=vec![{op},156,33];row.extend(d.iter().chain(&q).map(|&x|x as u64));if !cfg!(target_arch="wasm32"){{crate::trace::save(&row);}}""")
    p.write_text(body+"\n"+(BASE/"adapter/line_wire.rs").read_text()+"\n"+(BASE/"line_observe.rs").read_text())

def adapt(src,replace):
    p=src/"layout.rs"
    body=p.read_text()
    for name,code in {
        "add_to_line":"""
let q=call_line(19,&self.add_input(parent,s));
self.natural_main=u(q[23]);
let line=decode_line(&q);
if q[24] as usize!=self.lines.len(){self.lines.push(line)}else{*self.lines.last_mut().unwrap()=line}
let mut t=Target::new(exact_layout_unit::FlexItem{base:u(q[25]),min:u(q[26]),max:u(q[27]),grow:f32::from_bits(q[28]),shrink:f32::from_bits(q[29])});
t.through=f64::from_bits(read_long(&q,30) as u64);
self.targets.push(t);
debug_assert_eq!(self.targets.len(),q[32] as usize);
""",
        "collect_cross":"""
let q=call_line(20,&self.cross_input(ctx,id,keep_new));
self.lines[self.line]=decode_line(&q);
self.proved=q[23]!=0;
self.items[self.i].natural=u(q[24]);
self.items[self.i].baseline=u(q[25]);
if q[28]!=0{self.hold_final(ctx.arena,self.i,id);}
#[cfg(debug_assertions)]
if q[29]!=0 {budget.layout_work.flex_baseline_items+=1;}
self.i=q[26] as usize;
self.phase=line_phase(q[27]);
""",
        "pack":"""
let q=call_line(21,&self.pack_input(s));
self.lines[self.line]=decode_line(&q);
self.line_offset=read_long(&q,23);
self.cross_cursor=read_long(&q,25);
self.main_cursor=read_long(&q,27);
self.auto_index=q[29] as usize;
self.i=q[30] as usize;
self.phase=line_phase(q[31]);
""",
    }.items():body=replace(body,name,code)
    p.write_text(body+"\n"+(BASE/"adapter/line_wire.rs").read_text()+"\n"+(BASE/"adapter/line_adapter.rs").read_text())
