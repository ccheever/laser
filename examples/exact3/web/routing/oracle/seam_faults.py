"""Prove that changing each new answer *after* K returns breaks comparison."""

import os, re

ENTRIES = ['web_routing_'+suffix for suffix in ('url','record','list','resolve')]

def replace_answers(w,run,stage):
    code=(w/'fault.rs').read_text()
    checks=sorted(set(re.findall(r'check!\("([a-z_]+)"',(w/'generated.rs').read_text())))
    exported={'web_'+key for key in checks}
    assert set(ENTRIES)<=exported
    for name in sorted(exported):
        start=code.index('pub fn '+name+'(')
        pos=code.index('LaserError::from_status(st)?;',start)+len('LaserError::from_status(st)?;')
        assert start<code.index('let st = unsafe { laser_'+name+'(',start)<pos<code.index('\n}',start)
        code=code[:pos]+f'\n    if crate::skip("discard_{name}") {{ return Ok(Default::default()); }}'+code[pos:]
        if name not in ENTRIES:continue
        out='result' if name.endswith('resolve') else 'dst'
        code=code[:pos]+f'''
    if out_ret>0 && crate::skip("replace_{name}") {{ {out}[0]^=1; }}'''+code[pos:]
    path=w/'replaced.rs'
    path.write_text(code)
    run('rustc','--edition=2021','-O',w/'generated.rs','@'+str(w/'args'),'-L',w,'-lstatic=webrouting','-o',w/'replaced',
        env=dict(os.environ,BINDINGS=str(path)))
    rejected=[]
    for name in ENTRIES:
        output=run(w/'replaced','replace_'+name,fail=True)
        assert 'mismatch '+name[4:]+' ' in output,output[:400]
        rejected.append(name)
    stage['replaced_answers_detected']=rejected

    discarded=[]
    for name in sorted(exported):
        output=run(w/'replaced','discard_'+name,fail=True)
        assert 'mismatch '+name[4:]+' ' in output,(name,output[:400])
        discarded.append(name)
    stage['discarded_returns_detected']=discarded
