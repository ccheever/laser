"""Build both targets from a fixed module order, then compare with the pinned Rust package."""
import shutil,json,os,platform,subprocess,sys,shlex,hashlib,re
from pathlib import Path
from audit_k import audit
# Use an explicit or active SDK unless
# its text stubs use an architecture the pinned native linker cannot read.
def select_sdk():
    default=Path(os.getenv('SDKROOT') or subprocess.check_output(['xcrun','--show-sdk-path'],text=True).strip())
    def compatible(sdk):
        stub=sdk/'usr/lib/libm.tbd'
        return stub.is_file() and b'arm64e.x1' not in stub.read_bytes()
    if compatible(default) or not shutil.which('pkgutil'): return default
    packages=subprocess.check_output(['pkgutil','--pkgs'],text=True).splitlines()
    for pkg in sorted(packages,reverse=True):
        if 'SDK_macOS' not in pkg: continue
        files=subprocess.run(['pkgutil','--files',pkg],capture_output=True,text=True)
        for rel in files.stdout.splitlines():
            if rel.endswith('.sdk'):
                sdk=Path(default.anchor)/rel
                if compatible(sdk): return sdk
    return default

if sys.platform=='darwin' and sys.argv[1:]!=['mutant']:
    os.environ['SDKROOT']=str(select_sdk())

here=Path.cwd()
name="audio-player"
game=Path(os.getenv('RUST_TREE','.'),'game')
s=Path(os.environ['S'])
laser=os.environ['LASER']
cargo_target=Path(os.environ['CARGO_TARGET_DIR'])
# Archived Rust trees can omit .git. Read the coordinator's pin in that
# case. A developer checkout can identify each tree directly.
def revision(key,folder,path):
    override=os.getenv(key) or os.getenv('K_PIN' if key=='LASER_PIN' else 'EXACT3_PIN')
    if override: return override
    if os.getenv('KPORT'):
        pin=Path(os.environ['KPORT'])/path
        if pin.is_file(): return pin.read_text().strip()
    result=subprocess.run(['git','-C',str(folder),'rev-parse','HEAD'],capture_output=True,text=True)
    if result.returncode==0: return result.stdout.strip()
    raise SystemExit(f'Set {key} to the commit used for this build')
e=dict(compiler_sha256=hashlib.sha256(Path(laser).read_bytes()).hexdigest(),host=platform.platform(),commands=[])
# A standalone copy retains the published digests. In a checkout also
# compare every borrowed base file directly with the snapshot bytes.
def check_base():
    published=here.parent.parent/'base/snapshot'
    expected={'vendor/audio/vendor/base/003/fields.lsrk': '05063c8d6ec91a38418759f5bcba48064cafaa9627c9fd4c8435560f88aba581', 'vendor/audio/vendor/base/003/number.lsrk': '19fd12c61a34c726c50edc41fd13807c99934d4a04789f03fcfea35446cfbbee', 'vendor/base/text.lsrk': 'dc0a4d870ca6474b0e65019bef5210c809c309cb76709fe9351e403344cee866'}
    result={}
    for rel,digest in expected.items():
        path=Path(rel)
        data=path.read_bytes()
        editions=['007']
        if published.is_dir():
            editions=[d.name for d in sorted(published.iterdir()) if (d/path.name).is_file() and (d/path.name).read_bytes()==data]
        latest=max((d.name for d in published.iterdir() if d.is_dir() and d.name.isdigit()),default=None) if published.is_dir() else None
        assert (latest is None or latest in editions) and hashlib.sha256(data).hexdigest()==digest, (path,'unrecognized base snapshot',editions)
        print(path,'matches base snapshot',','.join(editions))
        result[rel]=editions
    return result
e['base_snapshots']=check_base()
def run(*args,cwd=here,negative=False):
    args=list(map(str,args))
    cmd=shlex.join(args)
    print(cmd,flush=True)
    result=subprocess.run(args,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    for path, var in [(str(game.resolve()),'$RUST_TREE/game'),(laser,'$LASER'),(str(here),'$PWD'),(str(s),'$S'),(str(cargo_target),'$CARGO_TARGET_DIR')]:
        cmd=cmd.replace(path,var)
    e['commands'].append(dict(command=cmd,exit=result.returncode))
    if result.returncode and not negative:
        print(result.stdout[-3000:])
        raise SystemExit(result.returncode)
    return result.stdout
def rust(source,link=False):
    cmd=['rustc','--edition=2021','-Copt-level=3','-Coverflow-checks=yes',here/'oracle'/f'{source}.rs','-o',s/source]
    for folder in sorted(library_dirs):
        cmd.extend(['-L','dependency='+str(folder)])
    for key in packages:
        cmd.extend(['--extern',f'{key}={libraries[key]}'])
    if link: cmd.extend(['-Clink-arg='+str(s/('joined_audio.o' if source=='generated' else 'port.o'))])
    run(*cmd,cwd=game)
# Select whole, unchanged definitions from versioned snapshots. The
# float formatter and the Unicode case table are unrelated to playback.
shared_records=set(re.findall(r'^pub record (\w+):',Path('transport.lsrk').read_text(),re.M))
assert shared_records
run(laser,'check','transport.lsrk')
def module(path):
    source=Path(path).read_text()
    # The ABI driver links the source fragments in module order. Verify
    # each shared record import before folding its one definition into it.
    if '/' not in path and path!='transport.lsrk':
        body=source.split('\n',1)[1] if source.startswith('from "transport.lsrk" import ') else source
        used=sorted(set(re.findall(r'\b\w+\b',body)) & shared_records)
        if used:
            assert source=='from "transport.lsrk" import '+', '.join(used)+'\n'+body,path
            return body
    if path=='vendor/base/text.lsrk':
        return source[source.index('@export_abi\npub fn base_scalar'):source.index('// Case data')]
    if path=='vendor/audio/vendor/base/003/number.lsrk':
        return source[source.index('@export_abi\npub fn base_digits'):source.index('// Compare numerator plus upper margin')]
    if path=='vendor/data/text.lsrk':
        return source[source.index('const GD_NONE'):source.index('@export_abi\npub fn gd_text')]
    return source
body='\n'.join(module(p) for p in Path('modules').read_text().split())
e['audit']=audit(body)
e['source_sha256']=hashlib.sha256(body.encode()).hexdigest()
def checked_tests(raw,path,negative=False):
    report=json.loads(raw)
    assert report['test_report_version']==2 and not report['entry_errors'],report
    entry,=report['entries']
    assert Path(entry['path']).resolve()==path.resolve() and entry['status']=='complete',entry
    cases=entry['tests']
    assert {c['name'] for c in cases}=={f'test_vector_{i}' for i in range(len(vectors))},entry
    assert len(cases)==len(vectors)==report['passed']+report['failed']
    assert all(c['status'] in ('passed','failed') for c in cases),entry
    assert not report['fuel_exhausted']
    assert sum(c['status']=='failed' for c in cases)==report['failed']
    assert e['commands'][-1]['exit']==int(negative) and report['ok']==(not negative)
    return report

def make_suite(vectors):
    private=Path('oracle/private.lsrk').read_text()
    names=re.findall(r'^fn (audit_\w+)\(\) -> bool:',private,re.M)
    assert names
    e['private_cases']=names
    vectors.extend(name+'()' for name in names)
    if sys.argv[1:]==['mutant'] and os.getenv('K_FOCUS')=='1':
        prefixes=tuple('ply_layout ply_generation ply_callback_case ply_configure ply_control_case ply_pause_case ply_silence audit_destination audit_busy_precedence audit_consume_failures audit_wide_destinations audit_gain audit_stereo_channels audit_player_limits audit_pop_cursor audit_stopped_volume audit_packet_limits'.split())
        vectors[:]=[v for v in vectors if v.startswith(prefixes)]
        assert vectors

    suite=Path('oracle/replay.lsrk').read_text()+'\n'+private+'\n'
    for i,expr in enumerate(vectors):
        suite+=f'pub fn test_vector_{i}() -> bool:\n\tfacets no_gc, fuel\n\treturn {expr}\n'
    suite+='@export_abi\npub fn run_vectors() -> u32:\n\tfacets no_gc, fuel\n'
    for i in range(len(vectors)):suite+=f'\tif not test_vector_{i}(): return {i+1}\n'
    suite+='\treturn 0\n'
    return suite

if sys.argv[1:] in (['replay'],['mutant']):
    import tempfile
    vectors=Path('oracle/vectors.txt').read_text().splitlines()
    assert vectors
    with tempfile.TemporaryDirectory(dir=s) as tmp:
        tests=Path(tmp)/'suite.lsrk'
        tests.write_text(body+'\n'+make_suite(vectors))
        if sys.argv[1:]==['mutant']:
            # Zero follows every selected comparison, including the last one.
            result=run(laser,'run',tests,'--entry','run_vectors',cwd=tmp)
            if result.strip()!='0': raise SystemExit('vector failure: '+result)
            sys.exit()
        r=checked_tests(run(laser,'test',tests,'--target=native64','--json',cwd=tmp),tests)
        assert r['ok'] and r['failed']==0 and r['passed']==len(vectors)
        assert set(r['arms'])=={'native-o3','native-asan-ubsan','pilot'}
    sys.exit()
if sys.argv[1:]!=['build']:
    e['laser']=revision('LASER_PIN',Path(laser).resolve().parent,'compiler-pin')
    from sweep import verify
    e['sweep']=verify(e['laser'])
    e['rust']=revision('RUST_PIN',game,'exact3-pin')
    e['rustc']=run('rustc','--version',cwd=game).strip()
    assert e['rustc'].startswith('rustc 1.100.1 '),e['rustc']
src=s/'port.lsrk'
src.write_text(body)
for target in ['native64','wasm32']:
    report=json.loads(run(laser,'verify',src,'--lean','--target='+target,'--json'))
    assert report['lean_certify_ok'] and report['certify_ok']
    e[target]={k:report[k] for k in ('lean_approved_sites','lean_total_sites','lean_certify_ok')}
    e[target]['residual']=report['lean_total_sites']-report['lean_approved_sites']
run(laser,'build',src,'--release','--lean','--target=native64','--emit-abi',s/'abi',cwd=s)
run('clang','-O3','-std=c11','-ffp-contract=off','-c',s/'abi/port.c','-o',s/'port.o')
if sys.argv[1:]!=['bench']:
    from adapter.audio import audio_source
    joint=s/'joined_audio.lsrk'
    joined=audio_source(body)
    joint.write_text(joined)
    e['audio_audit']=audit(joined)
    e['audio_sha256']=hashlib.sha256(joined.encode()).hexdigest()
    run(laser,'build',joint,'--release','--lean','--target=native64','--emit-abi',s/'audioabi',cwd=s)
    run('clang','-O3','-std=c11','-ffp-contract=off','-c',s/'audioabi/joined_audio.c','-o',s/'joined_audio.o')
    run(laser,'build',joint,'--release','--lean','--target=wasm32','--wasm-shim',here/'oracle/wasm.c','--wasm-ld-arg','-z','--wasm-ld-arg','stack-size=1048576','-o',s/'joined_audio.wasm',cwd=s)
    # Linker padding and section sizes vary across targets. Check the public surface.
    module=run('node','-e',"""const fs=require('fs');
        const m=new WebAssembly.Module(fs.readFileSync(process.argv[1]));
        if(WebAssembly.Module.imports(m).length) throw Error('unexpected Wasm import');
        const names=WebAssembly.Module.exports(m).map(e=>e.name).filter(n=>n.startsWith('laser_ply_')).sort();
        if(!names.length) throw Error('missing player exports');
        console.log(JSON.stringify(names))""",s/'joined_audio.wasm')
    e['audio_wasm_exports']=json.loads(module)
if sys.argv[1:]==['build']:
    run(laser,'build',src,'--release','--lean','--target=wasm32','--wasm-shim',here/'oracle/wasm.c','--wasm-ld-arg','-z','--wasm-ld-arg','stack-size=1048576','-o',s/'port.wasm',cwd=s)
    sys.exit()
# Resolve the complete dependency closure from this invocation. The
# workspace can place rlibs in per-package build directories.
crates=['exact-game-'+name,'exact-game-core','exact-game-audio','exact-game-host']
packages=[crate.replace('-','_') for crate in crates]
messages=run('cargo','build','--offline','--locked','--release','--message-format=json',
             *[arg for crate in crates for arg in ('-p',crate)],cwd=game)
library_dirs=set()
libraries={}
for line in messages.splitlines():
    if not line.startswith('{'): continue
    msg=json.loads(line)
    if msg['reason']!='compiler-artifact': continue
    key=msg['target']['name']
    for filename in map(Path,msg['filenames']):
        if filename.suffix in {'.rlib','.rmeta','.so','.dylib'}:
            library_dirs.add(filename.parent)
        if key in packages and filename.suffix=='.rlib':
            assert filename.is_file(),filename
            libraries[key]=filename
assert set(libraries)==set(packages), (packages,libraries)
e['cargo_artifacts']={key:str(path.relative_to(cargo_target)) for key,path in libraries.items()}
if sys.argv[1:]==['bench']:
    rust('bench',True)
    samples=run(shutil.which('time'),'-l' if sys.platform=='darwin' else '-v',s/'bench')
    print(samples)
    (s/'bench.txt').write_text(samples)
    sys.exit()
rust('generated',True)
generated=run(s/'generated')
print(generated,flush=True)
lines=generated.splitlines()
tag,*values=lines[0].split()
assert tag=='generated' and int(values[0])>=1_000_000
total,*accepted=map(int,values)
entries=['ga_wire','ply_post','ga_bank_decode','ga_bank_decode_plain']
assert len(entries)==len(accepted) and all(0<n<total for n in accepted)
e['differential']={fn:dict(inputs=total,accepted=n,refused=total-n) for fn,n in zip(entries,accepted)}
stock=['cargo','test','--offline','--locked','-p','exact-game-'+name]
if name=='audio-player': stock+=['--features','music']
result=run(*stock,cwd=game)
e['reference_passed']=sum(map(int,re.findall(r'test result: ok\. (\d+) passed;',result)))
assert e['reference_passed']>0
if Path('oracle/harvest.py').exists(): run('python3','oracle/harvest.py')
rust('vectors')
vectors=run(s/'vectors').splitlines()
assert vectors
fresh=s/'vectors.txt'
fresh.write_text('\n'.join(vectors)+'\n')
if fresh.read_bytes()!=Path('oracle/vectors.txt').read_bytes():
    raise SystemExit(f'Rust vectors differ from the committed fixture. Inspect {fresh}')
e['vectors']=len(vectors)
suite=make_suite(vectors)
e['replay_audit']=audit(body+'\n'+suite)
tests=s/'suite.lsrk'
tests.write_text(body+'\n'+suite)
def test(code,negative=False):
    tests.write_text(code+'\n'+suite)
    result=run(laser,'test',tests,'--target=native64','--json',negative=negative,cwd=s)
    try: return checked_tests(result,tests,negative)
    except ValueError: print(result[:1500]);raise
r=test(body)
print(str(r)[:500],flush=True)
assert r['ok'] and r['passed']==len(vectors) and r['failed']==0
assert set(r['arms'])=={'native-o3','native-asan-ubsan','pilot'}
e['test_report_version']=r['test_report_version']
e['completed_suites']=[Path(entry['path']).name for entry in r['entries']]
e['arms']=r['arms']
e['three_arm_passed']=r['passed']
run(laser,'build',tests,'--release','--lean','--target=wasm32','--wasm-shim',here/'oracle/wasm.c','--wasm-ld-arg','-z','--wasm-ld-arg','stack-size=1048576','-o',s/'suite.wasm',cwd=s)
run('node','oracle/wasm.mjs')
e['wasm_passed']=len(vectors)
e['mutations']=[]
for line in Path('oracle/mutations.tsv').read_text().splitlines():
    before,after=line.split('\t')
    before,after=(x.replace(r'\n','\n').replace(r'\t','\t') for x in (before,after))
    assert before in body
    mutated=body.replace(before,after,1)
    tests.write_text(mutated+'\n'+suite)
    out=run(laser,'run',tests,'--entry','run_vectors',negative=True,cwd=s).strip()
    if e['commands'][-1]['exit']==0 and out.isdecimal() and 1<=int(out)<=len(vectors):
        failure=dict(stage='run_vectors',first_vector=int(out))
    elif e['commands'][-1]['exit'] and 'trap' in out.lower():
        failure=dict(stage='run_vectors',trap=True)
    else:
        r=test(mutated,True)
        assert r['failed']>0,(line,str(r)[:500])
        failure=dict(stage='test',failed=r['failed'])
    e['mutations'].append([before,after,failure])
tests.write_text(body+'\n'+suite)
if Path('oracle/adapter/run.py').exists():
    result=run('python3','oracle/adapter/run.py')
    print(result[-1000:])
    e['integration']=json.loads(result.splitlines()[-1])
    assert e['integration'][name]['passed']==e['reference_passed']
(s/'evidence.json').write_text(json.dumps(e,indent=2)+'\n')
