// Run the private decision code with an immutable decoded-plan fixture.
// The walk, decoder and binding lookup are inputs to this comparison.
#[derive(Clone, Copy, PartialEq)]
struct NodesId(u32);
#[derive(Clone, Copy, PartialEq)]
struct ArmsId(u32);
#[derive(Clone, Copy)]
struct Node { arm: Option<ArmsId>, parent: Option<NodesId> }
struct Arm { region: usize }
#[derive(Clone, Copy)]
struct Instruction { op: exact_plan::Opcode, args: [u64;1] }
struct Binding { expr: usize }
enum PropId { NavigationKey }
mod exact_plan {
    use super::*;
    #[derive(Clone,Copy,PartialEq)]
    pub enum Opcode { LoadSlot=6,LoadResource=8,LoadParam=9,LoadItem=10,LoadBound=11,
        Field=12,Call=33,LoadLocal=38,Return=40,LoadIndex=47 }
    #[derive(Clone,Copy)]
    pub enum Stdlib { Stack=15,Top=16,SearchParam=19,Fragment=61 }
    impl Stdlib {
        pub fn from_wire(n:u8)->Option<Self> {
            [Self::Stack,Self::Top,Self::SearchParam,Self::Fragment].into_iter().find(|x| *x as u8 == n)
        }
    }
    #[derive(PartialEq)]
    pub enum RegionKind { Each, Other }
    pub struct RegionsRow {
        pub arm: Option<ArmsId>, pub parent: Option<NodesId>, pub kind: RegionKind, pub subject: usize
    }
    pub mod bytecode {
        use super::*;
        pub fn instructions(code:&[Instruction])->impl Iterator<Item=Result<Instruction,()>>+'_ {
            code.iter().copied().map(Ok)
        }
    }
}
mod plan {
    use super::*;
    pub struct Plan {
        pub nodes:Vec<Node>, pub regions:Vec<exact_plan::RegionsRow>,
        pub codes:Vec<Vec<Instruction>>,pub router:Option<NodesId>
    }
    impl Plan {
        pub fn node(&self,id:NodesId)->Node {self.nodes[id.0 as usize]}
        pub fn region(&self,i:usize)->&exact_plan::RegionsRow {&self.regions[i]}
        pub fn arm(&self,id:ArmsId)->Arm {Arm{region:id.0 as usize}}
        pub fn code(&self,i:usize)->&[Instruction] {&self.codes[i]}
    }
}
mod props {
    use super::*;
    pub fn binding(_: &plan::Plan,_:usize,_:PropId)->Option<Binding> {Some(Binding{expr:2})}
}
mod active {
    use super::*;
    pub fn walk(p:&plan::Plan,entries:Vec<usize>)->Vec<Instruction> {p.codes[entries[0]].clone()}
}
include!(env!("ROUTE_REFERENCE"));

fn main() {
    use exact_plan::{Opcode::*,RegionKind,RegionsRow};
    let ins=|op,arg| Instruction{op,args:[arg]};
    let mut p=plan::Plan{
        nodes:vec![Node{arm:Some(ArmsId(1)),parent:None},Node{arm:None,parent:Some(NodesId(0))}],
        regions:vec![
            RegionsRow{arm:None,parent:None,kind:RegionKind::Each,subject:0},
            RegionsRow{arm:Some(ArmsId(0)),parent:None,kind:RegionKind::Each,subject:1}],
        codes:vec![vec![ins(LoadSlot,5),ins(Field,1),ins(Return,0)],vec![],vec![]],
        router:Some(NodesId(5))
    };
    for (load,arg,read,f) in [(LoadItem,0,Field,1),(LoadSlot,5,Call,15),(LoadSlot,5,Field,1),
            (LoadSlot,0,Field,1),(LoadItem,0,Call,1),(LoadItem,0,Field,2),(LoadSlot,4,Field,1),(LoadItem,1,Field,1),(LoadSlot,5,Call,16)] {
        p.codes[1]=vec![ins(load,arg),ins(read,f),ins(Return,0)];
        for (op,a) in [(LoadItem,0),(LoadItem,1),(LoadItem,2),(LoadSlot,5),(LoadSlot,3),
            (Call,16),(Call,19),(Call,61),(Call,1),(LoadResource,0),(LoadIndex,0),
            (LoadBound,0),(LoadLocal,0),(LoadParam,0),(Return,0)] {
            for field in [0,1,2,3,4,5] {
                let mut code=vec![ins(op,a)];
                if field==5 {code.push(ins(Call,16));}
                if field!=4 {code.push(ins(Field,field%5));}
                p.codes[2]=code;
                println!("{} {} {} {} {} {} {} {}",load as u32,arg,read as u32,f,op as u32,a,field,
                    pattern_key_is_stable(&p,NodesId(1)) as u8);
            }
        }
    }
    p.regions[1].kind=RegionKind::Other;
    assert!(cold_route_row(&p,Some(ArmsId(1)),0).is_none());
}
