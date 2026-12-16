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
                current=None
            lines.append(line)
        source.write_text('\n'.join(lines)+'\n')

def audit(tree,work,run,record,data):
    run(['cargo','build','--offline','--locked','-p','exact-apple-session','--example','apple_vectors'],tree,rung=2)
    binary=Path(os.environ['CARGO_TARGET_DIR'])/'debug/examples/apple_vectors'
    def observe(skip):
        p=subprocess.run([binary],cwd=work,env=dict(os.environ,APPLE_TRACE='1',APPLE_BYPASS=skip),
                         capture_output=True,text=True,timeout=60)
        calls=re.findall(r'^K:(\w+)$',p.stderr,re.M)
        if not skip and p.returncode:
            raise RuntimeError(p.stderr[-1500:])
        return p.returncode,p.stdout,calls
    status,observed,calls=observe('')
    assert status==0 and data==observed, 'adapted example differs from stock'
    record['adapter_calls']={key:calls.count(key) for key in entries}
    record['bypass']={}
    for key in entries:
        assert key in calls, key
        code,answers,trace=observe(key)
        assert key not in trace
        assert code or answers!=data or calls!=trace
        record['bypass'][key]='exit' if code else 'vectors' if answers!=data else 'call trace'
    record['commands'].append({'rung':2,'command':'APPLE_TRACE=1 APPLE_BYPASS=<each> $CARGO_TARGET_DIR/debug/examples/apple_vectors',
        'stock_rows_matched':len(data.splitlines()),'bypasses_refused':len(record['bypass'])})
    print('Adapter',record['bypass'],flush=True)
