import sys,pathlib
s=pathlib.Path('vector/tests/runtime_bounds.rs').read_text()
s=s[s.index('use exact_vector'):].replace('#[test]', '').replace('validate_runtime_wire,','').replace('validate_runtime_wire(', 'capture(')
pathlib.Path(sys.argv[1]).write_text(s)
import os
s=pathlib.Path('vector/tests/seed.rs').read_text()
pathlib.Path(os.environ['SEEDS']).write_text(s[s.index('/// A mutation'):])
s=pathlib.Path('vector/src/lower.rs').read_text()
pathlib.Path(os.environ['LOWER']).write_text(s[s.index('enum Value<'):s.index('fn value<')]+s[s.index('fn view_box('):s.index('fn prop_name(')])
shape=s[s.index('    fn geometry('):s.index('/// What of SVG this build')]
seg=s[s.index('fn seg(s: &KSeg)'):s.index('fn view_box(')]
pathlib.Path(os.environ['SHAPES']).write_text('impl Probe {\n'+shape+seg)
pathlib.Path(os.environ['CONSTANT']).write_text(s[s.index("fn value<'a>"):s.index("/// Name the unresolved")])
