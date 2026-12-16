"""Overlay an independent workspace. Only functions explicitly replaced call K."""
import json,os,re,shutil,subprocess
from pathlib import Path
here=Path.cwd()
rust=Path(os.environ['RUST_TREE'])
s=Path(os.environ['S'])
root=s/'overlay'
game=root/'game'
name=here.name
pkg,dependent=('id-pass', 'playtest')
def run(*args,cwd=here):
    r=subprocess.run(args,cwd=cwd,text=True,stdout=subprocess.PIPE,stderr=subprocess.PIPE)
    if r.returncode:
        # Cargo can print a many-kilobyte rustdoc command after the error.
        # Preserve the full diagnostic and keep the error in the short log.
        (s/'adapter-failure.log').write_text(r.stdout+r.stderr)
        print('\n'.join(line[:300] for line in (r.stdout+r.stderr).splitlines())[-2800:])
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
faults={'idp_envelope':'IdpEnvelope{insert:0,..v}', 'idp_insert':'IdpInsertion{words:0,..v}', 'idp_image':'IdpImage{area:IdpRegion::default(),..v}', 'idp_layout':'IdpFrame{status:2,..v}', 'idp_decode_id': 'v^1', 'idp_encode_id': 'v^1', 'idp_build_id_readback_frame': 'v-1'}
for fn,args,ret in re.findall(r'^pub fn (\w+)\(([^)]*)\) -> (Result<[^\n]+>) \{', (ffi/'port.rs').read_text(),re.M):
    if not fn.startswith(('idp_','kin_','ply_','game_music_')): continue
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
from portable import portable, headless_control, unavailable, cpu_prefix
oracle=portable(game,base,target,run)
exec(Path('oracle/adapter/patch.py').read_text())
from preflight import check_fallbacks
fallbacks=check_fallbacks(base,target)
(target/'tests/audit_controls.rs').unlink(missing_ok=True)
results={}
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
        completed=set(re.findall(r'^test ([^ ]+)(?: - should panic)? \.\.\. ok$',result,re.M))
        assert completed
    results[package]=dict(k_bodies=bodies,k_threads=visited,command=' '.join(cmd),passed=sum(int(a) for a,b in counts),ignored=sum(int(b) for a,b in counts))
# Match the public test inventory to the trace, including submodules.
tests={}
for f in sorted((base/'tests').rglob('*.rs')):
    cases=re.findall(r'#\[test\]\s*(?:#\[[^\n]+\]\s*)*fn (\w+)',f.read_text())
    names=completed.intersection(results[pkg]['k_threads'])
    if cases:
        tests[str(f.relative_to(base))]=dict(cases=len(cases),unobserved=[c for c in cases if not any(n.split('::')[-1]==c for n in names)])
# The sole permitted absence must reproduce independently on this host.
gpu='wgpu_end_to_end_rgba8_id_readback_roundtrip'
row=tests['tests/id_pass.rs']
geometry='seeded_invalid_geometry_refused_and_gpu_frame_validates_cleanly'
results['not_run']=[]
results['not_run_sections']=[]
if gpu in row['unobserved']:
    example=target/'examples/device_probe.rs'
    example.parent.mkdir(exist_ok=True)
    shutil.copy('oracle/adapter/device_probe.rs',example)
    try:
        cmd=['cargo','run','--offline','--locked','-p','exact-game-id-pass','--example','device_probe']
        probe=run(*cmd,cwd=game)
        assert unavailable(probe), (gpu,'returned without K on a host with a device')
    finally:
        example.unlink()
    row['unobserved'].remove(gpu)
    row['not_run']=[gpu]
    results['not_run'].append(dict(test=gpu,reason='WgpuDevice::new failed',probe=' '.join(cmd)))
    # A second test validates the CPU frame before attempting the device.
    # Preserve every required call up to that exact boundary.
    if 'idp_readback' not in primary.get(geometry,set()):
        results['not_run_sections'].append(dict(test=geometry,section='GPU readback after CPU validation'))
results[pkg]['observed']=results[pkg]['passed']-len(results['not_run'])
assert not any(row['unobserved'] for row in tests.values()), tests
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
vectors=Path('oracle/vectors.txt').read_text()
control=target/'tests/audit_controls.rs'
code=Path('oracle/adapter/controls.rs').read_text()
frame=re.search(r'idp_frame_order\(draws: b"[^"]+", expected: (b"[^"]+")',vectors)[1]
code+='const EXPECTED_FRAME:&[u8]='+frame+';'
challenge('idp_layout','geometry',geometry)
challenge('idp_insert','id_pass','id_encoding_picking_and_coverage')
challenge('idp_image','id_pass','id_encoding_picking_and_coverage')
challenge('idp_encode_id','id_pass','id_encoding_picking_and_coverage')
control.write_text(code)
try:
    cmd=['cargo','test','--offline','--locked','-p','exact-game-'+pkg]
    if pkg=='audio-player': cmd+=['--features','music']
    cmd+=['--test','audit_controls','--','--test-threads=1','--nocapture']
    extra=run(*cmd,cwd=game)
    assert 'test abi_helpers ... ok' in extra
    supplemental=set(re.findall(r'K_CALL\[[^\]]+\]\[(\w+)\]',extra))
    results['supplemental']=dict(command=' '.join(cmd),k_bodies=sorted(supplemental),
        passed=int(re.search(r'test result: ok\. (\d+) passed',extra)[1]))
    challenge('idp_build_id_readback_frame','audit_controls','wire_frame')
    challenge('idp_envelope','audit_controls','typed_frame')
finally:
    control.unlink()
challenge('idp_decode_id','id_pass','id_encoding_picking_and_coverage')
# The committed contract is per test, not a union across the suite.
observed={t:sorted(primary[t]) for t in sorted(completed.intersection(primary))}
(s/'calls.json').write_text(json.dumps(observed,indent=2)+'\n')
needed=json.loads(Path('oracle/adapter/calls.json').read_text())
skips={r['test'] for r in results.get('not_run',[])}
import hashlib
results['cpu_replays']={}
for case,(wire,calls,command) in portable(game,base,target,run).items():
    reference,stock_calls,_=oracle[case]
    assert not stock_calls and wire==reference,(case,'CPU frame or pixel difference')
    missing=set(needed[case])-calls
    assert not missing,(case,'missing CPU replay entries',sorted(missing))
    results['cpu_replays'][case]=dict(command=command,k_bodies=sorted(calls),
        wire_and_readback_sha256=hashlib.sha256(wire.encode()).hexdigest())
results['simulated_device_failure']=headless_control(game,base,target,run,gpu,geometry,needed)
if results['not_run_sections']:
    needed[geometry]=sorted(cpu_prefix(needed[geometry]))
for case,entries in needed.items():
    if case in skips: continue
    missing=set(entries)-set(observed.get(case,[]))
    assert not missing,(case,'missing K entries',sorted(missing))
assert set(observed)==set(needed)-skips, set(observed)^set(needed)
results['required_calls']=sum(len(v) for t,v in needed.items() if t not in skips)
# Keep public ABI tests separate from the claims for the original crate.
exports=set()
for f in here.glob('*.lsrk'):
    exports.update(re.findall(r'^@export_abi\npub fn (\w+)\(',f.read_text(),re.M))
example_calls=set()
covered=set(results[pkg]['k_bodies']) | supplemental | example_calls
assert exports and not exports-covered, ('unobserved exports',sorted(exports-covered))
results['exports']={'total':len(exports),'original':len(exports.intersection(results[pkg]['k_bodies'])),
                    'supplemental_only':sorted(exports-set(results[pkg]['k_bodies'])-example_calls),
                    'examples':sorted(exports & example_calls)}
from returns import challenge_returns
results['missing_returns']=challenge_returns(game,[(s/(pkg+'.log')).read_text(),extra],exports)
print(json.dumps(results))
