from pathlib import Path
import shutil, os, re, json, subprocess
import controls

def suite(dst,env):
    result=[]
    for args in [['--lib','hourly::defects::','--','--skip','lo_adapter_contract'],['--test','defects_census']]:
        cmd=['cargo','test','--offline','--locked','-p','exact-loop',*args,*([] if '--' in args else ['--']),'--test-threads=2']
        p=subprocess.run(cmd,cwd=dst,env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        passed=sorted(set(re.findall(r'^test (\S+) \.\.\. ok$',p.stdout,re.M)))
        failed=re.findall(r'^test (\S+) \.\.\. FAILED$',p.stdout,re.M)
        print(args,len(passed),failed,flush=True)
        if not passed or (p.returncode and failed!=['defects_census']):
            print(p.stdout[-4000:])
            raise RuntimeError(cmd)
        if failed:
            assert '---- defects_census stdout ----' in p.stdout
            actual=p.stdout.split('---- defects_census stdout ----')[1].split('note:')[0]
            assert actual.split('\n\n')[-1].strip()==Path('oracle/stock-failure.log').read_text().split('\n\n')[-1].split('note:')[0].strip(),actual
        result.append(dict(command=' '.join(cmd),passed=passed,failed=failed))
    return result

def capture(dst,update):
    file=dst/'loop/src/defects.rs'
    orig=file.read_text()
    src=orig
    for name in ['judge','shape','witness','classify_run']:
        src=src.replace('fn '+name+'(', 'fn reference_'+name+'(')
    file.write_text(src+Path('oracle/capture.rs').read_text())
    output=dst.parent/'calls.jsonl'
    output.unlink(missing_ok=True)
    try:
        cases=suite(dst,dict(os.environ,DEFECTS_VECTORS=str(output)))
    finally:
        file.write_text(orig)
    lines=sorted(set(output.read_text().split('\n'))-{''})
    for line in lines: json.loads(line)
    fixture=Path('oracle/calls.jsonl')
    if update: fixture.write_text('\n'.join(lines)+'\n')
    assert lines==fixture.read_text().split('\n')[:-1],set(lines)^set(fixture.read_text().split('\n')[:-1])
    return cases

def install(dst,folder):
    src=dst/'loop/src/defects.rs'
    orig=src.read_text()
    def replace(start,end,value=''):
        nonlocal orig
        i=orig.index(start)
        j=orig.index(end,i+1)
        orig=orig[:i]+value+'\n'+orig[j:]
    replace('impl Defect {','/// One selected')
    replace('fn judge(', '/// The revision')
    replace('fn classify_run(', '/// Hourly')
    replace('fn execute_unit(', '/// Hourly')
    replace('    let shared_build =', '    let private_target', '    let shared_build=build_shared(unit);')
    replace('fn witness(', 'fn write_records(')
    replace('use sha2::','use std::')
    replace('/// Minimum run allowance', '#[derive(Default)]')
    replace('fn write_records(', '#[cfg(test)]')
    orig=orig.replace("shell_command, tail,","shell_command,").replace("collections::{BTreeMap, BTreeSet},","").replace("pub(super) const WRAPPER_OVERHEAD","#[cfg(test)]\nuse std::collections::BTreeSet;\n#[cfg(test)]\npub(super) const WRAPPER_OVERHEAD")
    orig=orig.replace('#[derive(Default)]\nstruct UnitRun', '#[cfg(test)]\n#[derive(Default)]\nstruct UnitRun')
    src.write_text(orig+'\n'+'\n'.join(path.read_text() for path in sorted(Path('oracle/adapter').glob('*.rs'))))
    build=dst/'loop/build.rs'
    build.write_text(build.read_text().replace('fn main() {','''fn main() {
    println!("cargo:rustc-link-search=native={}",env!("LO_DEFECTS_BUILD"));
    println!("cargo:rustc-link-lib=static=defects");
    println!("cargo:rerun-if-changed={}/libdefects.a",env!("LO_DEFECTS_BUILD"));
    '''))
    return dict(os.environ,LO_DEFECTS_ABI=str(controls.instrument(folder,dst)),
                LO_DEFECTS_BUILD=str(folder))

def bypasses(dst,env,mode="LO_DEFECTS_BYPASS"):
    probe='runner::records_the_check_output_and_revision'
    contract='hourly::defects::lo_adapter_contract'
    exceptions={'active':'defects_census_seeded_witness_records',
                'misshapen':'defects_census_seeded_witness_records',
                'prefix':'defects_census_accepts_a_witness_print_with_an_hourly_runner',
                'shape':'defects_census_seeded_seed_shared_across_platforms',
                'allowance':'hourly::defects::tests::defects_wrapper_deadlines_cover_every_candidate_phase_allowance',
                'io':'runner::seeded_active_row_without_record_fails_the_hourly_command','build':contract,
                'judge':'hourly::defects::tests::timeout_with_unavailable_exit_code_records_null_exit_and_is_not_unavailable'}
    entries=controls.entries(dst)
    assert set(exceptions)<=entries
    results={}
    for entry in ['control',*sorted(entries)]:
        case=contract if entry=='control' else exceptions.get(entry,probe)
        target=['--lib'] if case.startswith('hourly::') else ['--test','defects_census']
        cmd=['cargo','test','--offline','--locked','-p','exact-loop',*target,'--','--exact',case]
        p=subprocess.run(cmd,cwd=dst,env=dict(env,**{mode:entry}),stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        if entry=='control':
            assert not p.returncode and f'test {case} ... ok' in p.stdout,p.stdout[-1200:]
            continue
        if not p.returncode or f'test {case} ... FAILED' not in p.stdout:
            raise RuntimeError(f'unrefused {mode} {entry}: {p.stdout[-1200:]}')
        results[entry]=' '.join(cmd)
    return results
