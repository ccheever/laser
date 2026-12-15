use exact_layout::*;
type U = LayoutUnit;
pub type Answer = [u32; 12];
pub fn raw(v: U) -> u32 { v.raw() as u32 }
fn unit(v: u32) -> U { U::from_raw(v as i32) }
pub fn avail(v: Available) -> [u32;2] {
    match v {
        Available::Definite(x) => [0, raw(x)],
        Available::MinContent => [1, 0],
        Available::MaxContent => [2, 0],
    }
}
pub fn basis(v: Option<U>) -> [u32;2] { [v.is_some() as u32,raw(v.unwrap_or_default())] }
pub fn input(args: &[u32]) -> [u32;16] {
    let mut a=[0;16];
    a[..args.len()].copy_from_slice(args);
    a
}
pub fn shape(s: &BoxStyle) -> [u32;10] {
    let c = s.columns.as_deref();
    [15, s.display as u32, s.position as u32, s.float as u32,
     s.align_content as u32, s.overflow[0] as u32, s.overflow[1] as u32,
     c.and_then(|x|x.count).is_some() as u32, c.and_then(|x|x.width).is_some() as u32,
     matches!(s.leaf_sizing, LeafSizing::Replaced{..}) as u32]
}
pub fn space_inputs(parent: Writing, p:[Option<U>;2], a:[Available;2],
                    w:Writing, env:EnvRevision) -> [u32;14] {
    let [[b,c],[d,e]]=p.map(basis);
    let [[f,g],[h,i]]=a.map(avail);
    [10,parent.mode as u32,b,c,d,e,f,g,h,i,w.mode as u32,w.direction as u32,env.0 as u32,(env.0>>32) as u32]
}
pub trait Wire: Sized {
    fn encode(self) -> Answer;
    fn decode(a:Answer) -> Self;
}
macro_rules! wire {
    ($t:ty, $v:ident => $words:expr, $a:ident => $out:expr) => {
        impl Wire for $t {
            fn encode(self) -> Answer {
                let $v=self;
                let values=$words;
                let mut w=[0;12];
                w[..values.len()].copy_from_slice(&values);
                w
            }
            fn decode($a: Answer) -> Self {$out}
        }
    }
}
wire!(bool,v=>[v as u32],a=>a[0]!=0);
wire!(U,v=>[raw(v)],a=>unit(a[0]));
wire!(LayoutPoint,v=>[raw(v.x),raw(v.y)],a=>Self{x:unit(a[0]),y:unit(a[1])});
wire!(LayoutSize,v=>[raw(v.width),raw(v.height)],a=>Self{width:unit(a[0]),height:unit(a[1])});
wire!(MarginStrut,v=>[raw(v.positive),raw(v.negative)],a=>Self{positive:unit(a[0]),negative:unit(a[1])});
wire!(Solver,v=>[v as u32],a=>[Solver::Block,Solver::Flex,Solver::Grid,Solver::Table][a[0] as usize]);
wire!([U;2],v=>v.map(raw),a=>[unit(a[0]),unit(a[1])]);
wire!([[U;2];2],v=>[raw(v[0][0]),raw(v[0][1]),raw(v[1][0]),raw(v[1][1])],
      a=>[[unit(a[0]),unit(a[1])],[unit(a[2]),unit(a[3])]]);
wire!([[usize;2];2],v=>[v[0][0] as u32,v[0][1] as u32,v[1][0] as u32,v[1][1] as u32],
      a=>[[a[0] as usize,a[1] as usize],[a[2] as usize,a[3] as usize]]);
impl Wire for ConstraintSpace {
    fn encode(self)->Answer {
        assert_eq!(self,Self{available:self.available,percent_basis:self.percent_basis,
            new_formatting_context:self.new_formatting_context,writing:self.writing,
            env:self.env,..Default::default()});
        let [[a,b],[c,d]]=self.available.map(avail);
        let [[e,f],[g,h]]=self.percent_basis.map(basis);
        [a,b,c,d,e,f,g,h,self.new_formatting_context as u32,
         self.writing.mode as u32 | (self.writing.direction as u32)<<8,
         self.env.0 as u32,(self.env.0>>32) as u32]
    }
    fn decode(a:Answer)->Self {
        assert!(a[8]<2,"non-default child constraint fields");
        let available=|tag,word|[Available::Definite(unit(word)),Available::MinContent,Available::MaxContent][tag as usize];
        let mode=[WritingMode::HorizontalTb,WritingMode::VerticalRl,WritingMode::VerticalLr,
                  WritingMode::SidewaysRl,WritingMode::SidewaysLr][(a[9]&255) as usize];
        let direction=[Direction::Ltr,Direction::Rtl][(a[9]>>8) as usize];
        Self {
            available:[available(a[0],a[1]),available(a[2],a[3])],
            percent_basis:[(a[4]!=0).then(||unit(a[5])),(a[6]!=0).then(||unit(a[7]))],
            new_formatting_context:a[8]!=0, writing:Writing{mode,direction},
            env:EnvRevision(u64::from(a[10])|(u64::from(a[11])<<32)),..Default::default()
        }
    }
}
