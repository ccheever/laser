"""Use the Rust tests' constructors verbatim up to the assertion boundary."""
def fixtures(tree):
    root = tree/'contract/lower'
    text = (root/'src/termination/tests.rs').read_text()
    def section(start,end):
        return text.split(start,1)[1].split(end,1)[0]
    result = 'fn work_size'+section('fn work_size','fn counted')
    result += 'fn scope(references:usize)->Plan {'+section('fn scoped_readings(references: usize, seed: Seed) -> Result<(usize, usize), String> {','    let bodies:')+'plan}\n'
    result += 'fn formatting(n:usize)->Plan {'+section('fn formatting_work(n: usize, seed: Seed) -> Result<(usize, usize), String> {','    let mut bodies')+'plan}\n'
    result += 'fn loops()->Plan {let plan = compile('+section('fn seeded_omission_of_render_instances','let (estimates').split('let plan = compile(')[1]+'plan}\n'
    result += 'fn callback(depth:usize)->Plan {use exact_plan::{asm::Asm, builder::PlanBuilder, Opcode};'+section('let check = |depth| {','let analysis = Check::new')+'plan}\n'
    remedy = (root/'tests/llp1254_termination_remedy.rs').read_text()
    import re
    result += 'fn remedies()->[&\'static str;2]{['+','.join(re.findall(r'r#".*?"#',remedy,re.S))+']}\n'
    return result
