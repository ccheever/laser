"""Measure a complete optimized build script invocation using a check workspace."""
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time
from reference import grammar_flags
from products import compare_api

work=Path(sys.argv[1]).resolve()
rust=Path(os.environ['RUST_TREE']).resolve()
overlay=work/'workspace/plan'
src=Path(__file__).resolve().parent
out=Path(tempfile.mkdtemp(prefix='build-pairs-',dir=work))
env=dict(os.environ,SCHEMA_BINDINGS=str(work/'rowsabi/rows.rs'),
         CARGO_PROFILE_RELEASE_BUILD_OVERRIDE_OPT_LEVEL='3',CARGO_PROFILE_RELEASE_LTO='false')
env['CARGO_ENCODED_RUSTFLAGS']='\x1f'.join(filter(None,[env.get('CARGO_ENCODED_RUSTFLAGS'),'-Cembed-bitcode=yes']))
cargo=subprocess.check_output(['cargo','test','--release','--offline','--locked','-p','exact-plan',
    '--test','digest','--message-format=json'],cwd=rust,text=True,env=env)
rustc=subprocess.check_output(['rustup','which','rustc'],cwd=rust,text=True).strip()
def compile_unit(*args):
    subprocess.run([rustc,'--edition=2021','-Copt-level=3','-Ccodegen-units=1','-L'+str(work),*args],
                   cwd=out,env=env,check=True)
compile_unit('--crate-type=rlib','--crate-name=schema_rows',src/'adapter/rows.rs','-lstatic=rows','-o','libhost.rlib')
compile_unit('-Clto=thin',rust/'plan/build.rs',*grammar_flags(cargo),'-o','stock')
compile_unit('-Clto=thin',overlay/'build.rs','--extern=schema_rows='+str(out/'libhost.rlib'),'-o','hosted')
for kind in ['stock','hosted']:
    (out/(kind+'-out')).mkdir()

def invoke(kind):
    dest=out/(kind+'-out')
    for f in dest.iterdir():
        f.unlink()
    start=time.perf_counter_ns()
    with subprocess.Popen([out/kind],cwd=rust/'plan',stdout=subprocess.DEVNULL,
                          env=dict(env,OUT_DIR=str(dest))) as proc:
        _,status,usage=os.wait4(proc.pid,0)
        elapsed=time.perf_counter_ns()-start
        proc.returncode=os.waitstatus_to_exitcode(status)
        assert proc.returncode==0
    files={p.name:p.read_bytes() for p in dest.iterdir()}
    assert len(files)==4 and files['format.rs']
    return elapsed,usage.ru_maxrss*(1 if sys.platform=='darwin' else 1024),files

print('stock_ns,hosted_ns,stock_rss_bytes,hosted_rss_bytes')
for i in range(32):
    order=['stock','hosted']
    if i%2: order.reverse()
    pair={kind:invoke(kind) for kind in order}
    a,b=pair['stock'],pair['hosted']
    compare_api(a[2].pop('format.rs').decode(),b[2].pop('format.rs').decode())
    assert a[2]==b[2]
    if i: print(a[0],b[0],a[1],b[1],sep=',',flush=True)
