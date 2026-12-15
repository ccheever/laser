fn query(input:Vec<u8>)->Reply{
    let mut v=[0;32];
    assert!(lb_native::lb_position_call(&input,&mut v).unwrap());
    v
}
fn u(v:u32)->U{U::from_raw(v as i32)}
fn pair(v:&[u32])->Option<U>{(v[0]!=0).then_some(u(v[1]))}
fn unpack_rect(v:&[u32])->LayoutRect{LayoutRect{x:u(v[0]),y:u(v[1]),width:u(v[2]),height:u(v[3])}}
fn direction(d:u32)->Direction{[Direction::Ltr,Direction::Rtl][d as usize]}
fn unpack_cb(v:&[u32])->PositioningContainer{
    use WritingMode::*;
    let mode=[HorizontalTb,VerticalRl,VerticalLr,SidewaysRl,SidewaysLr][v[4] as usize];
    PositioningContainer{padding_box:unpack_rect(v),writing:Writing{mode,direction:direction(v[5])}}
}
fn unpack_sides(v:&[u32])->LayoutSides{LayoutSides{top:u(v[0]),right:u(v[1]),bottom:u(v[2]),left:u(v[3])}}
impl PositionedBox {
    pub fn new(entry:OutOfFlow,solver:Solver,containing:PositioningContainer,env:EnvRevision,tree:&dyn LayoutTree)->Result<Self,UnitDiagnostic>{
        Self::new_with_clearance(entry,solver,containing,LayoutSides::default(),env,tree)
    }
    pub fn new_with_clearance(entry:OutOfFlow,solver:Solver,containing:PositioningContainer,clearance:LayoutSides,env:EnvRevision,tree:&dyn LayoutTree)->Result<Self,UnitDiagnostic>{
        let s=tree.style(entry.node);
        let v=query(new_input(entry,containing,clearance,s,tree.calc_table()));
        match v[0]{0=>(),1=>return Err(UnitDiagnostic::NanInput),2=>return Err(UnitDiagnostic::Saturated),7=>return Err(UnitDiagnostic::NeedsIntrinsicSize),_=>unreachable!()}
        let space=ConstraintSpace{
            available:[v[22],v[23]].map(|x|Available::Definite(u(x))),
            percent_basis:[v[20],v[21]].map(|x|Some(u(x))),
            fixed:[24,26].map(|i|pair(&v[i..]).map(|width|(width,Definite(true)))),
            new_formatting_context:v[31]!=0,env,writing:s.writing,..Default::default()
        };
        Ok(Self{entry,solver,space,insets:[7,9,11,13].map(|i|pair(&v[i..])),
            margin:unpack_sides(&v[15..]),containing:unpack_cb(&v[1..]),inline:v[19] as usize,
            stage:Stage::Start,#[cfg(debug_assertions)] exporter_resolves:false})
    }
    #[cfg(debug_assertions)]
    pub(crate) fn resolving_in_the_exporter(mut self)->Self{self.exporter_resolves=true;self}
    pub fn step(&mut self,ctx:&StepContext<'_>)->PositionedStep{
        let node=self.entry.node;
        let style=ctx.tree.style(node);
        let mut id=None;
        let answer=match self.stage {
            Stage::Start=>[0,0],
            Stage::Shrink=>{
                let FrameAnswer::Intrinsic(v)=ctx.child.unwrap().unwrap() else{unreachable!("positioned intrinsic question returns inline sizes")};
                [w(v.min_content),w(v.max_content)]
            }
            Stage::Place=>{
                let FrameAnswer::Layout(i)=ctx.child.unwrap().unwrap() else{unreachable!("positioned layout returns a fragment")};
                id=Some(i);
                ctx.arena.with(i,|f|[w(f.size.width),w(f.size.height)])
            }
        };
        let v=query(step_input(self,style,answer));
        let kind=match v[28] {
            1=>{
                self.stage=Stage::Shrink;
                let space=&self.space;let normalized=query(intrinsic_input(self,ctx));
                QuestionKind::Intrinsic(IntrinsicInput{writing:space.writing,epoch:ctx.tree.epoch(node),env:space.env,
                    percent_basis:[pair(&normalized[0..]),pair(&normalized[2..])],
                    definite_block:pair(&normalized[4..]),..Default::default()})
            }
            2=>{
                self.stage=Stage::Place;
                self.space.available[0]=Available::Definite(u(v[22]));
                QuestionKind::Layout(self.space.clone())
            }
            3=>return PositionedStep::Place(id.unwrap(),LayoutPoint{x:u(v[29]),y:u(v[30])}),
            _=>unreachable!()
        };
        PositionedStep::Ask(Question{node,solver:self.solver,kind})
    }
}
#[cfg(debug_assertions)]
impl super::MeasuredBlockFrame {
    pub(crate) fn seeded_static_entry(&self,mut e:OutOfFlow,c:PositioningContainer)->OutOfFlow {
        let v=query(seed_input(self,e,c));
        e.static_position.x=u(v[1]);e.static_writing.direction=direction(v[2]);
        if let Some(rect)=&mut e.static_rect{
            use StaticAlignment::*;
            rect.align=[v[3],v[4]].map(|tag|[Near,Far,Center,SafeCenterNear,SafeCenterFar,SafeFar,SafeNear,SpaceCenter,SpaceEnd,SafeSpaceCenter,SafeSpaceEnd,SafeSpaceStart][tag as usize]);
        }
        e
    }
}
