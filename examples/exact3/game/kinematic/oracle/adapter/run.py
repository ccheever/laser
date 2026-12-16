"""Overlay an independent workspace. Only functions explicitly replaced call K."""
import json,os,re,shutil,subprocess
from pathlib import Path
here=Path.cwd()
rust=Path(os.environ['RUST_TREE'])
s=Path(os.environ['S'])
root=s/'overlay'
game=root/'game'
name=here.name
pkg,dependent=('physics-kinematic', 'physics-core')
def run(*args,cwd=here):
    r=subprocess.run(args,cwd=cwd,text=True,stdout=subprocess.PIPE,stderr=subprocess.PIPE)
    if r.returncode:
        print((r.stdout+r.stderr)[-5000:])
        raise SystemExit(r.returncode)
    return r.stdout+r.stderr
if not (game/'Cargo.lock').is_file():
    root.mkdir(exist_ok=True)
    for part in ['apple','android','gpu','game']:
        shutil.copytree(rust/part,root/part,dirs_exist_ok=True)
base=rust/'game'/name
target=game/name
for f in (base/'tests').rglob('*.rs'):
    assert f.read_bytes()==(target/f.relative_to(base)).read_bytes(), f
# Generated unsafe imports live in a separate binding crate. The consumers
# keep forbid(unsafe_code). Only this local path edge changes in the lock.
ffi=target/'bindings'
ffi.mkdir(exist_ok=True)
(ffi/'Cargo.toml').write_text('[package]\nname="laser-k"\nversion="0.0.0"\nedition="2021"\n[lib]\npath="lib.rs"\n')
shutil.copy(s/'abi/port.rs',ffi)
# Trace the first successful call to each entry on each test thread.
# The observer uses only static thread-local flags in the realtime path.
wrapper="""mod port;
pub use port::*;
#[inline] fn trace(body: &str) {
    if let Some(name)=std::thread::current().name() {
        eprintln!("K_CALL[{name}][{body}]");
    }
}
"""
faults={'kin_reason':'KinReason{float_mask:v.float_mask ^ 4,..v}', 'kin_timing':'0','kin_collect':'u32::MAX','kin_pair_count':'0', 'kin_motion_rows':'!v', 'kin_hits':'v^1', 'kin_character_new': 'KinCharacter{radius:0.0,..v}', 'kin_walkable': '!v', 'kin_sentence': 'v-v'}
for fn,args,ret in re.findall(r'^pub fn (\w+)\(([^)]*)\) -> (Result<[^\n]+>) \{', (ffi/'port.rs').read_text(),re.M):
    if not fn.startswith(('idp_','kin_','kinematic_','ply_','game_music_')): continue
    names=','.join(a.split(':')[0].strip() for a in args.split(',') if a)
    poison=''
    if fn in faults:
        poison=f'if std::env::var_os("FAULT_{fn}").is_some(){{eprintln!("K_FAULT[{fn}]");return r.map(|v|{faults[fn]});}}'
    wrapper+=f"""pub fn {fn}({args})->{ret}{{
    let r=port::{fn}({names});
    if r.is_ok() {{
        std::thread_local! {{static SEEN:std::cell::Cell<bool>=const {{std::cell::Cell::new(false)}};}}
        if !SEEN.with(|flag|flag.replace(true)) {{
            trace("{fn}");
            if std::env::var_os("K_DROP_RETURN").as_deref()==Some(std::ffi::OsStr::new("{fn}")) {{
                eprintln!("K_DROP[{fn}]");
                return Err(LaserError::OverflowTrap);
            }}
        }}
        {poison}
    }}
    r
}}
"""
(ffi/'lib.rs').write_text(wrapper)
run('ar','rcs',ffi/'liblaser_port.a',s/'port.o')
(ffi/'build.rs').write_text('fn main(){println!("cargo:rerun-if-changed=liblaser_port.a");println!("cargo:rustc-link-search=native={}",env!("CARGO_MANIFEST_DIR"));println!("cargo:rustc-link-lib=static=laser_port");}')
(target/'Cargo.toml').write_text((base/'Cargo.toml').read_text().replace('[dependencies]','[dependencies]\nlaser-k = {path="bindings"}'))
lock=(base.parent/'Cargo.lock').read_text()
pos=lock.index('dependencies = [',lock.index(f'name = "exact-game-{pkg}"'))+len('dependencies = [')
(game/'Cargo.lock').write_text(lock[:pos]+'\n "laser-k",'+lock[pos:]+'\n[[package]]\nname = "laser-k"\nversion = "0.0.0"\n')
def replace(text,needle,body):
    i=text.index('{',text.index(needle))
    j=i+1
    depth=1
    while depth:
        depth+=(text[j]=='{')-(text[j]=='}')
        j+=1
    return text[:i+1]+'\n'+body+'\n'+text[j-1:]
def patch(file,changes):
    text=(base/'src'/file).read_text()
    for needle,body in changes.items():
        text=replace(text,needle,body)
    (target/'src'/file).write_text(text)
# Never inherit an earlier run's patched body when a patch is omitted.
shutil.copytree(base/'src',target/'src',dirs_exist_ok=True)
exec(Path('oracle/adapter/patch.py').read_text())
from preflight import check_fallbacks
fallbacks=check_fallbacks(base,target)
(target/'tests/audit_controls.rs').unlink(missing_ok=True)
from delivery import compare
results={"refusal_probes":compare(rust/"game",game,s)}
results['adapter_source_controls']=fallbacks
for package in [pkg,dependent]:
    cmd=['cargo','test','--offline','--locked','-p','exact-game-'+package]
    if package=='audio-player':cmd+=['--features','music']
    # Avoid interleaving a trace with another test's panic hook.
    cmd+=['--','--nocapture','--test-threads=1']
    result=run(*cmd,cwd=game)
    (s/(package+'.log')).write_text(result)
    counts=re.findall(r'test result: ok\. (\d+) passed; 0 failed; (\d+) ignored',result)
    assert counts and sum(int(a) for a,b in counts)
    calls={}
    for thread,body in re.findall(r'K_CALL\[([^\]]+)\]\[(\w+)\]',result):
        calls.setdefault(thread,set()).add(body)
    visited=sorted(t for t,fns in calls.items() if any(f.startswith(('idp_','kin_','ply_','game_music_')) for f in fns))
    assert visited,(package,'no K calls observed')
    bodies=sorted(set.union(*calls.values()))
    if package==pkg:
        primary=calls
        # Serial libtest prints the name before the case can write to stdout.
        completed=set(re.findall(r'^test ([^ ]+)(?: - should panic)? \.\.\. (?:[^\n]*\n(?!test ))*ok$',result,re.M))
        assert completed
    results[package]=dict(k_bodies=bodies,k_threads=visited,command=' '.join(cmd),passed=sum(int(a) for a,b in counts),ignored=sum(int(b) for a,b in counts))
# Match the public test inventory to the trace, including submodules.
tests={}
for f in [base/'src/character/placement.rs',*sorted((base/'tests').rglob('*.rs'))]:
    assert f.read_bytes()==(target/f.relative_to(base)).read_bytes()
    cases=re.findall(r'#\[test\]\s*(?:#\[[^\n]+\]\s*)*fn (\w+)',f.read_text())
    names=completed.intersection(results[pkg]['k_threads'])
    if cases:
        tests[str(f.relative_to(base))]=dict(cases=len(cases),unobserved=[c for c in cases if not any(n.split('::')[-1]==c for n in names)])
assert not any(row['unobserved'] for row in tests.values()), tests
# The static type label is checked against K on every dispatch.
assert all('kin_name' in primary[t] for t in completed.intersection(primary))
results['test_files']=tests
# A check on the result, independent of the presence of a trace.
# Run the same Rust assertion first normally and then with ONE actual
# returned K value corrupted. A build or unrelated failure cannot count.
def challenge(entry, binary, case):
    cmd=['cargo','test','--offline','--locked','-p','exact-game-'+pkg]
    if pkg=='audio-player': cmd+=['--features','music']
    cmd+=['--test',binary,'--',case,'--exact','--nocapture']
    positive=run(*cmd,cwd=game)
    assert f'K_CALL[{case}][{entry}]' in positive and '1 passed' in positive,(entry,positive[-1200:])
    neg=subprocess.run(cmd,cwd=game,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,
                       env={**os.environ,'FAULT_'+entry:'1'})
    assert neg.returncode and f'K_FAULT[{entry}]' in neg.stdout and '1 failed' in neg.stdout,(entry,neg.stdout[-1200:])
    results.setdefault('result_controls',{})[entry]=dict(command=' '.join(cmd),exit=neg.returncode)
challenge('kin_collect','kinematic','bodies::a_character_that_blocks_nothing_still_triggers')
challenge('kin_pair_count','kinematic','digest::two_runs_and_a_restored_one_hash_alike_at_every_tick')
challenge('kin_motion_rows','kinematic','bodies::a_rollback_before_any_trigger_update_still_meets_the_bodies')
challenge('kin_hits','kinematic','limits::it_is_moved_out_together_or_says_what_it_is_inside')
challenge('kin_walkable','kinematic','walking::walks_down_stairs_and_a_ramp_without_leaving_the_ground')
challenge('kin_sentence','kinematic','triggers::a_sensor_touching_past_its_bound_is_refused_by_name')
challenge('kin_character_new','kinematic','walking::walks_down_stairs_and_a_ramp_without_leaving_the_ground')
control=target/'tests/audit_controls.rs'
digest=re.search(r'kin_digest\(script: (\d+), world: (\d+)\)==(\d+)',Path('oracle/vectors.txt').read_text())
code=Path('oracle/adapter/controls.rs').read_text()
code+='const DIGEST:(u64,u64,u64)=('+','.join(digest.groups())+');'
source=(base/'examples/kinematic_bench.rs').read_text()
setup=source[source.index('        let (n, side)'):source.index('    }\n    fn tick(')]
queries=source[source.index('    median(&mut sim, "raycast"'):source.rindex('}')]
code+=Path('oracle/adapter/bench_checks.rs').read_text().replace('// SETUP',setup).replace('// QUERIES',queries)
control.write_text(code)
try:
    cmd=['cargo','test','--offline','--locked','-p','exact-game-'+pkg]
    if pkg=='audio-player': cmd+=['--features','music']
    cmd+=['--test','audit_controls','--','--test-threads=1','--nocapture']
    extra=run(*cmd,cwd=game)
    assert 'test abi_helpers ... ok' in extra and 'test bench_inputs::all_requests ... ok' in extra
    supplemental=set(re.findall(r'K_CALL\[[^\]]+\]\[(\w+)\]',extra))
    results['supplemental']=dict(command=' '.join(cmd),k_bodies=sorted(supplemental),
        passed=int(re.search(r'test result: ok\. (\d+) passed',extra)[1]))
finally:
    control.unlink()
# The committed contract is per test, not a union across the suite.
observed={t:sorted(primary[t]) for t in sorted(completed.intersection(primary))}
(s/'calls.json').write_text(json.dumps(observed,indent=2)+'\n')
needed=json.loads(Path('oracle/adapter/calls.json').read_text())
skips={r['test'] for r in results.get('not_run',[])}
for case,entries in needed.items():
    if case in skips: continue
    missing=set(entries)-set(observed.get(case,[]))
    assert not missing,(case,'missing K entries',sorted(missing))
assert set(observed)==set(needed)-skips, set(observed)^set(needed)
results['required_calls']=sum(len(v) for t,v in needed.items() if t not in skips)
cmd=['cargo','run','--offline','--locked','-p','exact-game-'+pkg,'--example','kinematic_digest']
native=run(*cmd,cwd=game)
expected=int(re.search(r'kin_digest\(script: \d+, world: \d+\)==(\d+)',Path('oracle/vectors.txt').read_text())[1])
assert native.startswith(f'{expected:#018x}\n'),native[:500]
assert '][kin_print]' in native and '][kin_script]' in native
results['examples']={'kinematic_digest':dict(command=' '.join(cmd),value=expected)}
import ctypes,sys
cmd=['cargo','build','--offline','--locked','-p','exact-game-'+pkg,'--example','kinematic_digest_wasm']
run(*cmd,cwd=game)
suffix='dylib' if sys.platform=='darwin' else 'so'
module=ctypes.CDLL(str(Path(os.environ['CARGO_TARGET_DIR'])/'debug/examples'/('libkinematic_digest_wasm.'+suffix)))
module.kinematic_digest.restype=ctypes.c_uint64
observed=module.kinematic_digest()
assert observed==expected
results['examples']['kinematic_digest_wasm']=dict(command=' '.join(cmd),native_export=observed)
cmd=['cargo','run','--offline','--locked','-p','exact-game-'+pkg,'--example','kinematic_bench']
bench=run(*cmd,cwd=game)
assert re.findall(r'^(raycast|sweep|walk) +[0-9.]+ µs',bench,re.M)==['raycast','sweep','walk']
for fn in ['kin_run','kin_bench_setup','kin_bench_query','kin_median','kin_timing']:
    assert f'][{fn}]' in bench
bad=subprocess.run(cmd,cwd=game,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,
                   env={**os.environ,'FAULT_kin_timing':'1'})
assert bad.returncode==0 and 'K_FAULT[kin_timing]' in bad.stdout and 'µs (median of 30 batches of 100)' not in bad.stdout
assert bench.count('µs (median of 30 batches of 100)')==3
results['result_controls']['kin_timing']=dict(command=' '.join(cmd),exit=bad.returncode,missing_lines=3)
queries=list(map(int,re.search(r'^K_QUERIES (\d+) (\d+) (\d+)$',bench,re.M).groups()))
assert queries==[3000,3000,3000],queries
results['examples']['kinematic_bench']=dict(command=' '.join(cmd),operations=sum(queries),by_query=queries)
# Keep public ABI tests separate from the claims for the original crate.
exports=set()
for f in here.glob('*.lsrk'):
    exports.update(re.findall(r'^@export_abi\npub fn (\w+)\(',f.read_text(),re.M))
example_calls=set(re.findall(r'K_CALL\[[^\]]+\]\[(\w+)\]',native+bench))
covered=set(results[pkg]['k_bodies']) | supplemental | example_calls
assert exports and not exports-covered, ('unobserved exports',sorted(exports-covered))
results['exports']={'total':len(exports),'original':len(exports.intersection(results[pkg]['k_bodies'])),
                    'supplemental_only':sorted(exports-set(results[pkg]['k_bodies'])-example_calls),
                    'examples':sorted(exports & example_calls)}
from returns import challenge_returns
results['missing_returns']=challenge_returns(game,[(s/(pkg+'.log')).read_text(),extra],exports)
# Five bindings are exercised only by the examples. Require the same
# post-call failure there, including the actual timing and digest writers.
missing=results['missing_returns']
for entry in sorted(exports-set(missing['cases'])):
    example='kinematic_digest' if f'][{entry}]' in native else 'kinematic_bench'
    command=['cargo','run','--offline','--locked','-p','exact-game-'+pkg,'--example',example]
    dropped=subprocess.run(command,cwd=game,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,
                           env={**os.environ,'K_DROP_RETURN':entry})
    assert dropped.returncode and f'K_DROP[{entry}]' in dropped.stdout and 'OverflowTrap' in dropped.stdout,(entry,dropped.stdout[-1200:])
    missing['cases'][entry]='example/'+example
    missing['entries']+=1
    missing['refused']+=1
assert set(missing['cases'])==exports
print(json.dumps(results))
