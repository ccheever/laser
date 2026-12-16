"""Only implementation modules are replaced in the disposable workspace."""
import json, re, shutil, answers
from pathlib import Path

filters=['hourly::storage::tests::','hourly::log_tests::']
groups=[['--lib','--',*filters,'--test-threads=2'], ['--test','hourly_prune','--','--test-threads=2']]

def install(k,mod,overlay,tree):
    dest=overlay('joined')
    folder=dest/'loop/src/hourly'
    binding=k/f'abi/{mod}.rs'
    shutil.copyfile(binding,folder/'storage_ffi.rs')
    main=folder.with_suffix('.rs')
    main.write_text(main.read_text().replace('mod logs;', 'mod storage_ffi;\nmod logs;')
                    .replace('storage::MIN_FREE_BYTES','storage_ffi::lo_storage_minimum().unwrap()'))
    for name in ('storage.rs','logs.rs'):
        src=Path('oracle/adapter')/name
        shutil.copyfile(src,folder/name)
    build=dest/'loop/build.rs'
    build.write_text(build.read_text().replace('fn main() {',f'''fn main() {{
    println!(r"cargo:rustc-link-search=native={k}");
    println!("cargo:rustc-link-lib=static={mod}");'''))
    for path in ('src/hourly/storage_tests.rs','src/hourly/log_tests.rs','tests/hourly_prune.rs'):
        assert (tree/'loop'/path).read_bytes()==(dest/'loop'/path).read_bytes()
    # Compile one test-only bypass switch for each ABI entry the adapter calls.
    api=folder/'storage_ffi.rs'
    raw=folder/'storage_binding.rs'
    api.replace(raw)
    wrappers=['#[path="storage_binding.rs"] mod binding;', 'use binding::LaserError;']
    adapters='\n'.join((folder/n).read_text() for n in ('logs.rs','storage.rs'))+main.read_text()
    entries=sorted(set(re.findall(r'\blo_storage_\w+(?=\()',adapters+Path('oracle/adapter/contract.rs').read_text())))
    for name in entries:
        sig=re.search(rf'pub fn {name}\(([^)]*)\) -> [^{{]+',binding.read_text())
        args=', '.join(arg.split(':')[0].strip() for arg in sig[1].split(',') if arg)
        wrappers.append(sig[0]+'{')
        wrappers.append(f'#[cfg(test)] if std::env::var("LO_STORAGE_DISABLE").as_deref()==Ok("{name}") {{return Err(LaserError::Fail(123));}}')
        wrappers.append(answers.instrument(name,args,entries.index(name)))
    wrappers.append(answers.witness(entries))
    wrappers.append(Path('oracle/adapter/contract.rs').read_text())
    api.write_text('\n'.join(wrappers))
    for name in ('logs.rs','storage.rs'):
        path=folder/name
        path.write_text(path.read_text().replace('storage_ffi::ffi::*','storage_ffi::*'))
    return dest, entries

def cases(log):
    names=re.findall(r'^test (\S+)(?: - should panic)? \.\.\. ok$',log,re.M)
    assert len(names)==int(re.search(r'test result: ok\. (\d+) passed',log)[1])>0,log[-1500:]
    return sorted(names)

profile=['--config','profile.test.package.exact-loop.codegen-units=13']

def original_cases(cargo, tree, run):
    return [cases(run(cargo+args,tree)) for args in groups]

def adapter_cases(cargo, work, overlay, tree, run):
    dest,entries=install(work,'storage',overlay,tree)
    import planning
    calls=planning.install(work,dest,tree)
    results=[cases(run(cargo+profile+args,dest)) for args in groups]
    return results, dest, entries, calls

def bypasses(dest,entries,cargo,run):
    artifacts=run(cargo+profile+['--lib','--no-run','--message-format=json'],dest)
    binary,=[j['executable'] for j in (json.loads(row) for row in artifacts.splitlines() if row.startswith('{'))
             if j.get('executable') and j['target']['name']=='exact_loop']
    contract='hourly::storage_ffi::storage_contract'
    args=[binary,'--exact',contract]
    assert cases(run(args,dest))==[contract]
    rejected=[]
    for name in entries:
        log=run(args,dest,True,LO_STORAGE_DISABLE=name)
        assert '1 failed' in log and contract in log and 'Fail(123)' in log,log
        same=run(args,dest,True,LO_STORAGE_ANSWER=name)
        assert '1 failed' in same and contract in same and 'missing K result' in same,same
        rejected.append(name)
    assert rejected
    # Check the actual call sites too. The unit fixtures provide their own
    # minimum. Only the public binary path uses the default floor.
    unit='hourly::storage::tests::'
    prune=unit+'pruning_lists_only_the_root_and_the_removed_directories'
    log='hourly::log_tests::hourly_log_keeps_early_output_and_names_the_first_unit'
    witnesses={
        'step':prune, 'same_volume':prune,
        'message':unit+'free_space_floor_reads_hourly_when_present_and_refuses_an_unreadable_volume',
        'route':unit+'a_lock_released_a_moment_late_is_still_taken',
        'debug':prune,'report':prune,
        'failure_log':log, 'filename':log, 'capture_row':log,
        'segments':log, 'log_name':log,
        'time':'hourly::log_tests::hourly_log_prunes_only_directories_of_records_older_than_the_newest_eight',
    }
    for name,case in witnesses.items():
        key='lo_storage_'+name
        assert key in rejected
        output=run([binary,'--exact',case],dest/'loop',True,LO_STORAGE_DISABLE=key)
        assert '1 failed' in output and case in output and 'Fail(123)' in output,output
    return rejected,witnesses

def evidence(reference,actual,rejected,tree,run):
    assert reference==actual
    cmd=['cargo','metadata','--offline','--locked','--no-deps','--format-version','1']
    deps=[p['name'] for p in json.loads(run(cmd,tree))['packages']
          if any(d['name']=='exact-loop' for d in p['dependencies'])]
    return dict(stock=list(map(len,reference)),adapter=list(map(len,actual)),cases=actual,
                bypasses_rejected=rejected[0],same_answer_rejected=rejected[0],original_bypasses=rejected[1],dependents=deps,claimed=False,
                reason='Only storage scope. No dependent in the workspace at this pin.')
