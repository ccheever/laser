"""Instrument merge entry to witness the timed-out edit without waiting."""
from pathlib import Path
import os
import shutil
import subprocess
import tempfile

def exercise():
    source=Path('inputs.lsrk').read_text()
    start=source.index('pub fn web_derives_inputs(')
    entry=source[start:source.index('@export_abi',start)].rstrip()
    helper=source[source.index('fn web_derives_key_cmp'):]
    loop='while lo<n:'
    assert helper.count(loop)==1 and entry.count('spans.len>64')==1
    # The last iteration finishes at n. Flag entry at n before an
    # empty [n,n) merge can run forever. Also observe the 32-row path.
    helper=helper.replace(loop,loop+'\n\t\t\tif lo==n: return -5')
    helper=helper.replace('let n=order.len','let n=order.len\n\tif n==32: return -6')
    parts=['from "text.lsrk" import base_compare, base_validate',entry,helper]
    parts.append(entry.replace('web_derives_inputs','threshold').replace('spans.len>64','spans.len>=64'))
    parts.append(entry.replace('web_derives_inputs','stalled').replace('web_derives_sorted','stuck_sort'))
    parts.append(helper[helper.index('fn web_derives_sorted'):].replace('web_derives_sorted','stuck_sort').replace(loop,'while lo<=n:'))
    parts.append('''pub fn test_web_derives_progress() -> bool:
	facets fuel
	var spans: FixedArray[u32,66]=fixed_new()
	var dst: FixedArray[u32,1]=fixed_new()
	if web_derives_inputs(text: b"", spans: spans.as_slice().take(64), edit indices: dst.as_mut_slice())!=1: return false
	if web_derives_inputs(text: b"", spans: spans.as_slice(), edit indices: dst.as_mut_slice())!=1: return false
	if threshold(text: b"", spans: spans.as_slice().take(64), edit indices: dst.as_mut_slice())!=-6: return false
	return stalled(text: b"", spans: spans.as_slice(), edit indices: dst.as_mut_slice())==-5
''')
    import json
    with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as d:
        path=Path(d)/'progress.lsrk'
        path.write_text('\n'.join(parts))
        shutil.copyfile(next(Path('vendor/base').glob('*/text.lsrk')),path.parent/'text.lsrk')
        cmd=[os.environ['LASER'],'test',path,'--json']
        info=json.loads(subprocess.check_output(cmd,timeout=90))
        assert info['ok'] and info['passed']==1 and info['entry_errors']==0
        assert info['entries'][0]['status']=='complete'
        return info['arms']

if __name__=='__main__':
    print(exercise())
