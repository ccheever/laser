"""Use the lead's production join and unchanged test overlay without publishing outside sync."""
import csv
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

group = Path(__file__).resolve().parents[1]
root = group.parent
sys.path[:0] = [str(root/'oracle'), str(root/'oracle/adapter')]
import join
import overlay
import bypass

# The joined rlib is generated in scratch. Corrupt a successful reply
# without changing the K archive, production bindings or the Rust tests.
bypass.replacements.update({
    'rc_slot_bind':'out_ret=0;',
    'rc_slot_commit':'out_ret=false;',
    'rc_slots_new':'out_ret.renderer=out_ret.renderer.wrapping_add(1);',
    'rc_registration_new':'out_ret.renderer=out_ret.renderer.wrapping_add(1);',
    'rc_hook_pending':'out_ret=false;',
    'rc_notify_order':'out_ret=!out_ret;',
    'rc_notify_extra':'out_ret=!out_ret;',
    'rc_sync_notice':'out_ret=0;',
    'rc_sync_visits':'out_ret=0;',
    'rc_sync_filter':'out_ret=0;',
    'rc_sync_route':'out_ret=0;',
    'rc_subscription':'out_ret=4;',
    'rc_subscription_used':'out_ret=!out_ret;',
})

target = Path(os.environ['CARGO_TARGET_DIR']).resolve()
rust = Path(os.environ['RUST_TREE']).resolve()
laser = os.environ['LASER']
work = Path(tempfile.mkdtemp(prefix='renderer-sync.', dir=target))
os.environ['TMPDIR'] = str(work)
commands = []
print('Integration logs in', work, flush=True)


def run(*args, cwd=work, label=None, mode=None, refuse=False):
    cmd = list(map(str, args))
    env = dict(os.environ)
    if mode:
        env['RC_CHECK_CALL'] = mode
    log = work / (label or f'build{len(commands)}.log')
    with log.open('w') as out:
        result = subprocess.run(cmd, cwd=cwd, env=env, stdout=out, stderr=subprocess.STDOUT)
    text = log.read_text()
    if bool(result.returncode) != refuse:
        raise SystemExit(f'{log}\n{text[-2800:]}')
    if not refuse:
        command = ' '.join(cmd).replace(str(work),'$work').replace(str(target),'$CARGO_TARGET_DIR')
        commands.append(command.replace(str(root),'$root').replace(laser,'$LASER'))
    return text


join.work = work
with (root/'GROUPS.tsv').open() as handle:
    groups=list(csv.DictReader(handle,delimiter='\t'))
with (group/'coverage.csv').open() as handle:
    claims={row['rust_path']:row for row in csv.DictReader(handle)}
assert set(claims)==set(next(g for g in groups if g['group']=='sync')['paths'].split(','))
for path,row in claims.items():
    assert int(row['rust_lines'])==(rust/path).read_bytes().count(b'\n')+1,path
joined = join.join([g['group'] for g in groups])
os.environ["RC_SYNC_TRACE"]="1"
tree, archive = overlay.prepare(run, work, rust, target, laser, trace=True)
os.environ['CARGO_TARGET_DIR'] = str(target/'sync-adapter')
game = tree/'game'
print('Testing joined adapter', flush=True)
log = run('cargo','test','--offline','--locked','--no-fail-fast','-p','exact-game-render-core',
          '-p','exact-game-2d','--','--test-threads=2', cwd=game, label='adapter.log')
packages = {name: dict(passed=0, ignored=0) for name in ('exact_game_render_core','exact_game_2d')}
programs = 0
for line in log.splitlines():
    if 'Running unittests' in line or 'Doc-tests ' in line:
        package = next(key for key in packages if key in line)
    counts = re.match(r'test result: ok. (\d+) passed; 0 failed; (\d+) ignored', line)
    if counts:
        programs += 1
        packages[package]['passed'] += int(counts[1])
        packages[package]['ignored'] += int(counts[2])
assert 'Doc-tests' in log and all(x['passed'] for x in packages.values())
print(packages, flush=True)
tests = [p.stem for p in (rust/'game/render-core/tests').glob('*.rs')
         if 'game/render-core/tests/'+p.name+',' in (group/'coverage.csv').read_text()]
assert len(tests)==8
cases = {}
for name in sorted(tests):
    cases[name] = re.findall(r'^test '+name+r'::(\w+) \.\.\. ok$',log,re.M)
    assert len(cases[name]) == (rust/'game/render-core/tests'/(name+'.rs')).read_text().count('#[test]'),name
suite = re.search(r'Running tests/suite.rs \((.*)\)',log)[1]
cwd = game/'render-core'
trace = run(suite, '--show-output','--test-threads=1',cwd=cwd,label='trace.log',mode='trace')
assert 'NOT RUN:' not in '\n'.join(re.findall(r'^---- render_lens::.*?(?=^---- |^successes:)',trace,re.S|re.M))
entries = set()
for path in join.sources(group):
    entries.update(re.findall(r'@export_abi\s+pub fn (rc_\w+)',path.read_text()))
methods={'rc_owner_'+name for name in re.findall(r'^\tfn (\w+)',(group/'native/owner.lsrk').read_text(),re.M)}
extras=set()
for filename in (group/'state/sources.order').read_text().split():
    path=group/'state'/filename
    extras.update('rc_'+path.stem+'_'+m for m in re.findall(r'^\tfn (\w+)',path.read_text(),re.M))
methods.update(extras)
observed=methods & set(re.findall(r'ENTERED (rc_\w+)',trace))
assert extras<=observed,extras-observed
print('Native session methods reached by suite',len(observed),'probe only', sorted(methods-observed),flush=True)
assert observed, "no native session method traces"
entries.update(observed)
for path in join.sources(root/'shared'):
    api=set(re.findall(r'@export_abi\s+pub fn (rc_\w+)',path.read_text()))
    entries.update(api & set(re.findall(r'ENTERED (rc_\w+)',trace)))
assert {'rc_slot_find','rc_slot_bind','rc_slots_new','rc_slot_commit','rc_registration_new','rc_registration_has','rc_hook_pending','rc_deadline_admit','rc_uniform_publish','rc_device_restore','rc_payload_issue'}<=entries
passed = set(re.findall(r'^test ([\w:]+) \.\.\. ok$',trace,re.M))
calls = {}
for case,body in re.findall(r'^---- ([\w:]+) stdout ----\n(.*?)(?=^---- |^successes:|\Z)',trace,re.M|re.S):
    if case in passed:
        calls[case] = set(re.findall(r'ENTERED (rc_\w+)',body)) & entries
for name, names in cases.items():
    for case in names:
        assert calls.get(name+'::'+case), case
probes = {}
for entry in sorted(entries):
    candidates = sorted((case for case,hit in calls.items() if entry in hit),
                        key=lambda s: ('seeded' in s,len(calls[s]),s))
    for case in candidates:
        try:
            output = run(suite,'--exact',case,'--test-threads=1',cwd=cwd,
                         label='skip-'+entry+'.log',mode=entry,refuse=True)
        except SystemExit:
            continue
        if 'BYPASSED '+entry in output and 'test result: FAILED' in output:
            probes[entry] = case
            break
assert set(probes)==entries, entries-set(probes)
replaced={}
preferred={
    'rc_owner_span':'told_pose::unchanged_teleport_reaches_only_the_subscribed_owner',
    'rc_owner_subscriptions':'told_pose::unchanged_teleport_reaches_only_the_subscribed_owner',
    'rc_registration_has':'displayed_tick::displayed_tick_reaches_the_uniform_once_and_survives_rebuild',
    'rc_registration_set':'displayed_tick::displayed_tick_reaches_the_uniform_once_and_survives_rebuild',
    'rc_deadline_resume':'producer_time::ticks_and_deadlines_reach_the_producer_and_report',
    'rc_deadline_first':'producer_time::ticks_and_deadlines_reach_the_producer_and_report',
    'rc_hook_install':'producer_time::ticks_and_deadlines_reach_the_producer_and_report',
    'rc_order_finish':'render_lens::a_break_adds_only_its_pose_when_another_pose_changed',
    'rc_deadline_admit':'producer_time::ticks_and_deadlines_reach_the_producer_and_report',
    'rc_uniform_publish':'displayed_tick::displayed_tick_reaches_the_uniform_once_and_survives_rebuild',
    'rc_motion_probe':'pose_filter::seeded_probe_of_every_mover_is_refused',
}
replacement_targets = observed | (entries & set(bypass.replacements))
assert {'rc_slot_find','rc_deadline_admit','rc_uniform_publish','rc_registry_observer'} <= replacement_targets
for entry in sorted(replacement_targets):
    candidates=sorted((case for case,hit in calls.items() if entry in hit),
                      key=lambda s: ('seeded' in s,len(calls[s]),s))
    candidates.sort(key=lambda case: case!=preferred.get(entry))
    for case in candidates:
        try:
            output=run(suite,'--exact',case,'--test-threads=1',cwd=cwd,
                       label='replace-'+entry+'.log',mode='replace_'+entry,refuse=True)
        except SystemExit:
            continue
        if 'REPLACED '+entry in output and 'test result: FAILED' in output:
            replaced[entry]=case
            break
    assert entry in replaced,entry
print('Rejected substituted answers',len(replaced),flush=True)
report = json.loads((group/'evidence.json').read_text())
report['rungs']['3'] = dict(archive_sha256=archive, joined=joined['sha256'], commands=commands,
                            programs=programs, packages=packages, cases=cases, native_probe_only=sorted(methods-observed), refused_bypasses=probes, refused_replacements=replaced)
(group/'evidence.json').write_text(json.dumps(report,indent=2)+'\n')
print('Sync',sum(map(len,cases.values())),'cases and',len(probes),'bypasses refused')
