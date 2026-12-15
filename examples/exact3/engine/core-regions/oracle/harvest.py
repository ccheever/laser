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
