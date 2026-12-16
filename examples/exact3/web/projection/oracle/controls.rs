// Adapter for the inputs of the contiguous cold-control block.
#[derive(Default)]
struct Cold {
    unread: bool, choice_reader: bool, select_reader: bool, checked_reader: bool,
    calendar_reader: bool, range_reader: bool, mounted_reader: bool,
    reader: bool, press: bool, control_press: bool, mounted: bool, discrete: bool,
}
#[derive(Default)]
struct Page { cold: Cold, cold_unread: Vec<u32>, cold_control: Option<bool> }
struct Props(&'static str);
enum PropId { Type }
impl Props { fn str(&self,_:PropId)->Option<&str>{Some(self.0)} }
struct Node {props:Props,node_type:NodeType}
enum NodeType {TextInput,Control,Other}
mod exact_plan { #[derive(Clone,Copy,PartialEq)] pub enum EventKind {Press,Other} }
struct Plan {router:Option<()>,event:exact_plan::EventKind,bound:bool}
struct Site(u32);
struct Authored {handlers:Vec<usize>}
struct Handler {event:exact_plan::EventKind}
impl Plan {
    fn node(&self,_:Site)->Authored { Authored{handlers:vec![0]} }
    fn handler(&self,_:&usize)->Handler { Handler{event:self.event} }
}
mod nodes { pub fn bound_value(p:&super::Plan,_:&super::Authored)->bool{p.bound} }
fn main() {
    let mut seed=495u32;
    for _ in 0..768 {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let kind=seed%3;
        let t=(seed>>8)%5;
        let tag=["span","button","select","input","textarea"][t as usize];
        let ty=(seed>>16)%6;
        let flags=seed>>23;
        let flag=|b:u32| flags&(1u32<<b)!=0;
        let enabled=flag(1) && !flag(2) && !flag(3);
        let reader=flag(4);
        let node=Node{props:Props(["","checkbox","switch","date","time","range"][ty as usize]),
            node_type:if !flag(8) {NodeType::Other} else if t==4 {NodeType::TextInput} else {NodeType::Control}};
        let plan=&Plan{router:flag(0).then_some(()),bound:flag(5),
            event:if flag(6){exact_plan::EventKind::Press}else{exact_plan::EventKind::Other}};
        let authored=plan.node(Site(0));
        let site=Site(0);
        let live=&flag(7);
        let mut page=Page::default();
        include!(env!("COLD_REFERENCE"));
        let c=page.cold;
        assert_eq!(page.cold_unread.len(),usize::from(c.unread));
        let bits=[c.unread,c.choice_reader,c.select_reader,c.checked_reader,c.calendar_reader,c.range_reader,
            c.mounted_reader,c.reader,c.press,c.control_press,c.mounted,c.discrete];
        let mask=bits.into_iter().enumerate().fold(0u32,|m,(i,x)|m|((x as u32)<<i));
        println!("{kind} {t} {ty} {flags} {mask}");
    }
}
