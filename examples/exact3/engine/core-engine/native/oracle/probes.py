from pathlib import Path
import re
from adapter.install import link
from overlay import prepare, root, src, cargo, tmp, original

def generated():
    prepare()
    link(root,tmp/'abi')
    data=(original/'engine/core-plan/src/native_tables.rs').read_text()
    refs=[]
    for name in ['grabber','closedby_value','part_value','autocomplete']:
        m=re.search(r'^( *)fn '+name+r'\(',data,re.M)
        end='\n'+m[1]+'}'
        refs.append(data[m.start():data.index(end,m.end())+len(end)])
    code=Path('oracle/generated.rs').read_text()
    assert code.count('// INSERT_REFERENCE')==1
    with (src/'native.rs').open('a') as out:
        out.write('\n'+code.replace('// INSERT_REFERENCE','\n'.join(refs)))
    args=['-p','exact-core-engine','--lib','--','native::ce_generated::','--nocapture']
    status,log=cargo('generated',*args)
    assert status==0
    count=int(re.search(r'native generated (\d+) each',log)[1])
    assert count>=1_000_000
    for case in ['gradient_and_bytes','removed_child_reference','long_parts']:
        assert case+' ... ok' in log
    return dict(command='cargo test --offline --locked '+' '.join(args),
                cases_per_entry=count,entries=['local_drop','gesture_spec','field','navigation_extract',
                                                'dialog_entry','dialog_publish'])
if __name__=='__main__':
    print(generated())

def adapter_control():
    """Mutate the generated ABI only in scratch. Require a real assertion failure."""
    bindings=root/'engine/core-engine/ce-native-abi/lib.rs'
    saved=bindings.read_text()
    changed,count=re.subn(r'(?m)^(pub fn ce_\w+\(.* -> Result<.*LaserError> \{)$',
                          r'\1\nreturn Ok(Default::default());', saved)
    assert count and count==len(re.findall(r'^pub fn ce_',saved,re.M))
    args=['-p','exact-core-engine','--lib','--','native::']
    try:
        bindings.write_text(changed)
        status,log=cargo('skip',*args)
        failed=re.findall(r'^test (native::.+) \.\.\. FAILED$',log,re.M)
        assert status and failed and 'test result: FAILED' in log
    finally:
        bindings.write_text(saved)
    return dict(command='cargo test --offline --locked '+' '.join(args),entries_skipped=count,
                exit=status,failed=failed)

def stale_child():
    path=src/'native.rs'
    saved=path.read_text()
    args=['-p','exact-core-engine','--lib','--','native::ce_removed_child']
    try:
        path.write_text(saved+'\n'+Path('oracle/adapter/stale.rs').read_text())
        status,log=cargo('stale',*args)
        assert not status and 'native::ce_removed_child ... ok' in log
    finally:
        path.write_text(saved)
    return dict(command='cargo test --offline --locked '+' '.join(args),exit=status)
