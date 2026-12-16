"""Exercise the two failure paths missed by replay and generated plans."""
from pathlib import Path
import json
import os
import shutil
import subprocess
import tempfile

def run(root,source):
    # A deterministic allocation refusal. Change only the local budget,
    # identically on the control and every seeded copy.
    init='var slots: Arena[u32]=arena_new(0)'
    assert source.count(init)==1
    bounded=source[source.index('fn cli_loc_cost_names('):source.index('fn cli_loc_precedes(')]
    source+='\n'+bounded.replace(init,init.replace('(0)','(1)')).replace('fn cli_loc_cost_names(', 'fn limited_names(')
    control='from "text.lsrk" import base_validate, base_compare\nconst CLI_LOC_NONE: u32=0xffffffff\n'+source
    control+='\n'+Path('oracle/cost_guards.lsrk').read_text()+'''
pub fn test_cli_loc_name_budget() -> bool:
    var costs: Arena[CliLocCost]=arena_new(0)
    var ids: Arena[u32]=arena_new(0)
    var instances: FixedArray[u32,4]=fixed_new()
    return not limited_names(names: b"",instances: instances.as_slice(),root: true,edit costs:,edit ids:)
'''.replace('    ','\t')
    with tempfile.TemporaryDirectory(dir=root) as tmp:
        work=Path(tmp)
        shutil.copyfile('vendor/base/text.lsrk',work/'text.lsrk')
        (work/'bounds.lsrk').write_text(control)
        result=subprocess.run([os.environ['LASER'],'test','bounds.lsrk','--json'],cwd=work,stdout=subprocess.PIPE)
        report=json.loads(result.stdout)
        entry,=report['entries']
        assert report['test_report_version']==2 and entry['path']=='bounds.lsrk' and entry['status']=='complete'
        assert not report['entry_errors'] and not report['fuel_exhausted']
        assert report['passed']+report['failed']==3 and report['ok']==(result.returncode==0)
        assert len(entry['tests'])==3 and all(t['status'] in ('passed','failed') for t in entry['tests'])
        return [t['name'] for t in entry['tests'] if t['status']=='failed']
