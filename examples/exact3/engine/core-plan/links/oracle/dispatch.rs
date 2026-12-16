// The harness inserts the pin's inspection expression and repeated body.
// Record only the typed provider calls. A supplied value differs from
// the explicit Option(None) published for a missing value.
#[path = "abi/production.rs"]
#[allow(dead_code)]
mod port;
use port::ffi as k;
use port as cp_port;
type SlotId = u32;
type ColumnLink = ();
mod exact_plan { pub type Plan = (); }
mod paint { pub(super) type PaintRows = super::Paint; }
mod regions { pub(super) type DescriptionMargins = super::Description; }
mod exact_core_regions { pub mod template { pub struct Forest; } }
mod exact_core_eval { pub enum Trap { Malformed {pc:u32} } }
static FAULT: std::sync::OnceLock<String> = std::sync::OnceLock::new();
fn fault(name: &str) -> bool { FAULT.get().unwrap() == name }

// INSERT_ADAPTER


#[derive(Clone, Copy)]
struct Product<'a> { bound_edges: &'a [u16] }
struct Links<'a> { product: Option<Product<'a>> }
struct Binding { id: u16 }
struct Rule(u32);
impl Rule {
    fn style(&self) -> Option<&Self> { Some(self) }
    fn border_width_side(&self) -> Option<()> { (self.0 & 1 != 0).then_some(()) }
    fn border_style_side(&self) -> Option<()> { (self.0 & 2 != 0).then_some(()) }
}

fn missing<const SELECT: u32>(links: Links<'_>, rule: Rule, b: Binding) -> bool {
    // INSERT_EDGE
    edge_missing
}

mod exact_core {
    pub mod scene_delta {
        #[derive(Clone, Copy)]
        pub enum StringProperty { SemanticTag }
    }
}
#[derive(Clone, Copy)]
enum Field { Ordinary, String(exact_core::scene_delta::StringProperty), HostStyle(u32) }
enum Value { Option(Option<()>), Supplied }
enum CoreFault { InvalidPlan, Provider }
type Turn<'a> = Recorder;
struct Recorder { trace: u32, fail: u32, declared: bool }
impl Recorder {
    fn call(&mut self, op: u32) -> Result<(), CoreFault> {
        self.trace = self.trace * 10 + op;
        if op == self.fail { Err(CoreFault::Provider) } else { Ok(()) }
    }
    fn declaration(&mut self, _: u32) -> Option<()> {
        self.trace = self.trace * 10 + 2;
        self.declared.then_some(())
    }
}
struct Description { mount: fn(&(), &mut Turn, u32, Option<&Value>) -> Result<(), CoreFault> }
struct Paint;
impl Paint {
    fn publish_host_style(&self, _: &(), _: (), _: u32, v: &Value, turn: &mut Turn, _: u32) -> Result<(), CoreFault> {
        turn.call(match v { Value::Supplied => 3, Value::Option(None) => 4, _ => unreachable!() })
    }
}
fn publish<const SELECT: u32>(_: Option<&ColumnLink>, _: Field, turn: &mut Turn, _: &mut (), _: u32,
    _: Option<&Value>, _: Option<()>) -> Result<(), CoreFault> {
    turn.call(5)
}
fn repeated<'a,const SELECT: u32>(plan: &'a (), columns: Option<&'static ColumnLink>, paint: Option<&'a Paint>,
    descriptions: Option<&'a Description>) -> impl Fn(Field, &mut Turn, u32, Option<&Value>) -> Result<(), CoreFault> + 'a {
    // INSERT_REPEATED
}

fn compare<const SELECT: u32>(kind: u32, mask: u32, fail: u32) {
    let field = match kind {
        0 => Field::Ordinary,
        1 => Field::String(exact_core::scene_delta::StringProperty::SemanticTag),
        _ => Field::HostStyle(7),
    };
    let mut turn = Turn {trace:0, fail, declared:mask&4!=0};
    static DESC: Description = Description {mount: |_,t,_,_| t.call(1)};
    let f = repeated::<SELECT>(&(), None, (mask&8!=0).then_some(&Paint), (mask&2!=0).then_some(&DESC));
    let answer = f(field, &mut turn, 0, (mask&16!=0).then_some(&Value::Supplied));
    let mut actual = Turn {trace:0,fail,declared:mask&4!=0};
    let got = repeated_call::<SELECT>(&(), None, (mask&8!=0).then_some(&Paint),
        (mask&2!=0).then_some(&DESC),field,&mut actual,0,(mask&16!=0).then_some(&Value::Supplied));
    assert_eq!(actual.trace,turn.trace,"repeated mismatch {kind} {mask} {fail}");
    let end = match answer {
        Ok(()) => 6, Err(CoreFault::InvalidPlan) => 7, Err(CoreFault::Provider) => 8,
    };
    assert_eq!(match got {
        Ok(()) => 6, Err(CoreFault::InvalidPlan) => 7, Err(CoreFault::Provider) => 8,
    },end,"repeated mismatch {kind} {mask} {fail}");
    println!("repeat_trace\t{kind}\t{mask}\t{fail}\t{}",turn.trace*10+end);
}

fn main() {
    FAULT.set(std::env::args().nth(1).unwrap_or_default()).unwrap();
    let forest = exact_core_regions::template::Forest;
    for op in 0..4 {
        assert!(matches!(forest_request(&forest,op),Ok(Some(f)) if std::ptr::eq(f,&forest)), "target mismatch {op}");
        match forest_request(&(),op) {
            Ok(None) if op==1 => (),
            Err(exact_core_eval::Trap::Malformed{pc:0}) if op!=1 => (),
            _ => panic!("target mismatch {op}"),
        }
    }
    for kind in 0..3 {
        for mask in 0..32 {
            for fail in [0,1,3,4,5] {
                if mask&1!=0 { compare::<PROPERTY_WORDS>(kind,mask,fail); }
                else { compare::<0>(kind,mask,fail); }
            }
        }
    }
    let mut seed = 0xed6eu32;
    let mut matches = 0;
    let mut cases = 0;
    // Exercise the adapter's complete-u16 chunk boundary and a late match.
    for len in [127,128,129,256,257] {
        let mut edges = vec![0;len];
        edges[len-1]=65535;
        let product=Product{bound_edges:&edges};
        for id in [1,65535] {
            assert_eq!(edge_missing(BOUND_STYLE,Some(&product),id,true,false),
                       !edges.contains(&id),"edge mismatch {len} {id}");
        }
    }
    for i in 0..1_048_576u32 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let a = (seed>>16) as u16;
        let data = [a,0,65535,1,a,258,a.swap_bytes()];
        let table = &data[..(seed as usize >> 8) % 8];
        let id = match (seed>>12)&3 {0=>a,1=>65535,2=>0,_=>seed as u16};
        let linked = i&4!=0;
        let product = linked.then_some(Product {bound_edges:table});
        let links = Links { product };
        let expected = if i&8!=0 { missing::<BOUND_STYLE>(links,Rule(i),Binding{id}) }
                       else { missing::<0>(links,Rule(i),Binding{id}) };
        let select = if i&8!=0 { BOUND_STYLE } else { 0 };
        let got = edge_missing(select,product.as_ref(),id,i&1!=0,i&2!=0) as u32;
        assert_eq!(got,expected as u32,"{i} {id} {table:?}");
        matches+=got;
        cases+=1;
    }
    println!("edges\t{cases}\t{matches}");
}
