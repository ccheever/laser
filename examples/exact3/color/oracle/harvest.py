"""Run the original assertions with observers on calls in a scratch copy."""
from pathlib import Path
import re
import os

src = Path(os.environ["RUST_TREE"]) / "color/src"
out = Path(os.environ["COLOR_BUILD"])
lib = (src / 'lib.rs').read_text()
tests = (src / 'tests.rs').read_text()
names = re.findall(r'#\[test\]\s+fn (\w+)\(', tests)
assert len(names) == 22
# Private numeric probes and literal tables are invisible to a Rust
# dependent. Lift their definitions verbatim from the same pin.
private = [lib[lib.index('fn number('):lib.index('/// CSS\'s white space')],
           lib[lib.index('fn pq_nits('):lib.index('/// Extended linear sRGB in a Rec.')],
           'type M3 = [[f64;3];3];',
           lib[lib.index('const P3_TO_XYZ:'):lib.index('fn mul(')]]
tests = tests.replace('#[test]\nfn ', 'pub fn ')
for method in ['linear_srgb', 'in_srgb', 'srgb8', 'display_p3_8', 'css',
               'from_linear_srgb', 'to_linear_srgb']:
    tests = tests.replace('.'+method+'(', '.trace_'+method+'(')
tests = tests.replace('Interpolation::parse(', 'method_parse(')
tests = tests.replace('Wide::new(', 'wide_new(')
tests = tests.replace('let want = to_xyz(p, w);', 'let want = to_xyz(p, w); matrix(p,w,m);')
calls = ''.join(f'    tests::{n}();\n    mark("{n}");\n' for n in names)
helpers = ('\n'.join(private).replace('fn number(', 'pub fn number(')
           .replace('fn pq_nits(', 'pub fn pq_nits(').replace('const ', 'pub const ')
           .replace('type M3', 'pub type M3'))
(out/'native/private.rs').write_text(helpers)
(out/'harvest.rs').write_text(Path('oracle/harvest.rs').read_text() +
    '\nmod private {\n'+helpers+'\n}\nmod tests {\n'+tests+
    '\n}\nfn main() {\n'+calls+'    extra();\n}\n')
