"""Use the plan-analysis scans join, with dependencies from this crate."""
from pathlib import Path

vendor = Path(__file__).resolve().parents[2]/'vendor'
modules = ['plan/types', 'base/text', 'plan/reader', 'plan/analysis/layout', 'plan/code/decode']
modules.extend('plan/analysis/'+part for part in ('common','plan','code','rows','row_deps','scans'))
parts = [(vendor/(name+'.lsrk')).read_text() for name in modules]
body = '\n'.join(parts)
assert 'pub fn pa_scans(' in body
# One shared text module avoids duplicate exports and keeps plan_utf8's
# no_alloc certificate within the same compilation unit as base_validate.
assert not any(line.startswith('from ') for line in body.splitlines())
Path('text.lsrk').write_text(body)
