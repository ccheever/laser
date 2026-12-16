"""Derive the published counts only from successful run logs."""
import json,re,platform,sys,os,subprocess
from pathlib import Path
root=Path(sys.argv[1])
crate=Path.cwd().name
def read(name):return (root/name).read_text()
def counts(name):
    return sum(map(int,re.findall(r'test result: ok\. (\d+) passed',read(name))))
def parity(name):
    pairs=re.findall(r': (\d+)/(\d+) passed',read(name))
    assert pairs and all(a==b for a,b in pairs)
    return sum(int(a) for a,b in pairs)
def lean(name):
    v=json.loads(read(name+'.json'))
    assert v['ok']
    return dict(approved=v['lean_approved_sites'],residual=len(v['lean_residuals']),total=v['lean_total_sites'],functions=v['total_fns'])
def compiler_pin():
    revision=os.environ['K_PIN']
    if not re.fullmatch('[0-9a-f]{40}',revision):
        raise SystemExit('Expected a full compiler revision')
    if os.getenv('LASER_PIN',revision)!=revision:
        raise SystemExit('Compiler pins disagree')
    return revision
def suites():
    passed={}
    ignored={}
    package=None
    for line in read('primary.log').splitlines():
        if 'Running ' in line:
            match=re.search(r'/build/exact-game-([a-z0-9-]+)/',line)
            package=match[1].replace('-','_') if match else None
        if 'Doc-tests exact_game_' in line:
            package=line.split('Doc-tests exact_game_')[-1].strip()
        match=re.search(r'test result: ok\. (\d+) passed; 0 failed; (\d+) ignored',line)
        if match:
            assert package
            passed[package]=passed.get(package,0)+int(match[1])
            ignored[package]=ignored.get(package,0)+int(match[2])
    assert sum(passed.values())==counts('primary.log') and all(passed.values())
    return passed,ignored
primary,ignored=suites()
def math_and_generator(checks):
    checks['commands']+=['bash oracle/turn.sh '+crate,'bash oracle/generated.sh']
    checks['libm']=read('libm-version').strip()
    checks['trig']=read('turn.log').splitlines()
    for fn in ('sinf','cosf'):
        assert int(re.search(fn+r', (\d+) exact libm matches',read('turn.log'))[1])>=1_000_000
    checks['generated']=read('generated.log').splitlines()
    for entry in (['parse_exm1_header','decode_exm1_block'] if crate=='music' else ['utf8','find','readout']):
        assert int(re.search('^'+entry+r' (\d+) inputs',read('generated.log'),re.M)[1])>=1_000_000
    skip=read('skip.log')
    assert 'test result: FAILED' in skip
    return re.search(r'skipped (game_\w+)',skip)[1]
e={'rust_pin': 'fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f',
   'rustc':read('rustc-version').strip(),
   'compiler_pin':compiler_pin(),
   'host':platform.system()+' '+platform.release()+' '+platform.machine(),'crate':'exact-game-'+crate,
   'command':'bash check.sh',
   'rungs':{'1':{'commands':['laser verify --lean','laser build --release --target=native64 --lean','laser build --release --target=wasm32 --lean','node oracle/wasm.mjs'],
                 'native64':lean('verification'),'wasm_checks':int(read('wasm.log').split()[0])},
            '2':{'commands':['source oracle/rust.sh','python3 oracle/replay.py','laser test --target=native64','python3 oracle/mutate.py','rustc -O oracle/main.rs && oracle'],
                 'harvest_checks':counts('harvest.log'),'three_arm_tests':parity('replay.log'),
                 'runtime_mutations_rejected':int(read('mutations.log').splitlines()[-1].split()[0]),
                 'native_comparisons':read('oracle.log').splitlines()}}}
w=json.loads(read('wasm.json'))
e['rungs']['1']['wasm_lean']=dict(approved=w['lean_approved'],total=w['lean_total'],residual=w['lean_total']-w['lean_approved'])
checks=e['rungs']['2']
checks['commands'].append('laser test boundaries.lsrk --target=native64')
# The owned file includes two private cases also run by replay.lsrk.
assert parity('boundaries.log')==sum(p.read_text().count('pub fn test_') for p in [Path('owned.lsrk'),Path('oracle/boundaries.lsrk')])
checks['additional_boundary_tests']=Path('oracle/boundaries.lsrk').read_text().count('pub fn test_')
checks['total_three_arm_tests_excluding_controls']=checks['three_arm_tests']+checks['additional_boundary_tests']
checks['audit_mutations_rejected']=len(re.findall('^refused ',read('audit-mutants.log'),re.M))
assert checks['audit_mutations_rejected']==len(Path('oracle/audit_mutations.tsv').read_text().splitlines())
checks['commands'].append('python3 oracle/audit_mutations.py')
checks['total_mutations_rejected']=checks['audit_mutations_rejected']+checks['runtime_mutations_rejected']
e['rungs']['1']['wasm_scope']='Codec, queue, scripted scheduler and growing arena storage.'
assert read('edges-reference.txt')==read('edges-integrated.txt')
checks['edge_records']=len(read('edges-reference.txt').splitlines())
assert checks['edge_records']>=63
refusals=counts('refusals-integrated.log')
assert counts('refusals-reference.log')==refusals>0
assert counts('integration.log')==sum(primary.values())+refusals
e['rungs']['3']={'commands':['bash oracle/integrate.sh','cargo test --release --offline --locked -p exact-game-music -p exact-game-audio-player --features music','cargo test --release --locked --offline -p exact-game-music --test port_refusals','PORT_SKIP_K=1 clock_fault_order (expected failure)'],
                 'passed':counts('integration.log'),'music':primary['music'],'audio_player':primary['audio_player'],'supplementary_refusals':refusals,'adapter':'oracle/adapter/lib.rs','bypass_rejected':math_and_generator(checks)}
# Only credit tests that pass normally and fail at an actual binding.
def cases(log, control=False):
    results={}
    blocks=re.split(r'^ +(?=Running |Doc-tests exact_game_)',read(log),flags=re.M)[1:]
    for block in blocks:
        if block.startswith('Doc-tests '):
            target=block.splitlines()[0].split('exact_game_')[-1].strip()
            binary='doctests'
        else:
            target=re.search(r'/build/exact-game-([a-z0-9-]+)/',block)[1].replace('-','_')
            binary=block.split(' (',1)[0].strip()
        marked=set()
        for name,body in re.findall(r'^---- (.+?) stdout ----\n(.*?)(?=^---- |^failures:|\Z)',block,re.M|re.S):
            if 'K entry disabled by port test' in body and re.search(r'^skipped game_',body,re.M):
                marked.add(name)
        for name,outcome in re.findall(r'^test (.+?) \.\.\. (ok|FAILED)$',block,re.M):
            key=(target,binary,name)
            assert key not in results,key
            results[key]=outcome=='FAILED' and name in marked if control else outcome=='ok'
    return results
positive=cases('primary.log')
if crate=='music':positive.update(cases('refusals-integrated.log'))
control=cases('bypass.log',True)
assert positive.keys()==control.keys() and all(positive.values()),(positive.keys()-control.keys(),control.keys()-positive.keys())
assert len(positive)==sum(primary.values())+(refusals if crate=='music' else 0)
sensitive={key for key,failed in control.items() if failed}
by_package={p:sum(key[0]==p for key in sensitive) for p in primary}
assert all(by_package.values())
if crate=='music':
    assert by_package['music']==primary['music']+refusals
    assert {key[2] for key in sensitive if key[0]=='audio_player'}=={
        'exm1_music_scheduler_mixes_pre_clamp_beside_player_output',
        'music_bridge_renders_combined_player_and_exm1_stream'}
else:
    assert by_package['spatial']>=102 and by_package['steer']>=24,by_package
integration=e['rungs']['3']
integration['commands'].append('PORT_SKIP_K=1 PORT_STOP_AT_ENTRY=1 cargo test --no-fail-fast (expected failures)')
integration['cargo_passes_including_repeats']=integration.pop('passed')
integration['primary_cargo_passes']=primary
for pkg in primary:del integration[pkg]
integration['passed']=len(sensitive)
integration['failed_at_disabled_entry']=by_package
integration['outside_entry_count']=len(positive)-len(sensitive)
integration['count_scope']='Primary cases and music supplements that passed and then failed at a disabled K binding. Excludes repeated spatial drivers.'
entries=json.loads(read('entries.json'))
assert entries['refused']==entries['observed']==len(entries.pop('cases'))>0
integration['single_entry_controls']=entries
integration['commands']+=['python3 oracle/entries.py','PORT_SMALL_LOANS=1 cargo test --release --offline --locked -p exact-game-music','PORT_SKIP_ENTRY=game_music_mix mix_float_classes with K and stock mixer']
assert 'skipped game_music_mix' in read('disabled-mix.log') and 'test result: FAILED' in read('disabled-mix.log')
assert 'test result: ok.' in read('rust-answer.log') and 'skipped game_music_mix' not in read('rust-answer.log')
integration['rust_answer_rejected']='game_music_mix'
assert counts('small-loans.log')==primary['music']+refusals
integration['small_loan_tests']=counts('small-loans.log')
(root/'evidence.json').write_text(json.dumps(e,indent=2)+'\n')
