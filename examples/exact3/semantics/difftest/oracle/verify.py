"""Adapter integration and independent stock-oracle capture."""
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
from combined import stage, groups
import overlay
import parity

cargo = ['cargo','test','--offline','--locked','--profile','host-dev']
units = ['rng','state_path','census','mirror']

def build_all(run, build):
    source = build/'dt.lsrk'
    stage(build,groups(),{}).rename(source)
    r=json.loads(run(os.environ['LASER'],'build',source,'--release','--lean','--emit-abi',
                      build/'abi','--static-lib',build/'libdt.a','--json'))
    assert r['ok'] and r['verification_mode']=='lean4'
    return dict(approved=r['lean_approved'],residual=r['lean_total']-r['lean_approved'])

def capture(run,build):
    overlay.install(build,False)
    text=run(*cargo,'-p','contract-difftest','--lib','--','--exact','dt_harvest','--nocapture',
             cwd=overlay.work).decode()
    counts={name:int(n) for name,n in re.findall(r'DT_COUNT (\w+) (\d+)',text)}
    assert len(counts)==6 and min(counts.values())>=1_000_000
    counts['adapter_bypasses']=int(re.search(r'DT_BYPASS (\d+)',text).group(1))
    counts['rust_substitutions']=int(re.search(r'DT_SUBSTITUTIONS (\d+)',text).group(1))
    assert counts['adapter_bypasses']==counts['rust_substitutions']==16
    counts['captured'] = {name:int(n) for name,n in re.findall(r'DT_CAPTURE (\w+) (\d+)',text)}
    assert set(counts['captured']) == {'reasons','steps','items'}
    sidecars=re.search(r'DT_SIDECARS (\d+) (\d+) (\d+)',text)
    counts['sidecars']=dict(zip(['files','paired','checks'],map(int,sidecars.groups())))
    programs=re.search(r'DT_PROGRAMS (\d+) (\d+) (\d+)',text)
    counts['programs']=dict(zip(['cases','errors','checks'],map(int,programs.groups())))
    counts['vectors'] = {}
    for name in units[1:]:
        data=(build/(name+'.json')).read_bytes()
        assert data==Path('oracle',name+'.json').read_bytes(), f'{name} vectors changed'
        counts[name+'_sha256']=hashlib.sha256(data).hexdigest()
        v=json.loads(data)
        if name=='state_path':
            counts['vectors'].update(items=len(v['items']), paths=len(v['paths']))
        if name=='mirror':
            counts['vectors'].update(traces=len(v), packets=sum(map(len,v)))
        if name=='census':
            counts['vectors'].update(reasons=len(v['classes']), observations=len(v['observations']))
    return counts

def setup_env(build):
    real=shutil.which('bun')
    assert real
    os.environ['DT_BUN']=real
    shutil.copy2('oracle/fixture_bun.py',build/'bun')
    os.environ['PATH']=str(build)+os.pathsep+os.environ['PATH']
    os.environ['LEAN_NUM_THREADS']='1'
    os.environ['ELAN_NO_UPDATE_CHECK']='1'
    os.environ['DIFFTEST_JOBS']='2'
    os.environ['RUST_TEST_THREADS']='2'

def fresh_gate(run, build, arm):
    """Derive in memory, compare with the committed record and never refresh it."""
    track=build/('calls-'+arm+'-derive')
    track.mkdir()
    os.environ['DT_HITS']=str(track)
    print('Running',arm,'gate --record',flush=True)
    job=run('cargo','run','--offline','--locked','--profile','host-dev','-p','contract-difftest',
            '--bin','difftest','--','gate','--record',cwd=overlay.work,suite=True)
    result=dict(exit=job.returncode,output=job.stdout.decode(errors='replace').strip())
    if arm=='adapter':
        result['calls']=sorted(p.name for p in track.iterdir())
    if job.returncode:
        result['error']=job.stderr.decode(errors='replace')[-2500:]
    print(arm,'gate --record',result,flush=True)
    return result

def cli(run, build, arm):
    """Compare the real binary on a runner-only walk and argument failures."""
    print('Running',arm,'CLI',flush=True)
    track=build/('calls-'+arm+'-cli')
    track.mkdir()
    os.environ['DT_HITS']=str(track)
    result=run('cargo','build','--offline','--locked','--profile','host-dev','-p','contract-difftest',
               '--bin','difftest','--message-format=json',cwd=overlay.work,suite=True)
    if result.returncode:
        return {'cases':[],'error':result.stderr.decode(errors='replace')[-2500:],'calls':[]}
    artifacts=(json.loads(line) for line in result.stdout.splitlines())
    exe=next(Path(item['executable']) for item in artifacts
             if item.get('executable') and item['target']['name']=='difftest')
    results=[]
    elapsed=[]
    for args in [
        ['verify','semantics/corpus/counter.contract','--runner-only','--walks','2','--steps','8',
         '--confirm','0','--walk-seed','0x1234'],
        ['verify','--walks','18446744073709551616'],
        ['verify','file','--prove'],
        ['verify','--unknown'],
        ['--help'],
        ['random','--seed','-1'], ['lowering','--batch'], ['numbers','--batch','2'],
        ['arith','--count','18446744073709551616'], ['types','--seed',''],
        ['expansion','some-dir','--bad'], ['quick','--base'], ['show','0x1'],
        ['show','+7','extra']]:
        proc=run(exe,*args,cwd=overlay.work,suite=True)
        text=proc.stdout.decode()
        # Save wall times separately and compare every other field verbatim.
        def timing(m):
            elapsed.append(m[2])
            return m[1]+'<elapsed>'
        text=re.sub(r'(?m)(^runner: |; runner |; semantics )(\d+\.\d{3}s)(?=;)',timing,text)
        text=re.sub(r'(?m)^(  suggestions: .*; precision )(\d+\.\d{6}s)$',timing,text)
        results.append(dict(args=args,exit=proc.returncode,stdout=text,stderr=proc.stderr.decode()))
    return dict(cases=results,elapsed=elapsed,calls=sorted(p.name for p in track.iterdir()))

def stream_api(run,build):
    # The generator and walk now draw entirely in K. Exercise the public
    # weighted entry through the crate as well as through its isolated ABI.
    track=build/'calls-stream-api'
    track.mkdir()
    os.environ['DT_HITS']=str(track)
    example=overlay.crate/'examples/dt_stream_probe.rs'
    example.parent.mkdir(exist_ok=True)
    assert not (overlay.original.parent/'examples'/example.name).exists()
    example.write_text('use contract_difftest::rng;\n'+Path('oracle/rng.rs').read_text())
    try:
        job=run('cargo','run','--offline','--locked','--profile','host-dev','-p','contract-difftest',
                '--example','dt_stream_probe',cwd=overlay.work,suite=True)
    finally:
        example.unlink()
    calls=sorted(p.name for p in track.iterdir())
    result=dict(exit=job.returncode,streams=len(job.stdout.splitlines()),calls=calls,
                sha256=hashlib.sha256(job.stdout).hexdigest(),
                matched=job.stdout==Path('oracle/rng.tsv').read_bytes())
    if job.returncode:
        result['error']=job.stderr.decode(errors='replace')[-2500:]
    print('Public RNG adapter',result,flush=True)
    return result

def integrated(run,build):
    overlay.install(build,True)
    setup_env(build)
    # The stock generators use one worker per available CPU.
    if hasattr(os,'sched_getaffinity'):
        cpus = sorted(os.sched_getaffinity(0))
        if len(cpus)>2:
            os.sched_setaffinity(0,cpus[:2])
    results={'ok':True, 'adapter':{}, 'stock':{}}
    def suite(package, arm, extra=()):
        key=package
        if extra and extra[-1]=='--test-threads=1':
            key+='-ignored'
        elif extra:
            key+='-lean-gate' if extra[-1].startswith('gate::') else '-lean-paths'
        print('Running',arm,key,flush=True)
        track=build/('calls-'+arm+'-'+key)
        track.mkdir()
        os.environ['DT_HITS']=str(track)
        out=run(*cargo,'-p',package,'--no-fail-fast',*extra,cwd=overlay.work,suite=True)
        text=out.stdout.decode(errors='replace')
        data=parity.record(text,out.returncode)
        if not data['complete']:
            results['ok']=False
        if arm=='stock':
            same=parity.matches(results['adapter'][key],data)
            results['parity'][key]=dict(matched=same,
                negative_controls=parity.controls(data) if data['complete'] else 0)
            if not same:
                results['ok']=False
        if key.endswith('-ignored'):
            data['cases']=dict(re.findall(r'^test (.+?) \.\.\. (ok|FAILED)$',text,re.M))
        if package=='contract-difftest' and not extra:
            data['recorded_gate']=bool(re.search(
                r'^test recorded_gate_agrees_with_the_lean_observations \.\.\. ok$',text,re.M))
            if not data['recorded_gate']:
                results['ok']=False
        if arm=='adapter':
            data['calls']=sorted(p.name for p in track.iterdir())
        if out.returncode:
            errors=re.findall(r'---- (.*?) stdout ----\n(.*?)\n\nfailures:',text,re.S)
            data['output']=[re.sub(r' \(\d+\) panicked at',' panicked at',s.strip()) for _,s in errors]
            if not errors:
                data['output']=[out.stderr.decode(errors='replace')[-3000:]]
        results[arm][key]=data
        print(arm,key,data,flush=True)
        return data

    packages=['contract-difftest','exact-core-difftest']
    checks=[(p,()) for p in packages]
    # Include the upstream opt-in test of the state paths on live Lean.
    checks.append((packages[0],('--lib','--','--ignored','--exact',
                               'observe_tests::state_paths_match_on_runner_and_lean_observations')))
    checks.append((packages[0],('--lib','--','--ignored','--exact',
                               'gate::tests::hourly_refuses_edited_expectations_without_writing')))
    # Report the full opt-in suite separately, including stock failures.
    checks.append((packages[0],('--lib','--','--ignored','--test-threads=1')))
    results['parity']={}
    paired=[checks[0],checks[-1]]
    for p,args in checks:
        data=suite(p,'adapter',args)
        if (p,args) not in paired and (data['exit'] or data['failed'] or not data['passed']):
            results['ok']=False
        if not data['calls']:
            results['ok']=False
    expected={'dt_quick_change','dt_quick_area','dt_walk_pick','dt_walk_draw','dt_verify_list','dt_verify_files',
              'dt_exp_verdict','dt_digest_init','dt_digest_add','dt_digest_hex','dt_property_step','dt_property_clock','dt_suggest_frame','dt_property_action',
              'dt_launch_key','dt_mutation_clock','dt_script_holds','dt_script_delivered',
              'dt_observe_next','dt_oracle_hash','dt_gen_choice','dt_gen_names',
              'dt_gen_nav_table','dt_gen_nav_derive','dt_gen_nav_step','dt_gen_nav_render',
              'dt_gen_note','dt_gen_wrote','dt_gen_join','dt_gen_stale','dt_gen_readable','dt_gen_lets',
              'dt_rng_new','dt_rng_next_u64','dt_rng_below','dt_rng_chance','dt_rng_pick',
              'dt_rng_range','dt_rng_weighted','dt_state_value','dt_state_item',
              'dt_refusal_class','dt_census_observe','dt_census_passed',
              'dt_mirror_apply','dt_mirror_test_id','dt_mirror_preorder',
              'dt_shrink','dt_shrink_groups','dt_compare','dt_compare_flatten',
              'dt_seed_of','dt_omitted_at','dt_compare_suffix','dt_chunks',
              'dt_sidecar_path','dt_sidecar_load','dt_gate_hash','dt_gate_program',
              'dt_gate_order','dt_gate_frame','dt_gate_piece','dt_gate_header','dt_gate_checksum','dt_gate_input',
              'dt_gate_same','dt_gate_publish','dt_gate_mode','dt_gate_walk',
              'dt_batch_label','dt_prepare','dt_directory','dt_corpus','dt_corpus_key','dt_corpus_variant','dt_expectations_on'}
    seen=results['adapter'][packages[0]]['calls']
    streams=stream_api(run,build)
    results['stream_api']=streams
    required={name for name in expected if name.startswith('dt_rng_')}
    results['missing_calls']=sorted(required.difference(streams['calls']))
    # Only weighted lost its last public caller when walk moved into K.
    # Require all other completed calls specifically in the default suite.
    results['missing_calls']+=sorted((expected-{'dt_rng_weighted'}).difference(seen))
    if streams['exit'] or not streams['matched']:
        results['ok']=False
    scheduler={'dt_lean_split','dt_batch_plan','dt_batch_claim','dt_batch_range','dt_batch_slots','dt_batch_result'}
    live=results['adapter'][packages[0]+'-lean-paths']['calls']
    results['missing_calls']+=sorted(scheduler.difference(live))
    derivation=fresh_gate(run,build,'adapter')
    results['fresh_gate']={'adapter':derivation}
    results['missing_calls']+=sorted({'cli_string','dt_cli_route','dt_record_next','dt_gate_hash','dt_gate_piece','dt_gate_header','dt_gate_checksum','dt_gate_same'}.difference(derivation['calls']))
    if results['missing_calls'] or 'dt_rng_new' not in results['adapter'][packages[1]]['calls']:
        results['ok']=False
    results['cli']={'adapter':cli(run,build,'adapter')}
    observed=results['cli']['adapter']
    results['missing_calls']+=sorted({'dt_cli_route','dt_cli_verify','dt_cli_trial','dt_cli_show','dt_quick_base','dt_receipt_names','dt_receipt_command'}.difference(observed['calls']))
    if results['missing_calls'] or [r['exit'] for r in observed['cases']]!=[0,2,2,2,0]+[2]*8+[0]:
        results['ok']=False
    if derivation['exit']:
        results['ok']=False
    overlay.stock()
    for p,args in paired:
        suite(p,'stock',args)
    if derivation['exit']:
        results['fresh_gate']['stock']=fresh_gate(run,build,'stock')
    results['suites_green']=all(d['complete'] and not d['failed']
                                for d in results['adapter'].values())
    print('Named suite comparisons',results['parity'],'all green',results['suites_green'],flush=True)
    results['cli']['stock']=cli(run,build,'stock')
    if observed['cases']!=results['cli']['stock']['cases']:
        results['ok']=False
    return results
