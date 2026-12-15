from pathlib import Path
from geo import wrap
BASE=Path(__file__).resolve().parent

def project(src):
    with (src.parents[1]/"api/src/scroll.rs").open("a") as f:
        f.write("\n"+(BASE/"adapter/scroll_view.rs").read_text())
    with (src/"layout.rs").open("a") as f:
        f.write("\n"+(BASE/"adapter/place_wire.rs").read_text())

def trace(src):
    project(src)
    p=src/"layout.rs"
    body=p.read_text()
    i=body.index("    fn place(")
    j=body.index("    fn border_size",i)
    place=body[i:j].replace("ctx.arena.release(id);","q[4]=1;ctx.arena.release(id);")
    place=place.replace("self.placed.push_retained(","q[5]=2;self.placed.push_retained(").replace("self.placed.push(","q[5]=1;self.placed.push(")
    place=place.replace("self.include_scrolling_bounds(","q[26]=2;self.include_scrolling_bounds(").replace("self.bounds.include(f_overflow,","q[26]=1;self.bounds.include(f_overflow,")
    body=body[:i]+place+body[j:]
    body=wrap(body,"place",0,"let d=self.place_input(ctx,parent,id,owned);let mut q=[0;27];","""
write_long(&mut q,0,self.main_cursor);
q[2]=self.auto_index as u32;
match &answer {
    Err(e)=>q[3]=match e{UnitDiagnostic::NanInput=>1,UnitDiagnostic::Saturated=>2,UnitDiagnostic::NeedsIntrinsicSize=>7,_=>panic!()},
    Ok(())=>{
        let offset=self.placed.get(self.placed.len()-1).unwrap().offset;
        let b=self.baselines;
        q[6..18].copy_from_slice(&[offset.x.raw() as u32,offset.y.raw() as u32,self.independent as u32,raw(b.first),raw(b.last),bits([b.first.is_some(),b.last.is_some()]),self.first_aligned as u32,self.last_aligned as u32,self.proved as u32,self.i as u32,self.descendants as u32,match self.phase{Phase::Place=>17,Phase::Descendants=>19,_=>panic!()}]);
        for (j,value) in self.bounds.fx_bounds().into_iter().enumerate(){write_long(&mut q,18+j*2,value);}
    }
}
if !cfg!(target_arch="wasm32"){
    let mut row=vec![22,d.len() as u64,27];
    row.extend(d.iter().chain(&q).map(|&x|x as u64));
    crate::trace::save(&row);
}
""")
    p.write_text(body)

def adapt(src,replace):
    project(src)
    p=src/"layout.rs"
    body=p.read_text()
    i=body.index("    #[cold]\n    #[inline(never)]\n    fn include_scrolling_bounds(")
    j=body.index("    #[inline(never)]\n    fn place(",i)
    body=body[:i]+body[j:]
    body=replace(body,"place","""
let mut q=[0;27];
flex_k::fx_layout_place(&self.place_input(ctx,parent,id,owned),&mut q).unwrap();
self.main_cursor=read_long(&q,0);
self.auto_index=q[2] as usize;
if q[4]!=0{ctx.arena.release(id);}
check(q[3])?;
let placed=PlacedChild{offset:LayoutPoint{x:u(q[6]),y:u(q[7])},fragment:id};
match q[5]{
    1=>self.placed.push(ctx.arena,placed),
    2=>self.placed.push_retained(ctx.arena,placed),
    _=>unreachable!()
}
self.independent=q[8]!=0;
self.baselines=Baselines{first:(q[11]&1!=0).then_some(u(q[9])),last:(q[11]&2!=0).then_some(u(q[10]))};
self.first_aligned=q[12]!=0;
self.last_aligned=q[13]!=0;
self.proved=q[14]!=0;
self.i=q[15] as usize;
self.descendants=q[16] as usize;
self.phase=match q[17]{17=>Phase::Place,19=>Phase::Descendants,_=>unreachable!()};
self.bounds.fx_update(core::array::from_fn(|j|read_long(&q,18+2*j)),q[26]);
Ok(())
""")
    p.write_text(body)
