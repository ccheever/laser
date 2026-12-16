"""Optional GPU run against the unmodified source and an existing joined overlay."""
from pathlib import Path
import hashlib
import json
import os
import re
import runpy
import subprocess
import sys
import tempfile

work = Path(sys.argv[1]).resolve(strict=True)
target = Path(os.environ['CARGO_TARGET_DIR']).resolve()
source = os.environ.get('RUST_TREE')
if not source and 'LANE_ROOT' in os.environ:
    source = Path(os.environ['LANE_ROOT'])/'rust'
stock = Path(source or os.environ['EXACT3_BASE']).resolve()
overlay = work/'overlay'
results = Path(tempfile.mkdtemp(prefix='readbacks.',dir=work))
report = dict(compiler=os.environ.get('K_PIN') or os.environ['LASER_PIN'],
              exact3=os.environ['EXACT3_PIN'],
              rustc=subprocess.check_output(['rustc','--version'],cwd=stock/'game',text=True).strip(),
              archive_sha256=hashlib.sha256((work/'libjoined.a').read_bytes()).hexdigest(),
              tests={}, packets={})
assert report['rustc'].startswith('rustc 1.100.1 ')
for crate in ['2d', 'render-core']:
    for path in (stock/'game'/crate/'tests').rglob('*'):
        if path.is_file():
            assert path.read_bytes() == (overlay/path.relative_to(stock)).read_bytes(), path


def test(arm, package, programs, filters, count):
    env = os.environ.copy()
    root = stock if arm=='stock' else overlay
    out = results/arm
    out.mkdir(exist_ok=True)
    env.update(COUNTED_FIXTURE=str(out),PARTICLE_RECORD=str(out),CARGO_NET_OFFLINE='true')
    if root == overlay:
        env['CARGO_TARGET_DIR'] = str(work/'adapter-target')
        for name in ['RUSTFLAGS','RUSTDOCFLAGS']:
            env[name] = env.get(name,'')+' -L'+str(target/'rc-ffi')
    args = ['cargo','test','--offline','--locked','-p',package]
    for program in programs:
        args += ['--test',program]
    args += ['--','--ignored',*filters,'--show-output','--test-threads=1']
    output = subprocess.run(args,cwd=root/'game',env=env,text=True,stdout=subprocess.PIPE,
                            stderr=subprocess.STDOUT)
    (out/(package+'.log')).write_text(output.stdout)
    if output.returncode:
        raise SystemExit(output.stdout[-1600:])
    passed = re.findall(r'^test (\S+) \.\.\. ok$',output.stdout,re.M)
    assert len(passed)==count and 'NOT RUN:' not in output.stdout, passed
    if package=='exact-game-render-core' and root==overlay:
        assert 'ADAPTER:' in output.stdout
        assert '28561 words, 114244 events' in output.stdout
    report['tests'][arm+'/'+package] = dict(command=args,passed=passed)


test('stock','exact-game-render-core',['suite'],['counted::record_'],2)
test('overlay','exact-game-render-core',['suite'],['counted::','shelf_ready::pictures::'],4)
for arm in ['stock','overlay']:
    test(arm,'exact-game-2d',['lantern_sparks','particle_timing'],[],2)

for name in ['counted.frame','target.frame','seeded/counted.frame','seeded/target.frame',
             'measure-0.bin','measure-16384.bin']:
    data = (results/'stock'/name).read_bytes()
    assert data and data == (results/'overlay'/name).read_bytes(), name
    report['packets'][name] = dict(bytes=len(data),sha256=hashlib.sha256(data).hexdigest())
stream = Path(__file__).resolve().parents[2]/'device/stream/recorded.py'
replay = runpy.run_path(str(stream))['replay']
report['stream'] = replay(work,results/'stock',report['packets'],stock)
assert report['stream']['archive_sha256']==report['archive_sha256']
print(json.dumps(report,indent=2))
