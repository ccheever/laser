#!/usr/bin/env python3
"""Measure the real scan consumer's complete observable maintenance pipeline."""
from __future__ import annotations
import argparse
import hashlib
import json
import platform
import re
import resource
import statistics
import subprocess
import sys
import time
from datetime import datetime, timezone
from pathlib import Path

HERE=Path(__file__).resolve().parent
COMPLETE=HERE.parent
EXPERIMENT=COMPLETE.parent
ROOT=EXPERIMENT.parents[1]


def digest(path):return hashlib.sha256(Path(path).read_bytes()).hexdigest()
def hashes(paths):return {str(p.resolve()):digest(p) for p in sorted(set(paths)) if p.is_file()}
def canonical(value):return hashlib.sha256(json.dumps(value,sort_keys=True,separators=(',',':')).encode()).hexdigest()


class Runner:
    def __init__(self,out):self.out=out;self.runs=[]
    def invoke(self,command,label,timeout=60):
        start,cpu=time.perf_counter(),resource.getrusage(resource.RUSAGE_CHILDREN)
        process=subprocess.Popen([str(x) for x in command],cwd=ROOT,stdout=subprocess.PIPE,stderr=subprocess.PIPE,text=True)
        try:stdout,stderr=process.communicate(timeout=timeout);code=process.returncode
        except subprocess.TimeoutExpired:process.kill();stdout,stderr=process.communicate();code=124;stderr+='\nTIMEOUT\n'
        after=resource.getrusage(resource.RUSAGE_CHILDREN)
        (self.out/(label+'.stdout')).write_text(stdout);(self.out/(label+'.stderr')).write_text(stderr)
        result={'command':[str(x) for x in command],'pid':process.pid,'label':label,'exit':code,'wall_seconds':time.perf_counter()-start,
                'cpu_seconds':after.ru_utime+after.ru_stime-cpu.ru_utime-cpu.ru_stime,'children_maxrss_highwater':after.ru_maxrss}
        self.runs.append(result)
        print(json.dumps({'command':label,'exit':code,'seconds':result['wall_seconds']}),flush=True)
        return result,stdout
    def require(self,command,label):
        result,stdout=self.invoke(command,label)
        if result['exit']:raise RuntimeError(label+' failed')
        return result,stdout


def generate_tests(rows):
    if len(rows)!=108:raise ValueError('fixture census must be exactly108, no empty/vacuous fixtures')
    seq=lambda xs:'['+', '.join(map(str,xs))+']'
    lines=['#[profile(systems)]','test "real Snapback scan range integer port matches original application source fixtures" {']
    for r in rows:
        args=', '.join([seq(r['prefix']),str(r['low']),str(r['high'])])
        interval='None' if r['interval'] is None else 'Some(('+seq(r['interval'][0])+', '+seq(r['interval'][1])+'))'
        lines.append(f'  assert scan_range_gte_lt({args}) == {interval}')
        lines.append('  assert scan_contains('+args+', '+str(r['number'])+', '+seq(r['suffix'])+') == '+str(r['contains']).lower())
    return '\n'.join([*lines,'}'])+'\n'


def extract_consumer(runner,bridge,package,label):
    result,stdout=runner.invoke([bridge,package/'codec.lsr',package/'scan.lsr'],label)
    if result['exit']:return result,None
    ast=json.loads(stdout)
    ast['source']={'path':str((package/'scan.lsr').resolve()),'sha256':digest(package/'scan.lsr')}
    ast['codec_sha256']=digest(package/'codec.lsr')
    ast['ir_sha256']=canonical(ast)
    path=runner.out/(label+'.ir.json');path.write_text(json.dumps(ast,indent=2)+'\n')
    return result,path


def read_fresh(path,run):
    if run['exit'] or not path.is_file():return {'all_proved':False,'status':'failed-process'}
    try:return json.loads(path.read_text())
    except (OSError,ValueError):return {'all_proved':False,'status':'malformed-report'}


def variant_sources(original):
    lower='''  let mut lower = prefix.to_list()
  encode([Value.Int(low)], lower)
  if lo < lower {
    lo = lower
  }
'''
    upper='''  let mut upper = prefix.to_list()
  encode([Value.Int(high)], upper)
  if upper < hi {
    hi = upper
  }
'''
    if lower+upper not in original:raise ValueError('baseline consumer shape changed')
    rename=original
    for a,b in [('low','lower_limit'),('high','upper_limit'),('lo','start'),('hi','stop'),('key','encoded_key')]:rename=re.sub(r'\b'+a+r'\b',b,rename)
    early=original.replace('''  if lo < hi {
    Some((lo, hi))
  } else {
    None
  }
''','''  if lo >= hi {
    return None
  }
  Some((lo, hi))
''')
    return {'baseline':original,'rename':rename,'reorder-independent-bounds':original.replace(lower+upper,upper+lower),'reverse-empty-condition':original.replace('''  if lo < hi {
    Some((lo, hi))
  } else {
    None
  }
''','''  if !(lo < hi) {
    None
  } else {
    Some((lo, hi))
  }
'''),'unsupported-early-return':early,
            'wrong-upper-value':original.replace('encode([Value.Int(high)], upper)','encode([Value.Int(low)], upper)'),
            'wrong-lower-max':original.replace('if lo < lower','if lower < lo'),
            'unsupported-suffix-effect':original.replace('key.push(byte)','key.push(255)'),
            'unsupported-extra-effect':original.replace('hi.push(255)','hi.push(255)\n  lo.push(0)'),
            'wrong-shadowed-lower':original.replace('  if lo < lower {\n    lo = lower','  if lo < lower {\n    let mut lo = prefix.to_list()\n    lo = lower'),
            'wrong-empty-suffix-condition':original.replace('  match range {','  let prefix_guard = prefix.to_list()\n  let mut suffix_guard = prefix.to_list()\n  for guard_byte in suffix {\n    suffix_guard.push(guard_byte)\n  }\n  match range {').replace('!(key < lo) && key < hi','!(key < lo) && key < hi && prefix_guard < suffix_guard'),
            'wrong-short-circuit-write':original.replace('    lo = lower','    let ignored = false && {\n      lo = lower\n      true\n    }'),
            'wrong-nested-return-operand':original.replace('!(key < lo) && key < hi','!(key < lo) && !{ return !(key < hi) }'),
            'unsupported-composite-collections':original.replace('  hi.push(255)','  hi.push(255)\n  let (saved_lo, saved_hi) = (prefix.to_list(), prefix.to_list())'),
            'wrong-duplicate-some':original.replace('  match range {','  match range {\n    Some((bad_lo, bad_hi)) => if key < bad_hi { false } else { false },'),
            'wrong-duplicate-none':original.replace('    None => false,','    None => true,\n    None => false,')}



def main():
    p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);args=p.parse_args()
    out=args.output.resolve()
    if out.exists() and any(out.iterdir()):p.error('output must be fresh or empty')
    out.mkdir(parents=True,exist_ok=True);runner=Runner(out)
    started=time.perf_counter();start_utc=datetime.now(timezone.utc).isoformat()
    report={'schema':'laser-real-reuse-cost-v1','start_utc':start_utc,'platform':platform.platform(),'python':sys.version,
            'runs':runner.runs,'trials':[],'controls':{},'unmeasured':['human hours','per-route authoring effort','per-route model calls/tokens','hardware-cold filesystem state'],
            'timing_labels':'fresh-build means a new target directory; fresh-process means Python restarted; warm means same machine and build artifacts, not a persistent solver',
            'cost_scope':'automated wall/CPU/RSS/logs, fresh build, type/Pilot checks, actual-source fixtures, extraction, full library proving, caller proving, controls; engineering/review labor reported separately'}
    input_paths=[*HERE.glob('*.py'),*HERE.glob('*.rs'),*HERE.glob('*.json'),*HERE.glob('*.jsonl'),*HERE.glob('bridge/src/*.rs'),HERE/'bridge/Cargo.toml',HERE/'bridge/Cargo.lock',*HERE.glob('consumer/*'),
                 COMPLETE/'proofs.py',COMPLETE/'semantics.py',EXPERIMENT/'bridge/extract.py',*list((EXPERIMENT/'bridge/src').glob('*.rs')),
                 *list((ROOT/'crates').glob('*/src/**/*.rs')),*list((ROOT/'crates').glob('*/Cargo.toml')),ROOT/'std/prelude.lsr',ROOT/'target/debug/laser',ROOT/'Cargo.toml',ROOT/'Cargo.lock']
    report['inputs_before']=hashes(input_paths)
    try:
        runner.require(['cargo','build','--manifest-path',EXPERIMENT/'bridge/Cargo.toml'],'setup-complete-bridge-warm-build')
        fresh_target=out/'fresh-build/target'
        build,unused=runner.require(['cargo','build','--manifest-path',HERE/'bridge/Cargo.toml','--target-dir',fresh_target],'setup-reuse-bridge-fresh-build')
        bridge=fresh_target/'debug/reuse-bridge'
        runner.require(['cargo','build','--manifest-path',HERE/'bridge/Cargo.toml','--target-dir',fresh_target],'setup-reuse-bridge-warm-build')
        provenance=json.loads((HERE/'provenance.json').read_text())
        if digest(HERE/'upstream_key.rs')!=provenance['source']['snapback4/crates/snapback4-core/src/key.rs'] or digest(HERE/'upstream_scan_range.rs')!=provenance['scan_range_slice']['sha256']:raise ValueError('frozen upstream source hashes changed')
        native=fresh_target/'upstream-fixture'
        runner.require(['rustc','--edition=2024',HERE/'upstream_fixture.rs','-o',native],'setup-original-application-compile')
        fixture_run,fixture_text=runner.require([native],'setup-original-application-fixtures')
        if fixture_text!=(HERE/'fixtures.jsonl').read_text():raise ValueError('original application output differs from committed fixtures')
        rows=[json.loads(line) for line in fixture_text.splitlines()];tests=generate_tests(rows)
        report['fixture_cases']=len(rows);report['fixture_sha256']=digest(HERE/'fixtures.jsonl')
        scan=(HERE/'consumer/scan.lsr').read_text();codec=(ROOT/'examples/key_encoder/codec.lsr').read_text()
        sources=variant_sources(scan);libraries={}
        cases=[('baseline',17),('baseline',29),('baseline',43),('rename',17),('reorder-independent-bounds',17),('reverse-empty-condition',17),('codec-rename',17),('codec-reassociate',17)]
        # Alternate route order; baseline seeds precede edits so the shared setup
        # and exact library reuse are visible, not charged invisibly to reuse.
        for index,(name,seed) in enumerate(cases):
            label=name+'-'+str(seed);package=out/label;package.mkdir()
            source=sources.get(name,scan)
            code=codec
            if name=='codec-rename':code=re.sub(r'\bshift\b','shift_bits',codec)
            if name=='codec-reassociate':code=codec.replace('((7 - i) * 8)','(56 - i * 8)')
            (package/'codec.lsr').write_text(code);(package/'scan.lsr').write_text(source);(package/'tests.lsr').write_text(tests);(package/'package.json').write_bytes((HERE/'consumer/package.json').read_bytes())
            check,_=runner.require([ROOT/'target/debug/laser','check',package],label+'-type-check')
            pilot,_=runner.require([ROOT/'target/debug/laser','test',package],label+'-pilot-fixtures')
            extraction,consumer_ir=extract_consumer(runner,bridge,package,label+'-consumer-extract')
            if consumer_ir is None:raise RuntimeError('consumer extraction failed')
            code_hash=digest(package/'codec.lsr')
            fresh_library=code_hash not in libraries
            if fresh_library:
                extraction_run,ir_text=runner.require([sys.executable,EXPERIMENT/'bridge/extract.py','--complete',package/'codec.lsr'],label+'-library-extract')
                ir_path=out/(label+'-library.ir.json');ir_path.write_text(ir_text)
                library_path=out/(label+'-library.json')
                library_run,_=runner.require([sys.executable,COMPLETE/'proofs.py','--ir',ir_path,'--output',library_path,'--seed',seed,'--timeout-ms','10000'],label+'-library-prove')
                library=read_fresh(library_path,library_run)
                if len(library.get('goals',[]))!=7 or any(g['status']!='proved' for g in library['goals']):raise RuntimeError('complete library is not proved')
                library['dependency_hashes']=hashes([COMPLETE/'proofs.py',COMPLETE/'semantics.py',EXPERIMENT/'bridge/extract.py',
                    *list((EXPERIMENT/'bridge/src').glob('*.rs')),*list((ROOT/'crates').glob('*/src/**/*.rs')),
                    *list((ROOT/'crates').glob('*/Cargo.toml')),EXPERIMENT/'bridge/Cargo.toml',EXPERIMENT/'bridge/Cargo.lock',
                    EXPERIMENT/'bridge/target/debug/codec-bridge',ROOT/'Cargo.toml',ROOT/'Cargo.lock',ROOT/'std/prelude.lsr'])
                library_path.write_text(json.dumps(library,indent=2)+'\n')
                libraries[code_hash]=(ir_path,library_path)
            ir_path,library_path=libraries[code_hash]
            trial={'name':name,'seed':seed,'library_cache_hit':not fresh_library,'shared_caller_maintenance_seconds':check['wall_seconds']+pilot['wall_seconds']+extraction['wall_seconds'],
                   'source_sha256':digest(package/'scan.lsr'),'codec_sha256':code_hash,'routes':{}}
            for route in (['direct','reuse'] if index%2==0 else ['reuse','direct']):
                proof_path=out/(label+'-'+route+'.json')
                invocation,_=runner.invoke([sys.executable,HERE/'prove.py','--ir',ir_path,'--consumer-ir',consumer_ir,'--source',package/'scan.lsr','--codec',package/'codec.lsr','--library',library_path,'--route',route,'--seed',seed,'--output',proof_path],label+'-'+route)
                result=read_fresh(proof_path,invocation)
                trial['routes'][route]={'process':invocation,'all_proved':result.get('all_proved',False),'proof_wall_seconds':result.get('wall_seconds'),'caller_query_seconds':sum(q['wall_seconds'] for q in result.get('queries',[]) if q['name'].startswith('consumer.')),
                                        'query_bytes':sum(q.get('smt2_bytes',0) for q in result.get('queries',[]))}
            report['trials'].append(trial)
        baseline_package=out/'baseline-17';ir_path,library_path=libraries[digest(baseline_package/'codec.lsr')]
        for name in ['wrong-upper-value','wrong-lower-max','wrong-shadowed-lower','wrong-empty-suffix-condition','wrong-short-circuit-write','wrong-nested-return-operand','wrong-duplicate-some','wrong-duplicate-none','unsupported-early-return','unsupported-composite-collections','unsupported-suffix-effect','unsupported-extra-effect']:
            package=out/name;package.mkdir()
            for file in ['codec.lsr','tests.lsr','package.json']:(package/file).write_bytes((baseline_package/file).read_bytes())
            (package/'scan.lsr').write_text(sources[name])
            pilot,_=runner.invoke([ROOT/'target/debug/laser','test',package],name+'-pilot')
            extracted,consumer_ir=extract_consumer(runner,bridge,package,name+'-extract')
            control={'pilot_detected':pilot['exit']!=0,'extraction_exit':extracted['exit'],'routes':{}}
            if consumer_ir:
                for route in ['direct','reuse']:
                    output=out/(name+'-'+route+'.json')
                    invocation,_=runner.invoke([sys.executable,HERE/'prove.py','--ir',ir_path,'--consumer-ir',consumer_ir,'--source',package/'scan.lsr','--codec',package/'codec.lsr','--library',library_path,'--route',route,'--output',output],name+'-'+route)
                    result=json.loads(output.read_text()) if output.is_file() else {}
                    control['routes'][route]={'exit':invocation['exit'],'all_proved':result.get('all_proved',False),'status':result.get('status'),'queries':{q['name']:q['status'] for q in result.get('queries',[])}}
            control['classification']='semantic defect' if name.startswith('wrong-') else 'unsupported edit; fixtures may preserve claimed behavior'
            proof_rejected=extracted['exit']!=0 or bool(control['routes']) and all(not v['all_proved'] for v in control['routes'].values())
            control['detected']=proof_rejected and (control['pilot_detected'] if name.startswith('wrong-') else True)
            report['controls'][name]=control
        # Copying a prior AST onto a changed consumer must fail before proving.
        _,baseline_ir=extract_consumer(runner,bridge,baseline_package,'stale-consumer-original-extract')
        stale_output=out/'stale-consumer.json'
        stale,_=runner.invoke([sys.executable,HERE/'prove.py','--ir',ir_path,'--consumer-ir',baseline_ir,'--source',out/'wrong-upper-value/scan.lsr','--codec',baseline_package/'codec.lsr','--library',library_path,'--route','reuse','--output',stale_output],'stale-consumer-reject')
        stale_report=json.loads(stale_output.read_text())
        report['controls']['stale-consumer']={'detected':stale['exit']!=0 and not stale_report['all_proved'],'status':stale_report.get('status')}
        # Evidence validation controls do not alter the actual frozen tools.
        baseline_library=json.loads(library_path.read_text())
        faulty={}
        stale_tool=json.loads(json.dumps(baseline_library));first=next(iter(stale_tool['dependency_hashes']));stale_tool['dependency_hashes'][first]='0'*64;faulty['stale-library-tool-manifest']=stale_tool
        missing=json.loads(json.dumps(baseline_library));missing['queries']=[q for q in missing['queries'] if q['name']!='G04.order-iff'];faulty['missing-library-order-query']=missing
        artifact=json.loads(json.dumps(baseline_library));artifact['query_artifact']['sha256']='0'*64;faulty['stale-library-query-artifact']=artifact
        for name,broken in faulty.items():
            broken_path=out/(name+'-input.json');broken_path.write_text(json.dumps(broken,indent=2)+'\n');result_path=out/(name+'.json')
            command,_=runner.invoke([sys.executable,HERE/'prove.py','--ir',ir_path,'--consumer-ir',baseline_ir,'--source',baseline_package/'scan.lsr','--codec',baseline_package/'codec.lsr','--library',broken_path,'--route','reuse','--output',result_path],name)
            result=json.loads(result_path.read_text()) if result_path.is_file() else {}
            report['controls'][name]={'detected':command['exit']!=0 and not result.get('all_proved',False),'status':result.get('status'),'error':result.get('error')}
        renamed=out/'codec-rename-17';renamed_ir,renamed_library=libraries[digest(renamed/'codec.lsr')]
        _,renamed_consumer=extract_consumer(runner,bridge,renamed,'stale-library-new-source-extract');stale_library_output=out/'stale-library-source.json'
        command,_=runner.invoke([sys.executable,HERE/'prove.py','--ir',renamed_ir,'--consumer-ir',renamed_consumer,'--source',renamed/'scan.lsr','--codec',renamed/'codec.lsr','--library',library_path,'--route','reuse','--output',stale_library_output],'stale-library-source-reject')
        result=json.loads(stale_library_output.read_text()) if stale_library_output.is_file() else {}
        report['controls']['stale-library-source']={'detected':command['exit']!=0 and not result.get('all_proved',False),'status':result.get('status'),'error':result.get('error')}
        report['success']=all(t['routes'][r]['all_proved'] for t in report['trials'] for r in ['direct','reuse']) and all(c['detected'] for c in report['controls'].values())
    except (RuntimeError,ValueError,KeyError,OSError) as error:report.update(success=False,error=str(error))
    report['inputs_after']=hashes(input_paths)
    report['input_drift']={path:{'before':value,'after':report['inputs_after'].get(path)} for path,value in report['inputs_before'].items() if report['inputs_after'].get(path)!=value}
    if report['input_drift']:report['success']=False
    report['total_wall_seconds']=time.perf_counter()-started;report['finish_utc']=datetime.now(timezone.utc).isoformat()
    report['automated_command_count']=len(runner.runs)
    baseline=[t for t in report['trials'] if t['name']=='baseline']
    report['baseline_summary']={route:{'median_fresh_process_seconds':statistics.median(t['routes'][route]['process']['wall_seconds'] for t in baseline),
                                      'median_caller_query_seconds':statistics.median(t['routes'][route]['caller_query_seconds'] for t in baseline)} for route in ['direct','reuse']} if baseline else {}
    (out/'summary.json').write_text(json.dumps(report,indent=2)+'\n')
    print(json.dumps({'success':report['success'],'summary':str(out/'summary.json'),'seconds':report['total_wall_seconds'],'error':report.get('error')}))
    return 0 if report['success'] else 2

if __name__=='__main__':raise SystemExit(main())
