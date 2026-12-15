# Fault only the scratch bindings, after all ordinary tests and timings.
# One fresh process per fault. Record the first real caller of each entry.
binding_rs = binding/'lib.rs'
plain = binding_rs.read_text()
def instrument(match):
    name = match[1]
    return match[0] + f'''
    static SKIP: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if *SKIP.get_or_init(|| {{
        let thread=std::thread::current();
        if thread.name()!=Some("main") {{
            println!("entered {name} {{}}", thread.name().unwrap_or(""));
        }}
        std::env::var("SKIP_ENTRY").as_deref() == Ok("{name}")
    }}) {{
        eprintln!("bypassed {name}");
        return Err(LaserError::ContractViolation);
    }}
'''
pattern = r'(?m)^pub fn ((?:sq|sc)_\w+)\(.*\) -> Result<.*\{\n'
entries = sorted(set(re.findall(pattern, plain)))
# Internal K helpers also exported for direct differential tests.
internal = set(('sc_maintain sc_more sc_script sc_preview' if crate=='conformance'
                else 'sq_record sq_cell sq_wal_limit sq_admit sq_epoch sq_advance sq_first').split())
required = set(entries) - internal
witnesses = {}
def witness(mode, *args):
    log = run('cargo',mode,'--offline','--locked','--release','-p','exact-store-'+crate,
              '--message-format=json',*args,cwd=work)
    binary = next(o['executable'] for o in map(json.loads, log.splitlines()) if o.get('executable'))
    test = mode=='test'
    output = run(binary,*(['--nocapture','--test-threads=1'] if test else []),cwd=src.parent)
    for name, case in re.findall(r'entered (\w+) ([^\n]*)',output):
        witnesses.setdefault(name,(binary,['--exact',case] if test else []))
    return binary,output
# Change an actual successful result *after* the call. ContractViolation
# cannot satisfy this probe. A discarded return won't change the test.
def corrupt(match):
    name,ty=match[1],match[2]
    replacement='!out_ret' if ty=='bool' else 'if out_ret == 0 { 1 } else { 0 }'
    # A probe must terminate even when the real result drives a loop.
    swap = {
        'sc_reply': (0,3), 'sc_drive': (1,3), 'sc_request': (0,99),
        'sc_handover': (0,99), 'sc_finish': (0,99), 'sc_maintenance': (0,4),
        'sc_commit': (0,6),
    }
    if name in swap:
        a,b=swap[name]
        replacement=f'if out_ret == {b} {{ {a} }} else {{ {b} }}'
    return match[0].replace('    Ok(out_ret)', f'''
    static CHANGE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if *CHANGE.get_or_init(|| std::env::var("CHANGE_RESULT").as_deref() == Ok("{name}")) {{
        static REPORTED: std::sync::Once = std::sync::Once::new();
        REPORTED.call_once(|| eprintln!("changed result {name}"));
        return Ok({replacement});
    }}
    Ok(out_ret)''')
body_pattern = r'(?ms)^pub fn ((?:sq|sc)_\w+)\([^\n]*\) -> Result<(\w+), LaserError> \{.*?^\}'
assert {name for name,ty in re.findall(body_pattern,plain)}==set(entries)
def changed_case(name, binary, args):
    p = subprocess.run([binary,*args], cwd=src.parent, text=True, capture_output=True,
                       env={**os.environ,'CHANGE_RESULT':name},timeout=60)
    output = p.stdout+p.stderr
    if not p.returncode:
        return None
    assert 'ContractViolation' not in output and 'changed result '+name in output, (name,output[-1000:])
    if args and args[0]=='--exact':
        assert 'test result: FAILED' in output, (name,output[-1000:])
        return args[-1]
    if not args:
        return 'defects'
    # Find a single failing test and verify it again in isolation.
    for case in re.findall(r'^test (\S+) \.\.\. FAILED$',output,re.M):
        who=changed_case(name,binary,['--exact',case])
        if who: return who
    return None
try:
    binding_rs.write_text(re.sub(pattern, instrument, re.sub(body_pattern,corrupt,plain)))
    witness('test','--lib','--no-run')
    if crate=='conformance':
        example,baseline=witness('build','--example','defects')
        def transcript(text):
            return [line for line in text.splitlines() if line.startswith(('defect ','probe ','model '))]
        expected=transcript(baseline)
        assert [x for x in expected if x.startswith('probe ')]==evidence['probe_keys']
        assert [x for x in expected if not x.startswith('probe ')]==[x for x in answers if not x.startswith('defect invalid_')]
    assert required and set(witnesses)>=required, sorted(required-witnesses.keys())
    refused = {}
    for name in sorted(required):
        binary, args = witnesses[name]
        p = subprocess.run([binary,*args], cwd=src.parent, text=True, capture_output=True,
                           env={**os.environ,'SKIP_ENTRY':name})
        output = p.stdout+p.stderr
        assert p.returncode and 'bypassed '+name in output and 'ContractViolation' in output, (name,output[-1500:])
        refused[name] = args[-1] if args else 'defects'
    evidence['runtime_bypasses_rejected'] = refused
    rejected = {}
    for name in sorted(required):
        binary,args = witnesses[name]
        who=changed_case(name,binary,args)
        if not who and args:
            who=changed_case(name,binary,['--test-threads=1','--nocapture'])
        if not who:
            # Several callers return the correct error category even if
            # their diagnostic is truncated or the wrong missing key was read.
            p=subprocess.run([example],cwd=src.parent,text=True,capture_output=True,
                             env={**os.environ,'CHANGE_RESULT':name},timeout=60)
            if 'changed result '+name in p.stderr and not p.returncode and transcript(p.stdout)!=expected:
                who='defects transcript'
        if who: rejected[name]=who
        else: print('no result witness',name,flush=True)
    assert rejected.keys()==required, sorted(required-rejected.keys())
    evidence['runtime_result_changes_rejected']=rejected
finally:
    binding_rs.write_text(plain)
