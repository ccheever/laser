"""Exercise the lead's native record provider across K module boundaries."""
import json
from pathlib import Path
import subprocess
import sys


def check(work,core,laser):
    target=work/'contracts'
    target.mkdir()
    sys.path.insert(0,str(core/'oracle'))
    from imports import provider
    (target/'fields.lsrk').write_text(provider(['GcTick','GcPlayer','GcInsets']))
    numbers=Path('numbers.lsrk').read_text()
    offset=numbers.index('@export_abi\npub fn gc_integration_cmp_tick')
    (target/'numbers.lsrk').write_text('from "fields.lsrk" import GcTick, GcPlayer\n'+numbers[offset:])
    src=Path('oracle/fields_test.lsrk').read_text()
    (target/'app.lsrk').write_text(src)
    def run(*args):
        return json.loads(subprocess.check_output([laser,*args,'--json'],cwd=target))
    result=run('test','app.lsrk')
    assert result['ok'] and result['test_report_version']==2
    assert [e['status'] for e in result['entries']]==['complete'] and result['passed']==1
    proof={}
    for platform in ['native64','wasm32']:
        v=run('verify','app.lsrk','--lean','--target='+platform)
        assert v['ok'] and v['lean_certify_ok']
        proof[platform]=dict(approved=v['lean_approved_sites'],residual=v['lean_total_sites']-v['lean_approved_sites'])
    denied=[]
    for a,b,expected,actual in [('tick','player','GcTick','GcPlayer'),('player','tick','GcPlayer','GcTick'),
                                ('tick','safe','GcTick','GcInsets'),('player','safe','GcPlayer','GcInsets')]:
        (target/'invalid.lsrk').write_text(src.replace('a: '+a,'a: '+b))
        p=subprocess.run([laser,'check','invalid.lsrk'],cwd=target,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
        reason=f'expected `{expected}`, found `{actual}`'
        assert p.returncode==1 and 'LSR0105' in p.stdout and reason in p.stdout,p.stdout
        denied.append(reason)
    return dict(lean=proof,passed=result['passed'],refusals=denied,commands=['laser test app.lsrk --json',
        'laser verify app.lsrk --lean --target=TARGET --json','laser check invalid.lsrk'])


def altered_returns(work, flags):
    # A successful call followed by returning the old Rust answer also
    # bypasses K. Perturb only the selected entry's result in a probe ABI.
    import os
    import re
    source=(work/'abi/integration.rs').read_text()
    changes={
        'gc_integration_debug': 'out_ret=0;',
        'gc_entity_words':'out_ret.value^=1;',
        'gc_roll_key_words_u64':'out_ret.value^=1;',
        'gc_name_words':'out_ret.value^=1;',
        'gc_clock_draw':'out_ret.draw^=1;',
        'gc_lz_candidate':'out_ret=!out_ret;',
        'gc_section_append':'out_ret.length^=1;',
        'gc_delivery_loan':'out_ret=0;',
        'gc_data_encode': 'dst[0]^=1;',
        'gc_data_decode': 'out_ret.ty^=1;',
        'gc_data_shape': 'out_ret^=5;',
        'gc_integration_default': 'out_ret.value^=1;',
        'gc_integration_cmp': 'out_ret=0;',
    }
    observed=[]
    def fault(m):
        name=m[1]
        key=name if name in changes else name.rsplit('_',1)[0]
        if key not in changes:
            return m[0]
        observed.append(name)
        return m[0]+f'\n    if std::env::var("GC_ALTER").as_deref()==Ok("{name}") {{ {changes[key]} }}'
    body=re.sub(r'let st = unsafe \{ laser_(gc_\w+)\(.*?\) \};\s*LaserError::from_status\(st\)\?;',fault,source)
    (work/'altered.rs').write_text(body)
    env=dict(os.environ,GC_ROOT_ABI=str(work/'altered.rs'))
    subprocess.run([*flags,'-Lnative=.','omissions.rs','-o','alter'],cwd=work,env=env,check=True)
    subprocess.run(['./alter'],cwd=work,check=True)
    for name in observed:
        proc=subprocess.run(['./alter'],cwd=work,env=dict(os.environ,GC_ALTER=name),
                            stderr=subprocess.PIPE,text=True)
        assert proc.returncode!=0 and ('assertion' in proc.stderr or ('unexpected K compression status' in proc.stderr and name=='gc_delivery_loan') or ('Option::unwrap()' in proc.stderr and name=='gc_lz_candidate')), (name,proc.stderr)
    return observed


def finish(work,core,flags,prelude,laser,detail):
    import acceptance
    import fixtures
    source='\n'.join(fixtures.catalog(work,core,flags,prelude))
    detail['catalog']=acceptance.replay(work,laser,{'catalog.lsrk':source})['catalog.lsrk']
    # Check a named list substitution with identical arities.
    old='suite::games::second'
    assert source.count(old)==1
    if not acceptance.recorded(work,'catalog.lsrk') or json.loads(Path('oracle/manual.json').read_text())['catalog']!='second as strict':
        (work/'misbound.lsrk').write_text(source.replace(old,'suite::games::strict'))
        proc=subprocess.run([laser,'test','misbound.lsrk','--json'],cwd=work,stdout=subprocess.PIPE)
        report=json.loads(proc.stdout)
        assert proc.returncode==1 and report['failed'] and not report['entry_errors']
    detail['catalog']['refused']='second as strict'
    detail['catalog']['command']='laser test catalog.lsrk --json'
    detail['module']=check(work,core,laser)
    detail['rejected_altered_returns']=altered_returns(work,flags)
    assert sorted(detail['rejected_altered_returns'])==sorted(detail['rejected_skips'])
