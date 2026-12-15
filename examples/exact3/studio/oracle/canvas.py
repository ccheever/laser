"""Build a second client from the unmodified server test's fixture expressions.
The actual Cargo test target is always left alone."""
import re
from pathlib import Path

def harvest(tree):
    source=(tree/'studio/tests/canvas.rs').read_text()
    tests=re.findall(r'#\[test\]\nfn (\w+)\(',source)
    def observe(anchor,code):
        nonlocal source
        assert source.count(anchor)==1
        source=source.replace(anchor,anchor+'\n'+code)
    observe('let hits: Vec<_> = next.text.match_indices(from).map(|(at, _)| at).collect();',
            'println!("K if not studio_canvas_anchor(source: {}, anchor: {}, hits: {}): return false", bytes(&next.text), bytes(from), hits.len());')
    observe('fn of(&self, rung: &Rung) -> bool {',
            'println!("K if not studio_canvas_refusal(code: {}, message: {}, wanted: {}, term: {}, expected: {}): return false",bytes(&self.code),bytes(&self.message),bytes(rung.code),bytes(rung.term),self.code == rung.code && self.message.contains(rung.term));')
    observe('let (floor, app) = (code(floor), code(app));',
            r'println!("K if not studio_canvas_lines(floor: {}, app: {}, expected: {}): return false",bytes(&floor.join("\n")),bytes(&app.join("\n")),floor==app);')
    observe('let ceiling = |key: &str| row[key].as_integer().expect("a [studio] ceiling") as usize;',
            'for &(k,v) in counts {println!("K if not studio_canvas_ceiling(value: {v}, limit: {}, exceeded: {}): return false",ceiling(k),v>ceiling(k));}')
    source=source.replace('#[test]','')+r'''
fn bytes(text:&str)->String{
    let mut b=String::from("b\"");
    for c in text.bytes(){b.push_str(&format!("\\x{c:02x}"));}
    b.push('"');
    b
}
fn main(){
'''
    for name in tests:
        source+=f'println!("K pub fn test_canvas_{name}() -> bool:");{name}();println!("K return true");\n'
    path=tree/'studio/server/examples/harvest.rs'
    path.parent.mkdir(exist_ok=True)
    path.write_text(source+'}\n')
    return tests

def vectors(stdout,tests):
    statements=[line[2:] for line in stdout.splitlines() if line.startswith('K ')]
    assert sum(s.startswith('pub fn') for s in statements)==len(tests)>0
    assert all('if not' in case for case in '\n'.join(statements).split('pub fn')[1:])
    return ''.join(('' if s.startswith('pub fn') else '\t')+s+'\n' for s in statements)
