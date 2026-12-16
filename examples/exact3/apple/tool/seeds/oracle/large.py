"""Native width tests require a 64-bit host and substantial memory."""
import os, platform, re, shutil, subprocess, tempfile
from bench import prepare_benchmark
from bootstrap import w

def compare(rust,proof):
    project=prepare_benchmark(rust)
    shutil.copyfile('oracle/large.rs',project/'src/main.rs')
    env=dict(os.environ,SEEDS_WORK=str(w),CARGO_TARGET_DIR=str(w/'quick'))
    cmd=['cargo','rustc','--locked','--offline','--release','--manifest-path','bench/Cargo.toml',
         '--bin','exact-apple-tool','--','-L',f'native={w}','-l','static=seeds']
    subprocess.run(cmd,cwd=w,env=env,check=True)
    mac=platform.system()=='Darwin'
    timer=env.get('SEEDS_TIME') or shutil.which('time')
    with tempfile.TemporaryDirectory(dir=w) as folder:
        p=subprocess.run([timer,'-l' if mac else '-v',w/'quick/release/exact-apple-tool'],
                         cwd=folder,capture_output=True,text=True,timeout=900)
    print(p.stdout,p.stderr,flush=True)
    p.check_returncode()
    peak=re.search(r'(\d+)\s+maximum resident set size' if mac else r'Maximum resident set size .*?:\s*(\d+)',p.stderr)
    results={k:int(v) for k,v in (line.split() for line in p.stdout.splitlines())}
    assert results['registry_field_bytes']==1<<32 and results['staged_input_bytes']>1<<32
    assert results['source_bytes']>results['output_bytes']>1<<32 and results['refusal_bytes']>0
    return dict(command='./check.sh large',build=' '.join(cmd).replace(str(w),'$SEEDS_WORK'),
                compiler=env['K_PIN'],rust=env['EXACT3_PIN'],host=platform.platform(),
                rustc=subprocess.check_output(['rustc','--version'],text=True).strip(),
                source_hash=proof['sha256'],peak_process_bytes=int(peak[1])*(1 if mac else 1024),
                equal_to_rust=results)
