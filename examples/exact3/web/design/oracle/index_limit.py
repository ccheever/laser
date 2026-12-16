"""Test the capacity arithmetic before any mutant can allocate a full arena."""
from stage import root,work
import json,os,subprocess
src=(root/'scripts.lsrk').read_text()
size=src[src.index('fn web_design_index_size'):src.index('fn web_design_append')]
tests=(root/'oracle/audit_routes.lsrk').read_text()
bounds=tests[tests.index('pub fn test_web_design_capacity_limits'):tests.index('pub fn test_web_design_bucket_wrap')]
(work/'index_limit.lsrk').write_text(size+bounds)
data=json.loads(subprocess.check_output([os.environ['LASER'],'test','index_limit.lsrk','--json'],cwd=work))
entry,=data['entries']
assert data['ok'] and entry['status']=='complete' and data['passed']==1
