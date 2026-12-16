"""Run Plan::new and finish with the original declarations and public Data."""
from pathlib import Path
import os

core = Path(os.environ['RUST_TREE'])/'game/core'
src = (core/'src/save/migration.rs').read_text()
plan = src[src.index("struct Plan<'a>"):src.index('    fn row<const REPORT: bool>')]
# Schema is only dereferenced by the cfg(test) counters in these methods.
assert plan.count('_schema.') == 1 and 'work: &_schema.registration.load_work' in plan
fields = (core/'tests/input_current.rs').read_text()
fields = fields[fields.index('#[derive('):fields.index('#[derive(Clone, Default)]')]
Path('paths_def.rs').write_text(fields + '\nstruct Schema;\n' + plan + '}\n')
