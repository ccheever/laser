import json, os, platform, re, shutil
from pathlib import Path
from prepare import work, tree, overlay

def stage():
    crate=overlay('integrated')
    dest=crate/'src'
    shutil.rmtree(dest)
    shutil.copytree('oracle/adapter',dest)
    native=(tree/'apple/auth/src/security.rs').read_text()
    bridge=dest/'security.rs'
    # Keep CF declarations, the ownership wrappers and private tests verbatim.
    bridge.write_text(native[:native.index('fn status(')]+bridge.read_text()+'\n'
                      +native[native.index('#[cfg(test)]\nmod tests'):])
    (crate/'build.rs').write_text('''fn main() {
    let dir=std::env::var("AA_LIB").unwrap();
    println!("cargo:rustc-link-search=native={dir}");
    println!("cargo:rerun-if-changed={dir}/libaa.a");
}
''')
    for root in ['apple/auth/tests','apple/account-origin/tests']:
        for p in (tree/root).rglob('*.rs'):
            assert (work/'integrated'/p.relative_to(tree)).read_bytes()==p.read_bytes()
    return crate

def binaries(run,crate):
    args=['cargo','test','--config','profile.dev.package."*".opt-level=0',
          '--config','profile.dev.debug=0','--locked','--offline',
          '-p','exact-apple-auth','-p','exact-apple-account-origin',
          '--no-run','--message-format=json-render-diagnostics']
    groups={}
    for line in run(*args,cwd=crate).splitlines():
        if not line.startswith('{'): continue
        data=json.loads(line)
        if data.get('executable') and data['profile']['test']:
            pkg=Path(data['manifest_path']).parent
            groups.setdefault(pkg,{})[data['target']['name']]=Path(data['executable'])
    assert {p.name for p in groups}=={'auth','account-origin'}
    return groups

def integrate(run,report):
    crate=stage()
    info=report['rung3']
    groups=binaries(run,crate)
    mac=platform.system()=='Darwin'
    if mac:
        tools=work/'swift'
        tools.mkdir(exist_ok=True)
        os.environ['AA_XCRUN']=shutil.which('xcrun')
        shutil.copy('oracle/limit_swift.py',tools/'xcrun')
        os.environ['PATH']=str(tools)+os.pathsep+os.environ['PATH']
    else:
        info['not_run']=['Swift hosts and Security framework (macOS)']
    for package,bins in sorted(groups.items(),reverse=True):
        package_info=info[package.name]={}
        for target,exe in sorted(bins.items(),key=lambda pair:pair[0]=='host'):
            args=['--test-threads=1']
            if mac: args.append('--include-ignored')
            output=run(exe,*args,cwd=package)
            (work/(package.name+'-'+target+'.log')).write_text(output)
            tests=re.findall(r'^test (\S+) \.\.\. ok$',output,re.M)
            assert len(tests)==int(re.search(r'test result: ok\. (\d+) passed',output)[1]),output[-1500:]
            package_info[target]=dict(passed=len(tests),cases=tests)
            print(package.name,target,len(tests),'passed',flush=True)
        assert any(v['passed'] for v in package_info.values())
    if mac: os.environ['PATH']=os.environ['PATH'].split(os.pathsep,1)[1]
    bypass(run,info,crate,mac)
    exports=set(report['rung1']['exports'])
    skipped=set(info['bypass_rejected'])
    if not mac:
        # The recording framework still exercises the Security K on Linux.
        exports-={'aa_security','aa_sec_step','aa_sec_success'}
    assert exports<=skipped, ('unexercised adapter exports',exports-skipped)

def bypass(run,info,crate,mac):
    # Isolate a skipped binding in a second scratch binary. No skipped
    # Security operation may be directed at a real Keychain.
    checks={
        'aa_window':('0','keychain','items_are_scoped'),
        'aa_answer':('-2','sheet','a_closed_sheet'),
        'aa_sheet':('-1','sheet','the_c_entry'),
        'aa_workspace':('0','sheet','a_callback_or_url'),
        'aa_read':('22','keychain','only_item_not_found'),
        'aa_refusal':('25','keychain','only_item_not_found'),
        'aa_namespace':('26','keychain','items_are_scoped'),
        'aa_text_room':('0','keychain','items_are_scoped'),
        'aa_text':('0','keychain','every_handle_for_an_app'),
        'aa_record_step':('21','keychain','values_round_trip'),
        'aa_same':('false','keychain','a_failed_write'),
        'aa_hold':('101','keychain','a_failed_write'),
        'aa_deadline':('1000000000','keychain','the_lease_excludes_another_handle'),
        'sec_name':('1','keychain','a_flight_excludes_another_handle'),
        'aa_probe':('1','keychain','a_lease_refused_before_first_unlock'),
        'aa_protection':('0','keychain','the_lease_asks_to_be_readable'),
    }
    if mac:
        checks['aa_sec_step']=('99','exact_apple_auth','an_update_keeps')
        checks['aa_security']=('0','exact_apple_auth','an_update_keeps')
        checks['aa_sec_success']=('false','exact_apple_auth','an_update_keeps')
    # Keep the negative suite in lockstep with every runtime import.
    files=Path('oracle/adapter').glob('*.rs')
    used=set()
    for src in files:
        if not mac and src.name=='security.rs': continue
        used.update(re.findall(r'(?:ffi|k)::((?:aa_|sec_)\w+)\(',src.read_text()))
    assert used==set(checks),('missing or stale bypass',used.symmetric_difference(checks))
    binding=Path(os.environ['AA_BINDING'])
    raw=binding.read_text()
    for key,(bad,_,_) in checks.items():
        start=raw.index('{',raw.index('pub fn '+key+'('))+1
        raw=raw[:start]+f'\nif std::env::var_os("SKIP_{key}").is_some() {{return Ok({bad});}}\n'+raw[start:]
    changed=work/'skipped.rs'
    changed.write_text(raw)
    os.environ['AA_BINDING']=str(changed)
    try:
        bins=binaries(run,crate)[crate]
        refused=info['bypass_rejected']=[]
        for key,(_,suite,case) in checks.items():
            output=run('env','SKIP_'+key+'=1',bins[suite],case,cwd=crate,negative=True)
            assert 'test result: FAILED' in output and '1 failed' in output,output[-700:]
            refused.append(key)
    finally:
        os.environ['AA_BINDING']=str(binding)
