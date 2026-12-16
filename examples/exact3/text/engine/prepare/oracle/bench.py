"""Use identical inputs and allocation counters for the two release examples."""
import json
import os
import random
import runpy
import shutil
from pathlib import Path
from statistics import median

from run import run, compiler_pin, rust_pin, commands, scratch, laser, here
from groups import members, fragment
from workspace import prepare
from integrate import flags_for

folder = here / 'prepare'
plan = runpy.run_path(str(folder/'oracle/stage.py'))
sources = [here/p for p in plan.get('support', [])] + members('prepare')
(scratch/'engine.lsrk').write_text('\n'.join(map(fragment, sources)))
run(laser, 'build', 'engine.lsrk', '--target=native64', '--lean', '--release', '--emit-abi', 'native')
run('clang','-std=c11','-ffp-contract=off','-O3','-c','native/engine.c','-o','engine.o')
run('ar','rcs','libengine.a','engine.o')
run('rustc','--crate-type=rlib','--crate-name','engine_k','--edition=2021','-O',
    '-L','native=.','-l','static=engine','native/engine.rs','-o','libengine_k.rlib')
for name in ('rust','k'):
    root = prepare('bench_'+name)
    engine = root/'text/engine'
    if name=='k':
        plan['stage'](engine/'src')
    with (engine/'src/lines/prepared.rs').open('a') as f:
        f.write((folder/'oracle/bench_readers.rs').read_text())
    header = (engine/'tests/prepared_footprint.rs').read_text().split('#[test]')[0]
    dest = engine/'examples/measure.rs'
    dest.parent.mkdir(exist_ok=True)
    dest.write_text(header.replace('"breaks.txt"', '"../tests/breaks.txt"') + (folder/'oracle/bench.rs').read_text())
    env = dict(os.environ, **(flags_for(True) if name=='k' else {}))
    run('cargo','build','--locked','--offline','--release','-p','exact-text','--example','measure',cwd=root,env=env)
    shutil.copy2(Path(os.environ['CARGO_TARGET_DIR'])/'release/examples/measure', scratch/name)
report = dict(compiler_pin=compiler_pin(), rust_pin=rust_pin, rustc=run('rustc','--version').strip(),
              commands=commands.copy(), columns=['rust','k','rust_repeat'])
samples = {'corpus':[], 'switches':[], 'readers':[]}
for i in range(21):
    order = ['rust','k','rust'] if i%2==0 else ['k','rust','rust']
    rows = [list(map(int,run('./'+name).split())) for name in order]
    if i%2:
        rows[0], rows[1] = rows[1], rows[0]
    assert all(r[6:]==rows[0][6:] for r in rows)
    for j,key in enumerate(samples):
        samples[key].append([r[j] for r in rows])
    report.setdefault('live_bytes',[]).append([r[3:6] for r in rows])
    print(i,rows)
rng = random.Random(1186)
for key, rows in samples.items():
    stats = dict(ns=rows, median_ns=list(map(median, zip(*rows))))
    for j,label in [(1,'ratio'),(2,'noise')]:
        ratios = [r[j]/r[0] for r in rows]
        dist = sorted(median(rng.choices(ratios,k=len(rows))) for _ in range(4000))
        stats[label] = [dist[99],median(ratios),dist[3900]]
    report[key] = stats
    print(key,stats['median_ns'],stats['ratio'],stats['noise'])
(folder/'bench.json').write_text(json.dumps(report,indent=2)+'\n')
