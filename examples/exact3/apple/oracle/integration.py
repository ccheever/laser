"""Scratch Cargo integration and generated wire differential."""
from pathlib import Path
import json,os,re,shutil,subprocess
import fields

def generated(root,tree,work,run,record,data):
    assert fields.constants(tree)==(root/'diagnostic_fields.lsrk').read_text()
    examples=tree/'apple/examples'
    for row in map(json.loads,data.splitlines()):
        if row[0]=='admit' and row[4] in (0,9):
            (examples/('page.bin' if row[4]==0 else 'seek.bin')).write_bytes(bytes(row[1]))
    driver=examples/'apple_generate.rs'
    modules=[('apple_k',work/'abi/apple.rs'),('apple_admit_k',work/'admitabi/admit.rs'),
             ('apple_wire',root/'oracle/adapter/admit.rs')]
    driver.write_text(''.join(f'#[allow(dead_code, unused_imports)] #[path="{p}"] mod {n};\n'
                          for n,p in modules)+(root/'oracle/generate.rs').read_text())
    try:
        run(['cargo','rustc','--offline','--locked','-p','exact-apple-session','--example','apple_generate',
             '--','-Copt-level=3','-Lnative='+str(work)],tree,rung=2)
        result=json.loads(run([Path(os.environ['CARGO_TARGET_DIR'])/'debug/examples/apple_generate'],work,rung=2))
        assert sum(result[key] for key in ('accepted','missing_seek','refused'))>=1_000_000
        record['wire_generated']=result
        print(result,flush=True)
    finally:
        driver.unlink()

def tests(tree,work,run,record,label):
    result=run(['cargo','test','--offline','--locked','--no-fail-fast','-p','exact-apple-session',
                '-p','exact-apple-origin'],tree,fail=None,rung=3)
    (work/(label+'.log')).write_text(result)
    report={'suites':{},'failures':[],'diagnostics':[]}
    for line in result.splitlines():
        if line.startswith('     Running '):
            target='origin' if 'exact-apple-origin' in line or 'exact_apple_origin-' in line else 'session'
            key=target+'/'+line.split(' (')[0].split()[-1]
        if line.startswith('   Doc-tests '):
            key=line.split()[-1].split('_')[-1]+'/doctests'
        if line.startswith('test result:'):
            fields=re.search(r'(\d+) passed; (\d+) failed; (\d+) ignored',line)
            report['suites'][key]=dict(zip(['passed','failed','ignored'],map(int,fields.groups())))
        if line.startswith('test ') and line.endswith(' ... FAILED'):
            report['failures'].append(line.split()[1])
        if 'Swift has ' in line or 'contains process state:' in line:
            report['diagnostics'].append(line.replace(str(tree)+'/',''))
    for target in ('origin','session'):
        report[target]={k:sum(s[k] for name,s in report['suites'].items() if name.startswith(target+'/'))
                        for k in ('passed','failed','ignored')}
    report['exit']=record['commands'][-1]['exit']
    record[label]=report
    print(label,report['session'],report['origin'],report['failures'],flush=True)
    if report['exit']:
        print('\n'.join(report['diagnostics']) or result[-2500:])
    return all(report[t]['passed'] for t in ('origin','session')) and report['exit']==0

# Give the harness a way to remove each ABI call independently. Include
# completed calls in the observation so that release and no-op commands
# (whose visible flags may already be set) can also be audited.
entries=['apple_registry_read','apple_registry_write','apple_registry_hook','apple_accessibility','apple_revision_header','apple_revision_rows',
         'apple_revision_release','apple_revision_loan','apple_links_create','apple_links_transfer',
         'apple_links_select','apple_links_grid','apple_links_configure',
         'apple_links_session','apple_links_origin','apple_links_diagnostic',
         'apple_links_install','apple_links_scan','apple_admit','apple_rejection',
         'apple_cursor_request','apple_cursor_since','visit','finish','epoch','incarnation']

def instrument(work):
    seen=set()
    for source in [work/'abi/apple.rs',work/'namesabi/names.rs',work/'admitabi/admit.rs']:
        lines=[]
        current=None
        for line in source.read_text().splitlines():
            m=re.match(r'\s*pub fn (?:r#)?(\w+)\(.*-> Result<.*\{',line)
            if m and m[1] in entries:
                current=m[1]
                lines.append(line)
                lines.append(f'if std::env::var("APPLE_BYPASS").as_deref()==Ok("{current}") {{return Ok(Default::default())}}')
                continue
            if current and line.lstrip().startswith('Ok('):
                lines.append(f'if std::env::var_os("APPLE_TRACE").is_some() {{eprintln!("K:{current}");}}')
                # Perturb a successful return at the boundary, independently
                # of skipping it. For the discard control, forward the original
                # value (checked against stock) after computing the wrong one.
                seen.add(current)
                original=line.strip()[3:-1]
                assert original in ('out_ret','value','pair as u32'),original
                lines.append(f'if std::env::var("APPLE_ALTER").as_deref()==Ok("{current}") {{')
                lines.append(f'eprintln!("Alter:{current}");')
                lines.append(f'let original={original};')
                lines.append(f'let discard=std::env::var("APPLE_DISCARD").as_deref()==Ok("{current}");')
                if current in ('apple_revision_loan','apple_registry_write'):
                    buf='loan' if current=='apple_revision_loan' else 'fields'
                    lines.append(f'let saved={buf}.to_vec(); {buf}.fill(0);')
                    lines.append(f'if discard {{ {buf}.copy_from_slice(&saved); }}')
                    lines.append('return Ok(original);')
                else:
                    lines.append('let altered=Default::default();')
                    lines.append('return Ok(if discard {original} else {altered});')
                lines.append('}')
                current=None
            lines.append(line)
        source.write_text('\n'.join(lines)+'\n')

    assert seen==set(entries),set(entries)-seen

def audit(tree,work,run,record,data):
    run(['cargo','build','--offline','--locked','-p','exact-apple-session','--example','apple_vectors'],tree,rung=2)
    binary=Path(os.environ['CARGO_TARGET_DIR'])/'debug/examples/apple_vectors'
    def observe(skip='',alter='',discard=''):
        p=subprocess.run([binary],cwd=work,env=dict(os.environ,APPLE_TRACE='1',APPLE_BYPASS=skip,
                         APPLE_ALTER=alter,APPLE_DISCARD=discard),capture_output=True,text=True,timeout=120)
        calls=re.findall(r'^K:(\w+)$',p.stderr,re.M)
        effects=re.findall(r'^Effect:(\w+)$',p.stderr,re.M)
        if alter: assert alter in calls and 'Alter:'+alter in p.stderr,alter
        if (discard or not (skip or alter)) and p.returncode:
            raise RuntimeError(p.stderr[-1500:])
        return p.returncode,p.stdout,calls,effects
    status,observed,calls,effects=observe()
    assert status==0 and data==observed, 'adapted example differs from stock'
    assert 'drop_revision' in effects and 'set_row_pairs' in effects,effects
    record['adapter_calls']={key:calls.count(key) for key in entries}
    record['host_effects']={key:effects.count(key) for key in sorted(set(effects))}
    record['bypass']={}
    record['result_controls']={}
    def difference(observation):
        code,answers,trace,ops=observation
        if code: return 'exit'
        if answers!=data: return 'vectors'
        if effects!=ops: return 'host effects'
        return None
    for key in entries:
        assert key in calls, key
        missing=observe(skip=key)
        assert key not in missing[2] and difference(missing),key
        record['bypass'][key]=difference(missing)
        changed=observe(alter=key)
        assert difference(changed),key+' ignored the changed result'
        discarded=observe(alter=key,discard=key)
        assert discarded==(status,observed,calls,effects),key+' did not restore stock'
        record['result_controls'][key]=dict(altered=difference(changed),discard_refused=(
            changed[0]!=discarded[0] or changed[1]!=discarded[1] or changed[3]!=discarded[3]))
        assert record['result_controls'][key]['discard_refused']
    record['commands'].append({'rung':2,'command':'APPLE_TRACE=1 APPLE_BYPASS|APPLE_ALTER|APPLE_ALTER+APPLE_DISCARD=<each> $CARGO_TARGET_DIR/debug/examples/apple_vectors',
        'stock_rows_matched':len(data.splitlines()),'bypasses_refused':len(record['bypass']),
        'discarded_answers_refused':len(record['result_controls'])})
    print('Adapter',record['bypass'],'result controls',len(record['result_controls']),flush=True)
