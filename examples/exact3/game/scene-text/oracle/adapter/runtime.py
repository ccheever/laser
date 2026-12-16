"""Test missing calls and discarded answers independently in scratch bindings."""
from pathlib import Path
import re,subprocess

# Keep the ABI call and its successful Result. Change the answer after K
# returns. For the lexer use K's own stream for empty input, including a
# valid End row. For a full parse substitute a well-formed empty tape.
def substitution(name, body):
    if name=='st_directory':
        return 'if last!=2 || out_ret!=3 { return Ok(out_ret); } out_ret=2;'
    if name=='st_register':
        return 'if out_ret<0 { return Ok(out_ret); } out_ret=-1;'
    if name=='st_work':
        return 'if event!=3 { return Ok(out_ret); } work.probes=0; work.nodes=0; work.tokens=0; work.values=0; work.near=0; work.joined=0;'
    if name=='st_change':
        return 'if out_ret<=0 { return Ok(out_ret); } out_ret=0;'
    if name=='st_change_next':
        return 'if last!=2 || out_ret!=3 { return Ok(out_ret); } out_ret=6;'
    if name=='st_display':
        return 'if out_ret<=0 { return Ok(out_ret); } out_ret=0;'
    if name=='st_scan':
        return 'if compare || out_ret!=1 { return Ok(out_ret); } out_ret=6;'
    if name=='st_lex_page':
        return 'if out_ret<=17 { return Ok(out_ret); } out_ret=st_lex(&[],ignore_nul,unlimited,dst)?;'
    if name=='st_field_next':
        return 'if out_ret!=1 { return Ok(out_ret); } out_ret=0;'
    if name=='st_hints':
        return 'if out_ret<=0 { return Ok(out_ret); } out_ret=0;'
    if name=='st_fragments':
        return 'if out_ret<=0 { return Ok(out_ret); } out_ret=0;'
    if name=='st_describe':
        return 'if out_ret<=0 { return Ok(out_ret); } out_ret=0;'
    if name=='st_bind':
        return 'if errors.is_empty() || errors[0]!=0 { return Ok(out_ret); } errors[0]=2;'
    if name=='st_table':
        return 'if dst.is_empty() { return Ok(out_ret); } dst[0]^=1;'
    if name=='st_scene_keys':
        return 'if mode!=0 || decisions.is_empty() { return Ok(out_ret); } decisions[0]=0x100000000;'
    if name=='st_range':
        return 'if pair[0]==pair[1] { return Ok(out_ret); } pair[1]=pair[0];'
    if name=='st_order':
        return 'if order.len()<2 { return Ok(out_ret); } order.reverse();'
    if name=='st_lex':
        return 'if s.is_empty() || out_ret<0 { return Ok(out_ret); } out_ret=st_lex(&[],ignore_nul,unlimited,dst)?;'
    if name=='st_diagnostics':
        return 'if rows.is_empty() || out_ret<2 { return Ok(out_ret); } dst[..2].copy_from_slice(b"[]"); out_ret=2;'
    if name=='st_baked_fields':
        return 'if out_ret<9 { return Ok(out_ret); } dst[..9].copy_from_slice(br#""part":"""#); out_ret=9;'
    if name=='st_parse':
        return 'if single || out_ret!=0 || rows[0]<=3 { return Ok(out_ret); } rows[..3].copy_from_slice(&[3,0,0]);'
    # These adapters decode text whose exact spelling is not always
    # asserted by the stock suites. Supply one impossible UTF-8 byte.
    if name in ('gc_content_command_text','gc_content_extent_text','st_ambiguity',
                'st_canonical','st_key_fix','st_topic'):
        return 'if dst.is_empty() { return Ok(out_ret); } dst[0]=0xff; out_ret=1;'
    kind=re.search(r'-> Result<(\w+),',body)[1]
    if kind in ('GcContentCommand','GcContentExtent'):
        return 'out_ret.code ^= 1;'
    # Use terminal decisions for protocols so no new I/O is requested.
    replacement={
        'st_canonical_path':'-1', 'st_dev_select':'u32::MAX', 'st_search':'-1',
        'st_locate':'7', 'st_edit_next':'7', 'st_tuning':'0', 'st_visit':'0',
        'st_account':'0', 'st_offer_limit':'0', 'st_listed_path':'0x100000002',
        'st_files':'19', 'st_publish':'7', 'st_lease':'10', 'st_session':'6',
        'st_fit':'0', 'st_member':'u32::MAX', 'st_structure':'-1',
        'st_args':'2', 'st_header':'-2', 'st_payload':'-2', 'st_trim':'0',
        'st_span':'0', 'st_expand':'u32::MAX', 'st_cycles':'-2',
        'st_verb':'u32::MAX', 'st_command_split':'0',
    }.get(name,{'bool':'!out_ret','i64':'0','u32':'out_ret ^ 1','u64':'out_ret ^ 1'}[kind])
    return f'let changed={replacement}; if changed==out_ret {{ return Ok(out_ret); }} out_ret=changed;'


def instrument(out):
    path=out/'abi/st.rs'
    def insert(m):
        return m[0].replace('    let st = unsafe','''
    static BLOCK: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if *BLOCK.get_or_init(|| std::env::var("ST_SKIP").as_deref()==Ok("NAME")) {
        eprintln!("blocked NAME");
        return Err(LaserError::OverflowTrap);
    }
    let st = unsafe'''.replace('NAME',m[1])).replace('    Ok(out_ret)', '''
    std::thread_local! { static LOGGED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
    if !LOGGED.with(|v|v.replace(true)) { crate::record_call("NAME"); }
    static ALTER: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if *ALTER.get_or_init(|| std::env::var("ST_WRONG").as_deref()==Ok("NAME")) {
        SUBSTITUTE
        static MARK: std::sync::Once = std::sync::Once::new();
        MARK.call_once(|| eprintln!("changed NAME"));
    }
    Ok(out_ret)'''.replace('NAME',m[1]).replace('SUBSTITUTE',substitution(m[1],m[0])))
    body=re.sub(r'(?ms)^pub fn ((?:st_|gc_)[a-z0-9_]+)\(.*?^\}',insert,path.read_text())
    path.write_text(body+r'''
fn record_call(name:&str) {
    use std::io::Write;
    let Some(log)=std::env::var_os("ST_TRACE") else{return};
    let mut f=std::fs::OpenOptions::new().create(true).append(true).open(log).unwrap();
    let cmd=std::env::current_exe().unwrap();
    let key=format!("{}\t{}\t{}\n",cmd.display(),std::thread::current().name().unwrap_or(""),name);
    f.write_all(key.as_bytes()).unwrap();
}
''')

def calls(trace):
    return [x.split('\t') for x in trace.read_text().splitlines()]

def private_cases(tree, run):
    # Do not add cases to the stock suite. The extra module lives only
    # for this filtered Cargo invocation in a disposable tree.
    lib=tree/'game/scene-text/src/lib.rs'
    original=lib.read_bytes()
    try:
        lib.write_bytes(original+Path(__file__).with_name('private_cases.rs').read_bytes())
        log=run('cargo','test','--offline','--locked','-p','exact-game-scene-text',
                '--lib','adapter_private::','--','--test-threads=1',cwd=tree/'game')
    finally:
        lib.write_bytes(original)
    tests=sorted(re.findall(r'^test (adapter_private::\w+) \.\.\. ok$',log,re.M))
    assert tests and len(tests)==len(re.findall(r'#\[test\]',Path(__file__).with_name('private_cases.rs').read_text()))
    return tests

def bypass(trace,tree,out,env,extra_trace):
    candidates={}
    reached={}
    for exe,case,entry in calls(trace):
        suite=Path(exe).name.split('-')[0]
        reached.setdefault(suite,set()).add(case)
        if not case or case=='main' or 'seeded' in case: continue
        candidates.setdefault(entry,set()).add((exe,case))
    stock={entry for _,_,entry in calls(trace)}
    private={entry for _,_,entry in calls(extra_trace)}-stock
    supplemental={'st_is_ident','st_default','st_lex_page','st_quote'}
    for entry in supplemental:
        witnesses={(exe,case) for exe,case,e in calls(extra_trace)
                   if e==entry and case.startswith('adapter_private::')}
        assert witnesses,entry
        candidates[entry]=witnesses
    refused={}
    for entry,tests in sorted(candidates.items()):
        for exe,case in sorted(tests,key=lambda t:('work' in t[0] or 'linear' in t[0],len(t[1]),t[1])):
            result=subprocess.run([exe,'--exact',case],cwd=tree/'game/scene-text',
                env=dict(env,ST_SKIP=entry),stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
            if result.returncode!=0 and 'blocked '+entry in result.stdout:
                (out/(entry+'.refused')).write_text(result.stdout)
                refused[entry]=[Path(exe).name.split('-')[0],case]
                break
        assert entry in refused,entry
    required=set(Path(__file__).with_name('required.txt').read_text().split())
    observed=stock|private
    # A new call site needs both controls even if it goes unexercised.
    fragments=Path(__file__).parent
    required.update(name for f in fragments.glob('*.rs')
                    for name in re.findall(r'\bst_k::((?:st_|gc_)\w+)\s*\(',f.read_text()))
    assert required <= observed, ('missing runtime calls',sorted(required-observed))
    assert private<=supplemental,private
    assert observed == refused.keys(), ('entries without a failed bypass',sorted(observed-refused.keys()))
    # Run a separate crate consumer only after recording both untouched suites.
    extra=tree/'game/scene-text/tests/st_columns.rs'
    aux=out/'columns.trace'
    aux.unlink(missing_ok=True)
    command=['cargo','test','--offline','--locked','-p','exact-game-scene-text',
             '--test','st_columns','--','--test-threads=1']
    with extra.open('xb') as f:
        f.write(Path(__file__).with_name('baked_columns.rs').read_bytes())
    try:
        result=subprocess.run(command,cwd=tree/'game',env=dict(env,ST_TRACE=str(aux)),
            stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        (out/'columns.log').write_text(result.stdout)
        passed=sum(map(int,re.findall(r'test result: ok\. (\d+) passed; 0 failed;',result.stdout)))
        assert result.returncode==0 and passed==len(re.findall(r'#\[test\]',extra.read_text()))>0,result.stdout[-2000:]
    finally:
        extra.unlink()
    columns={(exe,case) for exe,case,entry in calls(aux) if entry=='st_table'}
    assert len(columns)==1
    for required_call in ('st_work','st_display'):
        assert columns=={(exe,case) for exe,case,entry in calls(aux) if entry==required_call}
    changed={}
    for entry,tests in sorted(candidates.items()):
        # Keep the audited lexer witness independent of incidental callers.
        # A passing result with the replacement is a discarded answer.
        if entry in ('st_table','st_work','st_display'): tests=columns
        if entry=='st_lex':
            tests={(exe,case) for exe,case in tests
                   if Path(exe).name.startswith('acceptance-') and case=='case_6_durations'}
            assert tests, 'missing lexer substitution witness'
        for exe,case in sorted(tests,key=lambda t:('work' in t[0] or 'linear' in t[0],len(t[1]),t[1])):
            result=subprocess.run([exe,'--exact',case],cwd=tree/'game/scene-text',
                env=dict(env,ST_WRONG=entry),stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,timeout=300)
            if result.returncode==101 and 'changed '+entry in result.stdout and '1 failed' in result.stdout:
                (out/(entry+'.changed')).write_text(result.stdout)
                changed[entry]=[Path(exe).name.split('-')[0],case]
                break
    assert observed == changed.keys(), ('answers without a failed substitution',sorted(observed-changed.keys()))
    return dict(control_counts=dict(entries=len(observed),blocked=len(refused),changed=len(changed)),
                private_entries=sorted(private),supplemental=dict(command=command,passed=passed),answers_changed=changed,reached={s:sorted(tests) for s,tests in sorted(reached.items())},bypass_refused=refused)

def isolate(trace,tree,out,run):
    """Attribute calls from anonymous workers and spawned CLI processes."""
    suites={'limits','linear','fuzz','publication','resident'}
    binaries={}
    named=set()
    for path,case,fn in calls(trace):
        suite=Path(path).name.split('-')[0]
        if suite in suites:
            binaries[suite]=path
            named.add((suite,case))
    isolated={}
    for suite,path in sorted(binaries.items()):
        names=run(path,'--list',cwd=tree/'game/scene-text')
        for line in names.splitlines():
            if not line.endswith(': test'): continue
            case=line.split(': test')[0]
            if (suite,case) in named or case=='resident_times': continue
            log=out/('worker-'+suite+'-'+case)
            result=run('env','ST_TRACE='+str(log),path,'--exact',case,cwd=tree/'game/scene-text')
            assert '1 passed' in result
            if log.is_file():
                isolated[suite+'/'+case]=sorted({r[2] for r in calls(log)})
    return isolated
