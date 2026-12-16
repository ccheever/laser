"""Exercise the published units loader on the planning calls in hourly_prune."""
import hashlib, json, os, re, shutil, subprocess, sys
from pathlib import Path

units=Path('../units')
files=[Path('../types.lsrk'),Path('../shared/unit_load.lsrk'),units/'load.lsrk']
adapter=[units/'oracle/load.py',units/'oracle/load_adapter.rs']
plan=['cargo_fixture_has_no_implicit_package_row_on_macos',
      'timing_paths_plan_private_targets_without_parsing_dispatch_timings']
alias='storage_case_alias_inputs'

def build(k,run):
    folder=k/'load'
    folder.mkdir(exist_ok=True)
    for path in files: shutil.copyfile(path,folder/path.name)
    info=json.loads(run([os.environ['LASER'],'build','load.lsrk','--release','--lean',
                         '--emit-abi','abi','--static-lib','libload.a','--json'],folder))
    assert info['ok'] and info['verification_mode']=='lean4'
    return dict(approved=info['lean_approved'],residual=info['lean_total']-info['lean_approved'],
                inputs={str(p):hashlib.sha256(p.read_bytes()).hexdigest() for p in files+adapter})

def install(k,dest,tree):
    src=dest/'loop/src'
    path=src/'units.rs'
    # Replace the disposable symlink before invoking the lead's installer.
    assert path.is_symlink()
    path.unlink()
    shutil.copyfile(tree/'loop/src/units.rs',path)
    subprocess.run([sys.executable,'-B','-c',
        'from pathlib import Path; from oracle.load import adapter; import sys; adapter(Path(sys.argv[1]))',
        str(dest.resolve())],cwd=units,check=True)
    binding=(k/'load/abi/load.rs').read_text()
    calls=sorted(set(re.findall(r'lo_port::ffi::(lo_units_load_\w+)\(',path.read_text())))
    assert calls
    for bit,name in enumerate(calls):
        sig=re.search(r'pub fn '+name+r'\([^)]*\) -> [^{]+\{',binding)
        assert sig
        binding=binding[:sig.end()]+f'''
        if std::env::var("LO_STORAGE_DISABLE").as_deref()==Ok("{name}") {{
            return Err(LaserError::Fail(123));
        }}
        #[cfg(test)]
        super::VISITED.with(|v| v.set(v.get() | (1u64<<{bit})));
''' + binding[sig.end():]
    binding+=f'''
#[cfg(test)]
std::thread_local! {{ static VISITED: std::cell::Cell<u64> = const {{std::cell::Cell::new(0)}}; }}
#[cfg(test)]
pub(super) fn check_visits() {{
    VISITED.with(|v| assert_eq!(v.get(), (1u64<<{len(calls)})-1, "missing loader result"));
}}
'''
    (src/'storage_load.rs').write_text(binding)
    with path.open('a') as out:
        out.write('\n#[path="storage_load.rs"] mod lo_port;\n')
        out.write(Path('oracle/load_contract.rs').read_text())
    build=dest/'loop/build.rs'
    build.write_text(build.read_text().replace('fn main() {', f'''fn main() {{
    println!(r"cargo:rustc-link-search=native={k}/load");
    println!("cargo:rustc-link-lib=static=load");'''))
    return calls

def alias_fixture(dest,tree):
    # Keep the original, including its platform guard, intact. In a separate
    # test target replay its paths on an insensitive volume or via a link.
    source=(tree/'loop/tests/hourly_prune.rs').read_text()
    start=source.index('fn hourly_protects_a_case_alias_on_a_case_insensitive_volume()')
    body=source[start:source.index('\n}',start)+2]
    assert body.count('if alias.exists() {')==1
    fixture='fn '+alias+body[body.index('()'):].replace('if alias.exists() {','''if !alias.exists() {
        symlink(&stale, &alias).unwrap();
    }
    assert!(alias.exists());
    {''')
    target=dest/'loop/tests'
    if target.is_symlink():
        target.unlink()
        target.mkdir()
        for p in (tree/'loop/tests').iterdir(): (target/p.name).symlink_to(p.resolve())
    assert target.resolve()!= (tree/'loop/tests').resolve()
    (target/'storage_alias.rs').write_text(source+'\n#[test]\n'+fixture+'\n')

def controls(cargo,profile,dest,run,calls,tree,overlay):
    import integrate
    lib=cargo+profile+['--lib','--no-run','--message-format=json']
    def test_binary(target):
        log=run(target,dest)
        binary,=[row['executable'] for row in map(json.loads,log.splitlines()) if row.get('executable') and row['target']['kind'] in (['lib'],['test'])]
        return binary
    unit=test_binary(lib)
    contract='units::storage_load_contract'
    assert integrate.cases(run([unit,'--exact',contract],dest/'loop'))==[contract]
    def reject(binary,case,name):
        log=run([binary,'--exact',case],dest/'loop',True,LO_STORAGE_DISABLE=name)
        assert '1 failed' in log and case in log and 'Fail(123)' in log,log[-900:]
    for name in calls: reject(unit,contract,name)
    stock_answers=['paths','unit_id']
    for key in stock_answers:
        log=run([unit,'--exact',contract],dest/'loop',True,LO_STORAGE_ANSWER=key)
        assert '1 failed' in log and contract in log and 'missing loader result' in log,log[-900:]
    duplicate='hourly::storage::tests::dispatcher_refuses_two_commands_with_the_same_private_target'
    reject(unit,duplicate,'lo_units_load_unit')
    integration=test_binary(cargo+profile+['--test','hourly_prune','--no-run','--message-format=json'])
    for case in plan: reject(integration,case,'lo_units_load_unit')
    other=overlay('alias-reference')
    alias_fixture(other,tree)
    alias_fixture(dest,tree)
    args=['--test','storage_alias','--','--exact',alias]
    stock=integrate.cases(run(cargo+args,other))
    actual=integrate.cases(run(cargo+profile+args,dest))
    assert stock==actual==[alias]
    return dict(loader_bypasses=calls,stock_answers_rejected=stock_answers,duplicate_target_bypass=duplicate,planning_bypasses=plan,additional_alias=actual)
