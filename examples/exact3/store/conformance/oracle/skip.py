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
    for name, case in re.findall(r'entered (\w+) ([^\n]*)',output):
        witnesses.setdefault(name,(binary,['--exact',case] if test else []))
try:
    binding_rs.write_text(re.sub(pattern, instrument, plain))
    witness('test','--lib','--no-run')
    if crate=='conformance':
        witness('build','--example','defects')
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
finally:
    binding_rs.write_text(plain)
