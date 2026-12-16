"""Check that each generated Rust binding forwards its K return value."""
import json
import os
from pathlib import Path
from receipt import adapter_digest
import subprocess as sp

root = Path.cwd()
here = Path(__file__).resolve().parent
receipt = root/'evidence.json'
data = json.loads(receipt.read_text())
linked = data['rungs']['3']
os.chdir(root/'bridge')
source = Path('observed.rs').read_text()

# These are test-only Rust answers for the specific inputs in probes.rs.
# For records, replace the observed decision and leave other fields alone.
answers = {
    'gc_read_contains': 'if slot==0 {first & 1 != 0} else {spill.first().is_some_and(|x| x & 1 != 0)}',
    'piece': '((a,x).cmp(&(b,y)) as i32 + 2) as u32',
    'outside_due': 'prior < tick && tick <= now',
    'pair': '((left_namespace,left_index,left).cmp(&(right_namespace,right_index,right)) as i32 + 2) as u32',
    'cleanup': 'u32::from(drops && index < count)',
    'decide': 'if turns<groups { 2 } else { 1 }',
    'epoch': 'values[index as usize]',
    'change_own': 'first==1',
    'change_other': 'tag==2',
    'report': 'words.len() == 15',
    'order': 'ids.iter().copied().collect::<std::collections::BTreeSet<_>>().len() as u32',
    'sparse': 'pages < world',
    'all': 'outside || stale || rerun',
    'charge': 'current.saturating_add(delta)',
    'reset_sequence': 'stale || !published',
    'turn': 'if expected != actual { 750 } else { 0 }',
    'due': 'prior < limit && limit <= now',
    'since': 'if stale { 0 } else { revision }',
    'full': 'always || all || !initialized',
    'fault': 'bits & (1 << bit) != 0',
    'seed_present': 'bits | (1 << bit)',
    'retains': 'same && used == declared',
    'conflict': 'different_scope && same_owner && (instance || same_look)',
    'release_writer': 'peak > 4 * used.max(1)',
    'delta': 'if action == 0 { 5 } else { action.min(8) }',
    'fold_step': 'if slot == 5 { 4 } else { 2 }',
}
fields = {'order': '.count', 'cleanup': '.action', 'delta': '.action'}
assert len(answers) == len(linked['runtime_entries'])
env = dict(os.environ, FRAME_ABI=str(Path('answer.rs').resolve()))
for key in ('FRAME_CALLS', 'ZERO_RESULT', 'RUST_ANSWER'):
    env.pop(key, None)


def follows_k(replace):
    run_env = dict(env, RUST_ANSWER='1') if replace else env
    sp.run(['./answer'], env=run_env, check=True)
    perturbed = sp.run(['./answer'], env=dict(run_env, ZERO_RESULT='1'),
                       capture_output=True, text=True)
    if perturbed.returncode:
        assert 'assertion' in perturbed.stderr, perturbed.stderr
        return True
    return False


refused = []
for name in linked['runtime_entries']:
    key = name.removeprefix('gc_frames_').removeprefix('gc_sim_')
    start = source.index('pub fn '+name+'(')
    stop = source.index('\n}', start)
    body = source[start:stop]
    assert 'laser_'+name+'(' in body
    # Change only a successful K output. A binding that substitutes a
    # Rust answer will conceal this change from the ordinary assertions.
    marker = '    LaserError::from_status(st)?;'
    assert body.count(marker) == 1
    target = 'out_ret'+fields.get(key, '')
    altered = body.replace(marker, marker+f'''
    if std::env::var_os("ZERO_RESULT").is_some() {{ {target} = Default::default(); }}
    if std::env::var_os("RUST_ANSWER").is_some() {{ {target} = {answers[key]}; }}''')
    Path('answer.rs').write_text(source[:start]+altered+source[stop:])
    sp.run(['rustc','--edition=2021','-Lnative=.','-lstatic=frames',
            here/'probes.rs','-o','answer'], env=env, check=True)
    assert follows_k(False), name
    assert not follows_k(True), name
    refused.append(name)
linked['answer_substitutions_refused'] = len(refused)
linked['adapter_sha256'] = adapter_digest()
command = 'python3 -B oracle/adapter/answers.py'
if command not in linked['commands']:
    linked['commands'].append(command)
receipt.write_text(json.dumps(data, indent=2)+'\n')
print(len(refused), 'post-call Rust substitutions refused')
