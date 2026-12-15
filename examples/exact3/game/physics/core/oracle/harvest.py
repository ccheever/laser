import re
from adapter.math import generate
def cases(tests,s):
    fixture=(tests/"admission.rs").read_text().split("#[test]")[1]
    fixture=fixture.replace("limits.scratch_bytes(","charge(&limits,")
    arithmetic=(tests/"unit/arithmetic.rs").read_text()
    source=arithmetic[arithmetic.index('#[test]'):]
    calls=''.join(name+'();' for name in re.findall(r'#\[test\]\s*fn (\w+)',source))
    fixture+='mod math{'+generate(True)+'}\nmod arithmetic{use super::math::*; use exact_game_math::{Pose,Vec2,Vec3};use exact_game_physics_core::StepError;\n'
    fixture+=source.replace('#[test]','')+'pub fn run(){'+calls+'}}'
    (s/"fixtures.rs").write_text(fixture)
    from adapter.settings import record
    data=(tests/"admission.rs").read_text().split("#[test]")[2:]
    content=''.join(x for x in data if 'fn work_counters' not in x)
    calls=''.join(name+'();' for name in re.findall(r'\nfn (\w+)\(\)',content))
    with (s/"fixtures.rs").open('a') as f:
        f.write(record()+content.replace('.validate(','.observed(')+'\nfn admit(){defaults();'+calls+'}\n')
    lanes=(tests/"unit/lanes.rs").read_text()
    with (s/"fixtures.rs").open('a') as f:
        f.write(lanes[lanes.index("const SPECIAL"):lanes.index("/// The same value")])
