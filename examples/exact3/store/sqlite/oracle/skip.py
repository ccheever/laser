# Fault only the scratch bindings, after all ordinary tests and timings.
# One fresh process per fault. Record the first real caller of each entry.
binding_rs = binding/'lib.rs'
plain = binding_rs.read_text()
def instrument(match):
    name = match[1]
    return match[0] + f'''
    static SKIP: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if *SKIP.get_or_init(|| {{
        println!("entered {name} {{}}", std::thread::current().name().unwrap_or(""));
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
    assert raw_names(output)==evidence['raw_names']
    assert all(f'test {case} ...' in output for case in cases)
    for name, case in re.findall(r'entered (\w+) ([^\n]*)',output):
        witnesses.setdefault(name,(binary,['--exact',case] if test else []))
# Change an actual successful result *after* the call. ContractViolation
# cannot satisfy this probe. A discarded return won't change the test.
def corrupt(match):
    name,ty=match[1],match[2]
    replacement='!out_ret' if ty=='bool' else 'if out_ret == 0 { 1 } else { 0 }'
    # A probe must terminate even when the real result drives a loop.
    swap = {
        'sq_kind': (0,2), 'sq_delete': (0,3),
        'sq_gather': (0,6), 'sq_visit': (0,6), 'sq_transaction': (0,99),
        'sq_connect': (0,6), 'sq_open': (0,99), 'sq_destroy': (0,99),
        'sq_credit': (0,2), 'sq_create': (0,99), 'sq_write': (0,11),
        'sq_file': (0,3), 'sq_close': (4,3), 'sq_scan_sql': (16,17),
        'sq_notice': (1,2), 'sq_read_epoch': (0,2), 'sq_bounds': (1,2),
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
# Exercise identical probes in the stock and adapted private modules.
def raw_names(log):
    statuses = re.findall(r'raw_names=(outer,inner,valid|unsupported)',log)
    assert len(statuses)==1, statuses
    return statuses[0]

native=src/'native.rs'
stock=ref/'store/sqlite/src/native.rs'
observations=(here/'oracle/observations.rs').read_text()
original=native.read_text()
reference=stock.read_text()
try:
    stock.write_text(reference+'\n'+observations)
    native.write_text(original+'\n'+observations)
    args=['--release','-p','exact-store-sqlite','--lib','runtime_observations::','--','--show-output']
    log=run('cargo','test','--offline','--locked',*args,cwd=ref)
    (s/'observations-rust.log').write_text(log)
    cases=re.findall(r'^test (\S+) \.\.\. ok$',log,re.M)
    assert cases
    evidence['raw_names']=raw_names(log)
    evidence['observations']=[c for c in cases if not (c.endswith('::raw_directory_names') and evidence['raw_names']=='unsupported')]
    binding_rs.write_text(re.sub(pattern, instrument, re.sub(body_pattern,corrupt,plain)))
    witness('test','--lib','--no-run')
    assert required and set(witnesses)>=required, sorted(required-witnesses.keys())
    # A failed open also emits a stage label from Lease::drop. Fault a
    # caller with no live lease so a second panic cannot abort the test
    # process. A nonzero truncation must fail on the diagnostic itself.
    message_case=next(c for c in cases if c.endswith('::publication_failure_text'))
    witnesses['sq_notice']=(witnesses['sq_notice'][0],['--exact',message_case])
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
        if who: rejected[name]=who
        else: print('no result witness',name,flush=True)
    assert rejected.keys()==required, sorted(required-rejected.keys())
    evidence['runtime_result_changes_rejected']=rejected
finally:
    binding_rs.write_text(plain)
    native.write_text(original)
    stock.write_text(reference)
