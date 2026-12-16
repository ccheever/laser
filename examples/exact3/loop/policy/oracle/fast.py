"""Use the same Wasm stage with a file's fixed cases or the whole replay."""
import os
from pathlib import Path

def corpus(source, replay, mode):
    core=Path('oracle/sweep/core.order').read_text()
    order=Path('order').read_text()
    assert order.startswith(core)
    extra=order[len(core):].splitlines()
    which=os.getenv('POLICY_SAMPLE')
    if which:
        # Keep each extension independent of unrelated later modules.
        for f in extra:
            if f!=which+'.lsrk':
                source=source.replace(Path(f).read_text(),'')
        extra=[f for f in extra if f==which+'.lsrk']
    def cases():
        fixed='\n'.join((Path('oracle')/f).read_text() for f in extra)
        if mode!='fast':
            return replay()+'\n'+fixed
        if extra: return fixed
        # Original implementation files reuse the committed Rust captures.
        import re
        tags={'lookup':'lookup','owners':'parse|shared|coverage','bounds':'bounds',
              'transition':'revision','changes':'auth','unit':'auth','authorize':'auth','bridge':'parse'}
        names=tags[which].split('|')
        blocks=re.split(r'(?=^(?:pub )?fn )',replay(),flags=re.M)
        return '\n'.join(b for b in blocks if b and (b.startswith('fn ') or any('_'+n+'_' in b.splitlines()[0] or '_'+n+'(' in b.splitlines()[0] for n in names)))
    return source,cases
