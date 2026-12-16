"""Run the pin's private decisions on projected Rust inputs in the oracle."""
from pathlib import Path


def decisions(harvest, lib, template):
    cut = lib.index("    fn cut(", lib.index("impl Scope for Item"))
    fill = template.index("    fn fill(self, def:")
    cache = template.index("if !field.unsets_on_refusal()")
    text = template.index("else if field.unsets_on_refusal()",cache)
    # Preserve the exact predicates. Replace the actions (return cached
    # value, run text, run ordinary field) with their wire discriminants.
    expr = (template[cache:template.index("{",cache)] + "{1} " +
            template[text:template.index("{",text)] + "{2} else {3}")
    source = """
use exact_core::scene_delta::Field;
use exact_plan::Code;

pub fn binding(field: Field, last_expr: Option<(Code, ())>, expr: Code) -> u32 {
    """ + expr + """
}
struct Outer(Option<u16>);
impl Outer {
    fn cut(&self, _: Option<u32>) -> Option<u16> {self.0}
}
struct Item {region:Option<u32>, outer:Outer}
impl Item {
""" + lib[cut:lib.index("    fn clock",cut)] + """
}
pub fn depth(region:Option<u32>, wanted:Option<u32>, outer:u16) -> Option<u16> {
    Item{region,outer:Outer(Some(outer))}.cut(wanted)
}
trait Sole {fn entered_fill(&self);}
struct Context<T>(T);
type Value = u32;
struct SlotLink<'a> {
    def:u32, slot_arm:Option<u32>, context:&'a Context<Value>, caller:ScopePath<'a>,
}
#[derive(Clone,Copy,Default)]
struct ScopePath<'a> {call:Option<&'a SlotLink<'a>>}
impl<'a> ScopePath<'a> {
""" + template[fill:template.index("    fn site(",fill)] + """
}
pub fn lookup(rows: &[(u32,Option<u32>)], def:u32) -> u32 {
    let contexts: Vec<_> = (0..rows.len() as u32).map(Context).collect();
    fn visit<'a>(rows:&[(u32,Option<u32>)], ctx:&'a [Context<u32>], path:ScopePath<'a>, def:u32)->u32{
        let Some((&(id,arm),rest))=rows.split_last() else {
            return path.fill(def,None).map_or(u32::MAX,|hit|hit.0.0)
        };
        let link=SlotLink{def:id,slot_arm:arm,context:&ctx[rest.len()],caller:path};
        visit(rest,ctx,ScopePath{call:Some(&link)},def)
    }
    visit(rows,&contexts,ScopePath::default(),def)
}
"""
    (harvest/"decisions.rs").write_text(source)
    adapter=Path("oracle/adapter/lib.rs").read_text()
    (harvest/"adapter_counts.rs").write_text(adapter[adapter.index("struct Counts"):])


def schedules(harvest, template):
    start = template.index("        let mut initializers = vec!")
    middle = template.index("        let calls = components::lower_calls", start)
    state = template.index("        let stateful =", middle)
    end = template.index("        Ok(Forest {", state)
    (harvest/"schedule.rs").write_text("""
use exact_plan::{Plan, SlotsId};
pub fn reference(p:&Plan)->Result<(Vec<Vec<(SlotsId, u32)>>,bool),String>{
    let mut ordinal=0;
    let mut lower=|_:&[u8]| -> Result<u32,String> { ordinal+=1; Ok(ordinal-1) };
""" + template[start:middle] + template[state:end] + """
    Ok((initializers,stateful))
}
""")


def properties(harvest,lib):
    # Preserve the pin's index checks, lookup and publication, substituting
    # small tokens for the opaque Value and a supplied successful evaluation.
    body=lib[lib.index("        let Some(index) = derive.checked_sub(self.props_start)"):lib.index("                let prior = self.outer.reads()",lib.index("impl Scope for ComponentFrame"))]
    store=lib[lib.index("                cache[index] = Some("):lib.index("                Ok(Some(value))",lib.index("                cache[index] = Some("))]
    (harvest/"properties.rs").write_text("""
use std::collections::BTreeSet;
type Value=u32;
enum Props {
    Captured(Vec<Value>),
    Lazy {args:Vec<()>,cache:Vec<Option<(Value,BTreeSet<usize>)>>},
}
struct Outer;
impl Outer {
    fn reads(&mut self)->Option<&mut BTreeSet<usize>> {None}
    fn component_prop(&self,_:(),_:u32,_:usize,_:usize)->Result<Option<u32>,Trap> {Ok(None)}
}
#[derive(Debug)]
enum Trap {CallDepth{pc:usize}}
struct Frame {props_start:u32, props:Props,outer:Outer}
impl Frame {
    fn query(&mut self,derive:u32,depth:usize,value:u32,reads:BTreeSet<usize>)->Result<Option<u32>,Trap>{
        let (pc,plan)=(0,());
""" + body + store + """
                Ok(Some(value))
            }
            _=>Ok(None)
        }
    }
}
pub fn sequence()->[(u32,u32,u64);5] {
    let mut f=Frame{props_start:7,props:Props::Lazy{args:vec![();2],cache:vec![None;2]},outer:Outer};
    let result=f.query(8,0,4,[1,17].into_iter().collect()).unwrap();
    assert_eq!(result,Some(4));
    [6,7,8,9,u32::MAX].map(|id| {
        let hit=f.query(id,64,0,BTreeSet::new()).ok().flatten();
        let cells=if let Props::Lazy{cache,..}=&f.props {cache[1].as_ref().unwrap().1.len()}else{0};
        (7,id,hit.map_or(0, |value| (cells as u64)<<32|u64::from(value)))
    })
}
""")


def charges(harvest, gated):
    start=gated.index("    fn outer(&mut self, bytes:")
    end=gated.index("    /// A text or test-id",start)
    (harvest/"debit.rs").write_text("""
struct Step{pc:usize}
enum Trap{ValueTooLarge{pc:usize}}
struct Hook(bool);
impl Hook {
    fn charge_outer(&mut self,_:(),_:usize)->Result<(),Trap>{self.0=true; Ok(())}
}
struct Walk<'a>{charged:usize,keep:Option<&'a mut Hook>,p:()}
impl Walk<'_> {
""" + gated[start:end] + """
}
pub fn reference(spent:usize,bytes:usize,outer:bool,hook:bool)->(usize,u32){
    let mut observer=Hook(false);
    let mut walk=Walk{charged:spent,keep:hook.then_some(&mut observer),p:()};
    let answer=if outer {walk.outer(bytes,&[])} else {walk.charge(bytes,&[])};
    let total=walk.charged;
    (total,match answer{Err(Trap::ValueTooLarge{pc:0})=>0, Err(_)=>unreachable!(),Ok(())=>1+u32::from(observer.0)})
}
""")
