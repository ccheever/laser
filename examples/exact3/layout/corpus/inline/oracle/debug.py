"""Compare the unchanged debug controls, including assertions excluded in release."""
import re
from check import COMMANDS, OUT, RUST, run

def verify(env):
    filters=['controls::'+name+'::' for name in (
        'inline leading justify_spaces bidi_wrap bidi_pieces trailing_space '
        'vertical_align wrapping repairs paragraph_edges seeds paragraph_runs text_properties').split()]
    first=len(COMMANDS)
    result={}
    for label,root in [('stock',RUST),('adapter',OUT/'integrated')]:
        args=['--target-dir',OUT.parent/'layout-corpus-inline'/'stock-debug'] if label=='stock' else []
        code,log=run('cargo','test','--offline','--locked',*args,'-p','exact-layout-corpus',
            '--bin','exact-layout-corpus','--','--nocapture','--test-threads=1',*filters,
            cwd=root,env=env if label=='adapter' else {},failure=None)
        (OUT/(label+'-inline.log')).write_bytes(log)
        text=log.decode(errors='replace')
        counts=re.findall(r'test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored;',text)
        if len(counts)!=1: raise RuntimeError(text[-2400:])
        passed,failed,ignored=map(int,counts[0])
        assert passed+failed+ignored>0 and 'lc_original_cases' not in text
        rows=[line for line in text.splitlines() if line.startswith(('not kept:','kept and gone:','nested ','paragraph-line-edges\tnested '))]
        names=re.findall(r'^    (controls::[a-z0-9_:]+)$',text,re.M)
        assert len(names)==failed
        result[label]=dict(exit=code,passed=passed,failed=failed,ignored=ignored,failures=names,diagnostic=rows)
        print('inline',label,passed,'passed',failed,'failed',ignored,'ignored',flush=True)
    assert result['stock']==result['adapter'], result
    result['commands']=COMMANDS[first:]
    return result
