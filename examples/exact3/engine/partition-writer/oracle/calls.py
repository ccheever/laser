"""Measure calls in the adapter and challenge their consumers in real Cargo tests."""
import json, os, re, shutil, subprocess
from pathlib import Path as P

def entries():
    names=set(re.findall(r'ffi::(pw_\w+)\(', '\n'.join(
        p.read_text() for p in P('oracle/adapter').rglob('*.rs'))))
    expected=set(P('oracle/entries').read_text().split())
    assert names==expected, sorted(names^expected)
    return names

def instrument(base):
    hits=base/'hits'
    if hits.exists():shutil.rmtree(hits)
    hits.mkdir()
    abi=base/'abi'
    src=(abi/'writer.rs').read_text()
    names=set()
    def probe(m):
        start,name,args,kind,body=m.groups()
        names.add(name)
        params=[s.split(': ')[0] for s in args.split(', ') if s]
        modified=[s.split(': ')[0] for s in args.split(', ') if '&mut' in s]
        def snapshot(fields):
            return 'format!("['+','.join(['{:?}']*len(fields))+']"'+''.join(', '+p for p in fields)+')'
        assert 'unsafe { laser_'+name+'(' in body
        # The first completed call is the isolated control. A fresh process
        # chooses one entry. All other calls go through unchanged.
        outputs=['out_ret']+modified
        read='out_ret = values.next().unwrap().parse().unwrap();'
        for var in modified:
            read+=f' for v in {var}.iter_mut() {{ *v = values.next().unwrap().parse().unwrap(); }}'
        damage='out_ret = !out_ret;' if kind=='bool' else 'out_ret ^= 1;'
        damage={
            'pw_launch':'s[8]=0;',
            'pw_pages':'s[0]^=1;',
            'pw_ack':'x[13]^=1;',
            'pw_slot':'q[6]=0;',
            'pw_next':'out_ret=6;',
            'pw_finish':'s[8]=0;',
            'pw_opened':'s[2]=0;',
            'pw_online':'q[12]=0;',
            'pw_device':'out_ret=5;',
            'pw_device_schema':'out_ret=0;',
            'pw_admit':'out_ret=6;',
            'pw_after':'out_ret=u32::MAX;',
            'pw_cancel':'out_ret=0;',
            'pw_checked':'out_ret=29;',
            'pw_feed':'state[0]^=1; out_ret^=1;',
            'pw_reopen':'s[9]^=1;',
            'pw_run':'out_ret=7;',
            'pw_wait':'out_ret=0;',
            'pw_release':'out_ret=2;',
            'pw_handoff':'out_ret=1;',
        }.get(name,damage)
        restore='''                    let saved = std::fs::read_to_string(file).unwrap();
                    let (key,answer) = saved.split_once('\\n').unwrap();
                    assert_eq!(input,key,"unstable control input");
                    let mut values=answer.split_whitespace();
                    '''+read+'''
                    assert!(values.next().is_none());
'''
        return start+'''
    static SEEN: std::sync::Once = std::sync::Once::new();
    let pw_before = if SEEN.is_completed() {None} else {Some('''+snapshot(params)+''')};
    if pw_before.is_some() && std::env::var("PW_SKIP").as_deref()==Ok("'''+name+'''") {
        let input=pw_before.unwrap();
        let file=std::env::var("PW_OVERRIDE").unwrap();
        let out_ret: '''+kind+''';
        '''+restore+'''
        SEEN.call_once(|| {});
        return Ok(out_ret);
    }
'''+body+'''
    if let Some(input) = pw_before {
        SEEN.call_once(|| {
            let dir=std::path::PathBuf::from(std::env::var_os("PW_HITS").unwrap());
            let path=dir.join(format!("{}-''' +name+'''", std::process::id()));
            let output='''+snapshot(outputs)+''';
            std::fs::write(&path, format!("[{},{}]", input, output)).unwrap();
            if std::env::var("PW_CHANGE").as_deref()==Ok("'''+name+'''") {
                '''+damage+'''
                std::fs::write(dir.join("changed"), '''+snapshot(outputs)+''').unwrap();
                if let Ok(file) = std::env::var("PW_OVERRIDE") {
                    '''+restore+'''
                }
            }
        });
    }
    Ok(out_ret)'''
    src=re.sub(r'(pub fn (pw_\w+)\(([^)]*)\) -> Result<(\w+), LaserError> \{)([^}]*?\{[^\n]*?\n    LaserError::from_status\(st\)\?;)\n    Ok\(out_ret\)',probe,src)
    assert entries()<=names,sorted(entries()-names)
    (abi/'observed.rs').write_text(src)
    return hits

def observed(directory):
    return {p.name.split('-',1)[1]:p for p in sorted(directory.rglob("*-pw_*"))}

def consumers():
    rows=[line.split() for line in P('oracle/consumers.tsv').read_text().splitlines()]
    names=dict(rows)
    assert len(names)==len(rows) and names.keys()==entries(),names.keys()^entries()
    return names

def programs(commands,stock):
    """Build the same extra probes alongside the untouched Cargo tests on both sides."""
    from stock import crate,overlay
    originals={}
    try:
        for unit,probe in [('lib','guard'),('lib','consumers'),('worker','worker_probe')]:
            path=crate/'src'/(unit+'.rs')
            extra=P('oracle')/(probe+'.rs')
            originals.setdefault(path,path.read_text())
            with path.open('a') as f:f.write('\n'+extra.read_text())
        # Paired observers at the consumers, after the calling adapter
        # has chosen its grant, live bit and arguments for the host.
        def edit(unit,old,new):
            path=crate/'src'/(unit+'.rs')
            text=path.read_text()
            originals.setdefault(path,text)
            assert text.count(old)==1,(unit,old)
            path.write_text(text.replace(old,new))
        edit('served','source_grant_for(self.source, grant)',
             'source_grant_for(self.source, { if std::env::var_os("PW_PUBLIC").is_some() { assert_eq!(grant, 1); } grant })')
        edit('paged/load',') -> Result<Advance, PageRefusal> {',''') -> Result<Advance, PageRefusal> {
            if std::env::var_os("PW_PAGE").is_some() { assert_eq!(live, saved.is_some()); }
        ''')
        edit('paged','mod serve;','mod serve;\n#[cfg(test)] pub(crate) use serve::check_consumer;')
        serve=(crate/'src/paged/serve.rs').read_text()
        constructor=re.search(r'run.serve\(launched.map\(\|writer\| (PagedServe \{.*?\})\)\);',serve,re.S)[1]
        edit('paged/serve',serve,serve+P('oracle/page_probe.rs').read_text().replace('PW_CONSTRUCTOR',constructor))
        edit('worker','let _ = thread.join();','''let _ = thread.join();
                #[cfg(test)]
                pw_consumer::JOINS.fetch_add(1, Ordering::SeqCst);''')
        duration='REST' if stock else 'Duration::from_millis(ffi::pw_rest().unwrap())'
        edit('worker',duration+',', '''{
            let d='''+duration+''';
            if std::env::var_os("PW_TRANSFER").is_some() { assert_eq!(d, Duration::from_millis(50)); }
            d
        },''')
        edit('worker','resting)' if stock else 'resting,','''|s| {
            let park=resting(s);
            if std::env::var_os("PW_TRANSFER").is_some() { assert!(!park); }
            park
        }''' + (')' if stock else ','))
        result=[]
        for what in ['test --lib --no-run','build --example device_worker']:
            cmd='cargo '+what+' --locked --offline -p exact-partition-writer --message-format=json'
            commands.append(cmd+(' (stock consumers)' if stock else ' (K consumers)'))
            p=subprocess.run(cmd.split(),cwd=overlay,stdout=subprocess.PIPE,text=True)
            data=[json.loads(line) for line in p.stdout.splitlines()]
            if p.returncode:
                raise RuntimeError([e['message']['rendered'] for e in data if e['reason']=='compiler-message'])
            binary,=[P(e['executable']) for e in data if e.get('executable')]
            result.append(binary)
        return result
    finally:
        for path,original in originals.items():path.write_text(original)

def exercise(binaries,case,folder,**options):
    from stock import crate
    if folder.exists():shutil.rmtree(folder)
    folder.mkdir(parents=True)
    lib,example=binaries
    device=case=='device_worker'
    cmd=[example,folder/'notes'] if device else [lib,'--exact',case]
    env=dict(os.environ,PW_HITS=str(folder),PW_GUARD=str(folder/'answers'),TMPDIR=str(folder),**options)
    if case=='pw_public_consumers':env['PW_PUBLIC']='1'
    if case=='pw_page_consumer':env['PW_PAGE']='1'
    if case=='worker::pw_consumer::transfer':env['PW_TRANSFER']='1'
    with (folder/'log').open('w') as stream:
        status=subprocess.call(cmd,cwd=crate,env=env,stdout=stream,stderr=subprocess.STDOUT,timeout=240)
    output=(folder/'log').read_text()
    if device:
        assert status==0 or (status==101 and 'panicked at' in output),output[-1000:]
    elif status==0:
        assert 'test result: ok. 1 passed; 0 failed;' in output,output[-1000:]
    else:
        assert status==101 and 'test result: FAILED. 0 passed; 1 failed;' in output,output[-1000:]
        assert 'unstable control input' not in output and 'observed.rs:' not in output,output[-1000:]
    return status==0

def stock_controls(base,commands):
    bins=programs(commands,True)
    cases=sorted(set(consumers().values()))
    for case in cases:
        assert exercise(bins,case,base/'control'/'stock'/case),case
    commands.append('stock consumers from oracle/consumers.tsv (--exact or example)')
    return cases

class Bypass(AssertionError):
    pass

def require_dependency(name,passed):
    # Independent of the trace. An adapter that ignores the changed K
    # result still passes the stock test, which must fail this gate.
    if passed:
        raise Bypass(f'{name}: consumer still passed after K result changed')

def freeze(path,answer):
    before,after=json.loads(path.read_text())
    values=[]
    for field in after:
        values.extend(field if isinstance(field,list) else [field])
    answer.write_text('['+','.join(map(json.dumps,before))+']'+'\n'+' '.join(json.dumps(x) for x in values))

def challenge(base,bins,name,case):
    root=base/'control'/name
    normal=root/'baseline'
    assert exercise(bins,case,normal),name
    hit=observed(normal)[name]
    if case=='pw_guard_probe':
        assert (normal/'answers').read_bytes()==(base/'control'/'stock'/case/'answers').read_bytes()
    answer=root/'answer'
    freeze(hit,answer)
    changed=root/'changed'
    passed=exercise(bins,case,changed,PW_CHANGE=name)
    assert observed(changed)[name].read_bytes()==hit.read_bytes(),name
    assert json.loads((changed/'changed').read_text())!=json.loads(hit.read_text())[1],name
    require_dependency(name,passed)
    for mode in ('skip','override'):
        # Substitute the known-good reply and every writable buffer on the
        # exact input. The override runs K first and leaves its hit intact.
        options=dict(PW_CHANGE=name,PW_OVERRIDE=str(answer))
        if mode=='skip':options['PW_SKIP']=name
        passed=exercise(bins,case,root/mode,**options)
        assert passed,(name,mode)
        if mode=='override':
            assert observed(root/mode)[name].read_bytes()==hit.read_bytes(),name
            assert (root/mode/'changed').read_bytes()==(changed/'changed').read_bytes(),name
        else:
            assert name not in observed(root/mode),name
        try:
            require_dependency(name,passed)
        except Bypass:
            continue
        raise AssertionError(f'undetected {mode} at {name}')

def rust_answer_seed(base,commands):
    # Recompile the adapter with the real ABI call retained, but discard
    # its result and count the occupied Rust payloads instead. The stock
    # expectation must still pass even when K reports the wrong count.
    from stock import crate
    path=crate/'src/lib.rs'
    original=path.read_text()
    call='ffi::pw_count(&self.state).unwrap() as usize'
    assert original.count(call)==1
    try:
        path.write_text(original.replace(call,'''let _ = ffi::pw_count(&self.state).unwrap();
        self.work.iter().flatten().count()'''))
        bins=programs(commands,False)
        try:
            challenge(base/'rust-answer',bins,'pw_count',consumers()['pw_count'])
        except Bypass as error:
            root=base/'rust-answer/control/pw_count'
            assert observed(root/'changed')['pw_count'].read_bytes()==observed(root/'baseline')['pw_count'].read_bytes()
            print('rejected Rust answer:',error,flush=True)
            return str(error)
        raise AssertionError('Rust answer in Writer::unanswered escaped detection')
    finally:
        path.write_text(original)

def verify(base,commands):
    paths=observed(base/'hits')
    assert set(paths)==entries(), sorted(set(paths)^entries())
    bins=programs(commands,False)
    checked=[]
    for name,case in sorted(consumers().items()):
        print('consumer',name,case,flush=True)
        challenge(base,bins,name,case)
        checked.append(name)
    commands.append('oracle/consumers.tsv programs x baseline, changed, skip, override')
    return dict(observed=sorted(paths),consumers=consumers(),rust_answer_refused=rust_answer_seed(base,commands),
                changed_refused=len(checked),
                early_returns_refused=len(checked),overrides_refused=len(checked))
