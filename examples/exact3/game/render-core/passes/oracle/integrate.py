"""Build the common join without publishing into other groups' ledgers."""
import csv
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

group = Path.cwd()
root = group.parent
sys.path[:0] = [str(root/'oracle'), str(root/'oracle/adapter')]
import join
import overlay

target = Path(os.environ['CARGO_TARGET_DIR']).resolve()
rust = Path(os.environ['RUST_TREE']).resolve()
work = Path(tempfile.mkdtemp(prefix='passes-join.', dir=target))
os.environ['TMPDIR'] = str(work)
print('Integration logs in', work, flush=True)
commands = []


def run(*cmd, cwd=work, label=None, env=None, compare=False):
    args = list(map(str, cmd))
    proc = subprocess.run(args, cwd=cwd, env=env, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    (work/(label or f'log{len(commands)}')).write_text(proc.stdout)
    short = ' '.join(args).replace(str(group),'$passes').replace(str(target/'passes-adapter'), '$adapter').replace(str(work), '$work').replace(str(target), '$CARGO_TARGET_DIR').replace(str(rust), '$RUST_TREE')
    if env and 'RC_CHECK_CALL' in env:
        short = 'RC_CHECK_CALL='+env['RC_CHECK_CALL']+' '+short
    commands.append(dict(command=short, exit=proc.returncode))
    if compare:
        return proc.returncode, proc.stdout
    if proc.returncode:
        sys.exit(short+'\n'+proc.stdout[-3500:])
    return proc.stdout


cargo = ['cargo', 'test', '--offline', '--locked']
suite = cargo + ['--no-fail-fast', '-p', 'exact-game-render-core', '-p', 'exact-game-2d',
                 '--', '--test-threads=2', '--show-output']
stock_exit, stock = run(*suite, cwd=rust/'game', label='stock.log', compare=True)
join.work = work
with (root/'GROUPS.tsv').open() as file:
    layout = list(csv.DictReader(file, delimiter='\t'))
groups = [r['group'] for r in layout]
owned = next(r['paths'].split(',') for r in layout if r['group']=='passes')
with (group/'coverage.csv').open() as file:
    coverage = list(csv.DictReader(file))
assert sorted(owned) == sorted(row['rust_path'] for row in coverage)
for row in coverage:
    assert (rust/row['rust_path']).read_bytes().count(b'\n') == int(row['rust_lines']), row
joined = join.join(groups)
overlay_root, digest = overlay.prepare(run, work, rust, target, join.laser, trace=True)
os.environ['CARGO_TARGET_DIR'] = str(target/'passes-adapter')
game = overlay_root/'game'
adapter_exit, log = run(*suite, cwd=game, label='adapter.log', compare=True)
def failures(text):
    return sorted(re.findall(r'^test (.+?) \.\.\. FAILED$', text, re.M))
failed = failures(log)
assert failed == failures(stock) and adapter_exit == stock_exit, (failures(stock), failed, log[-1500:])
diagnostic = ''
if adapter_exit:
    assert failed == ['every_test_file_is_registered'], (failed, log[-1500:])
    diagnostic = next(line for line in log.splitlines() if "workspace's Bun: Os { code: 2" in line)
    assert diagnostic in stock
    print('Stock and adapter failed', failed, diagnostic)
packages = {name:dict(passed=0, ignored=0) for name in ['exact_game_render_core', 'exact_game_2d']}
programs = 0
for line in log.splitlines():
    if 'Running unittests' in line or 'Doc-tests ' in line:
        owner = next(name for name in packages if name in line)
    result = re.match(r'test result: (?:ok|FAILED)\. (\d+) passed; \d+ failed; (\d+) ignored', line)
    if result:
        packages[owner]['passed'] += int(result[1])
        packages[owner]['ignored'] += int(result[2])
        programs += 1
assert all(v['passed'] for v in packages.values()) and 'Doc-tests' in log
assert re.findall(r'^test result: .+', stock, re.M) and 'NOT RUN:' not in stock
def totals(text):
    return re.findall(r'^test result: (\w+). (\d+) passed; (\d+) failed; (\d+) ignored', text, re.M)
assert totals(stock)==totals(log) and len(totals(log))==programs
assert 'NOT RUN:' not in log and 'ADAPTER:' in log, 'native readback unavailable'
cases = {}
for key, count in [('phases::depth_tests', 2), ('passes', 23), ('passes::attachments', 15), ('round3', 8)]:
    cases[key] = re.findall(r'^test '+key+r'::(\w+)(?: - should panic)? \.\.\. ok$', log, re.M)
    assert len(cases[key]) == count, (key, cases[key])
extra = run(*cargo, '-p', 'exact-game-post', '--test', 'suite',
            'cinematic_post::depth_steps_and_bloom_coexist_with_time_and_validate_in_naga',
            '--', '--exact', cwd=game, label='post.log')
assert 'test result: ok. 1 passed' in extra
trace = run(*cargo, '-p', 'exact-game-render-core', '--lib', '--test', 'suite',
            '--', 'passes::', 'round3::', 'phases::depth_tests::', 'lit_scheduled::',
            '--show-output', '--test-threads=1', cwd=game,
            env=dict(os.environ, RC_CHECK_CALL='trace'), label='trace.log')
hud = run(*cargo, '-p', 'exact-game-2d', '--test', 'screen_hud', '--',
          '--show-output', '--test-threads=1', cwd=game,
          env=dict(os.environ, RC_CHECK_CALL='trace'), label='hud.log')
assert 'NOT RUN:' not in hud and 'test live_gpu_screen_hud_end_to_end_and_seeded_faults ... ok' in hud
routed = {}
for case, body in re.findall(r'^---- ([\w:]+) stdout ----\n(.*?)(?=^---- |^successes:|\Z)', trace, re.M|re.S):
    routed[case] = sorted(set(re.findall(r'ENTERED (rc_\w+)', body)))
assert all(routed.get(key+'::'+case) for key in cases for case in cases[key])
owned_abi = set()
for file in group.glob('*.lsrk'):
    owned_abi.update(re.findall(r'@export_abi\npub fn (rc_\w+)', file.read_text()))
entered = sorted(owned_abi.intersection(re.findall(r'ENTERED (rc_\w+)', trace+hud)))
assert {'rc_pass_draw','rc_batch_new','rc_blend_order','rc_phases_plan','rc_pixel_prepare','rc_pixel_bars','rc_pixel_clear','rc_post_schedule','rc_lit'} <= set(entered), entered
assert 'NOT RUN:' not in trace and 'ADAPTER:' in trace
# Suppress one call at a time in an unchanged positive case. Exclude
# should-panic and fault cases, which could mistake a trap for success.
witnesses = {}
for program in re.findall(r'Running (?:unittests src/lib.rs|tests/suite.rs|tests/screen_hud.rs) \((.*)\)', log):
    exe = Path(program)
    if not exe.name.startswith(('exact_game_render_core-', 'suite-', 'screen_hud-')):
        continue
    directory = game/('2d' if exe.name.startswith('screen_hud-') else 'render-core')
    section = hud if directory.name=='2d' else trace
    for name, body in re.findall(r'^---- ([\w:]+) stdout ----\n(.*?)(?=^---- |^successes:|\Z)', section, re.M|re.S):
        if name.split('::')[-1].startswith('seeded_') or f'test {name} ... ok' not in section: continue
        if name.startswith('phases::') != exe.name.startswith('exact_game_render_core-'): continue
        for entry in entered:
            if entry in witnesses or 'ENTERED '+entry+'\n' not in body: continue
            status, text = run(exe, '--exact', name, '--show-output', cwd=directory,
                env=dict(os.environ, RC_CHECK_CALL=entry), compare=True, label='skip-'+entry+'.log')
            if status and 'BYPASSED '+entry in text and 'test result: FAILED' in text:
                witnesses[entry] = name
assert set(entered)==set(witnesses), set(entered)-witnesses.keys()
run('rustc','--edition=2021','-O',group/'oracle/direct.rs','-Lnative='+str(work),'-lstatic=joined',
    '-o',work/'direct',cwd=game,env=dict(os.environ,OUT_DIR=str(work)))
direct = run('./direct',env=dict(os.environ,RC_CHECK_CALL='trace'))
observed = set(re.findall(r'ENTERED (rc_\w+)',direct))
assert set(entered)|observed == owned_abi, owned_abi-set(entered)-observed
for entry in sorted(observed-set(entered)):
    status, text = run('./direct',env=dict(os.environ,RC_CHECK_CALL=entry),compare=True)
    assert status and 'BYPASSED '+entry in text, entry
    witnesses[entry]='oracle/direct.rs'
evidence = group/'evidence.json'
report = json.loads(evidence.read_text())
receipt = json.loads((group/'oracle/sweep.json').read_text())
assert receipt['compiler'] == report['compiler'] and receipt['unit'] == report['source_sha256']
with (group/'oracle/kmutate.tsv').open() as f:
    results = [r['result'] for r in csv.DictReader(f, delimiter='\t')]
report['rungs']['2']['mutation_sweep'] = dict(command='./check.sh sweep',
    sampled=len(results), refused=results.count('refused'), equivalent=results.count('SURVIVED'),
    receipt='oracle/sweep.json', explanations='mutation-survivors.tsv')
proof = dict(packages=packages, failed=failed, diagnostic=diagnostic, stock_exit=stock_exit, adapter_exit=adapter_exit,
    entered=entered, traced_cases=sum(map(len,cases.values())), refused_bypasses=witnesses, programs=programs, cases=cases, exact_game_post_selected=1,
    archive_sha256=digest, joined_sha256=joined['sha256'], commands=commands,
    adapter_opens=log.count('ADAPTER:'), command='./check.sh')
proof['lean']={t:{k:v for k,v in joined[t].items() if k!='residuals_by_function'} for t in ('native64','wasm32')}
proof['package_runs']=len(totals(stock))
if failed:
    report['integration_attempt'] = proof
else:
    report['rungs']['3'] = proof
evidence.write_text(json.dumps(report, indent=2)+'\n')
print(packages, programs, 'programs')
