from pathlib import Path
from geo import wrap
BASE=Path(__file__).resolve().parent
def trace(src):
    p=src/"layout.rs"
    body=wrap(p.read_text(),"finish_fragment",0,"let d=self.finish_input(ctx,parent);","""
let FrameStep::Finish(FrameAnswer::Layout(id))=&answer else{unreachable!()};
let q=ctx.arena.with(*id,|f|{
    let mut q=[0;29];
    let rect=|r:LayoutRect|[r.x.raw() as u32,r.y.raw() as u32,r.width.raw() as u32,r.height.raw() as u32];
    let sides=|s:LayoutSides|[s.top,s.right,s.bottom,s.left].map(|x|x.raw() as u32);
    q[0]=f.size.width.raw() as u32;q[1]=f.size.height.raw() as u32;
    q[2..6].copy_from_slice(&rect(f.overflow));
    if let Some(ref s)=f.scroll{q[6]=1;q[7..11].copy_from_slice(&rect(s.port));q[11..15].copy_from_slice(&rect(s.overflow));}
    q[15]=f.proof as u32;
    q[16..20].copy_from_slice(&sides(f.padding));
    q[20..24].copy_from_slice(&sides(f.border));
    let b=f.baselines;
    q[24..].copy_from_slice(&[raw(b.first),raw(b.last),bits([b.first.is_some(),b.last.is_some()]),f.children.len() as u32,f.out_of_flow.len() as u32]);
    q
});
if !cfg!(target_arch="wasm32"){
    let mut row=vec![23,d.len() as u64,29];
    row.extend(d.iter().chain(&q).map(|&x|x as u64));
    crate::trace::save(&row);
}
""")
    p.write_text(body+"\n"+(BASE/"adapter/finish_wire.rs").read_text())

def adapt(src,replace):
    p=src/"layout.rs"
    body=replace(p.read_text(),"finish_fragment","""
let mut q=[0;29];
flex_k::fx_layout_finish(&self.finish_input(ctx,parent),&mut q).unwrap();
let oof=self.extras.as_mut().map_or_else(Vec::new,|e|core::mem::take(&mut e.oof));
debug_assert_eq!(self.placed.len(),q[27] as usize);
debug_assert_eq!(oof.len(),q[28] as usize);
let id=ctx.arena.insert(Fragment{
 node:ctx.node,key:ctx.key.unwrap(),
 size:LayoutSize{width:u(q[0]),height:u(q[1])},
 overflow:read_rect(&q[2..]),
 scroll:(q[6]!=0).then(||Box::new(ScrollGeometry{port:read_rect(&q[7..]),overflow:read_rect(&q[11..])})),
 proof:read_proof(q[15]),padding:read_sides(&q[16..]),border:read_sides(&q[20..]),
 baselines:Baselines{first:(q[26]&1!=0).then_some(u(q[24])),last:(q[26]&2!=0).then_some(u(q[25]))},
 children:core::mem::take(&mut self.placed),out_of_flow:oof.into(),provisional:ctx.provisional,..Default::default()
});
FrameStep::Finish(FrameAnswer::Layout(id))
""")
    p.write_text(body+"\n"+(BASE/"adapter/finish_wire.rs").read_text()+"\n"+(BASE/"adapter/finish_adapter.rs").read_text())
