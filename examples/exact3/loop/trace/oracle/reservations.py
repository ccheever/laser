"""Install the lead's unchanged scheduling adapter for the hourly tests."""
import json,os,re,shutil,subprocess,sys
from pathlib import Path

case='hourly::apple_trace_tests::an_already_booted_simulator_still_needs_a_reservation'

def install(work):
    dest=work/'adapter'
    folder=work/'scheduler'
    folder.mkdir(exist_ok=True)
    shutil.copy('../types.lsrk',folder)
    shutil.copy('../schedule/admission.lsrk',folder)
    args=['build','admission.lsrk','--release','--lean','--emit-abi','abi','--static-lib','libschedule.a','--json']
    out=json.loads(subprocess.check_output([os.environ['LASER'],*args],cwd=folder))
    assert out['ok'] and out['verification_mode']=='lean4'
    shutil.copy('../oracle/adapter/pack.rs',dest/'loop/src/hourly')
    subprocess.run([sys.executable,'-B','../oracle/adapter/install.py',dest,folder,'abi'],check=True)
    return dict(command='laser '+' '.join(args),approved=out['lean_approved'],residual=out['lean_total']-out['lean_approved'])

def start(work,env):
    log=work/'schedule.tsv'
    log.write_text('')
    env['LOOP_LOG']=str(log)

def verify(work,env,output):
    records=[line.split('\t') for line in (work/'schedule.tsv').read_text().splitlines()]
    events=[event for source,event in records if source==case]
    assert events==['defaults','reserved','reserved'],events
    binary=re.search(r'Running unittests src/lib.rs \((.+)\)',output)[1]
    args=[binary,'--exact',case,'--test-threads=1']
    proc=subprocess.run(args,cwd=work/'adapter',env=dict(env,LOOP_BYPASS='reserved_simulator_slots'),
                        text=True,capture_output=True)
    (work/'reservation-bypass.log').write_text(proc.stdout+proc.stderr)
    assert proc.returncode and f'test {case} ... FAILED' in proc.stdout,proc.stdout
    return dict(case=case,calls=events,command='LOOP_BYPASS=reserved_simulator_slots exact_loop_tests --exact '+case+' --test-threads=1',refused=True)
