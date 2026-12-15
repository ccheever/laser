"""Require a completed comparison to fail in the expected observation."""
import os
from pathlib import Path
import subprocess

source = Path('driver.lsrk').read_text()
edits = {
    'incomplete': ('if (flags&7)!=7: continue', 'if (flags&3)!=3: continue', 'hash'),
    'count': ('before*%31', 'before*%30', 'hash'),
    'heat': ('+%(count>>7)', '+%(count>>6)', 'hash'),
    'translation': ('rise: f32=0.25', 'rise: f32=0.5', 'hash'),
    'turn': ('q_mul(a: step, b: rotation)', 'q_mul(a: rotation, b: step)', 'hash'),
    'ordinal': ('(as_u64(tick)*13)%as_u64(live)', '(as_u64(tick)*11)%as_u64(live)', 'hash'),
    'replacement': ('rows[9*i+3]=7', 'rows[9*i+3]=8', 'hash'),
    'fold': ('result=(result^hash)*%0x100000001b3', 'result=(result^hash)*%0x100000001b1', 'digest'),
    'stamp': ('watch.before=before', 'watch.before=count', 'watch'),
    'trap': ('tick==layout.panic_at:', 'tick==layout.panic_at+1:', 'watch'),
    'poison': ('if watch.poison: return GS_NONE\n\twatch.seen=0', 'if false: return GS_NONE\n\twatch.seen=0', 'watch'),
    'eligibility': ('if (rows[at+1]&2)==0:', 'if (rows[at+1]&4)==0:', 'shown'),
    'generation': ('prior[old]==gen', 'prior[old]<=gen', 'shown'),
    'unchanged': (' and current!=fresh:', ' and current==fresh:', 'shown'),
    'previous': ('published[p+4]=as_u32(before.value)', 'published[p+4]=value', 'shown'),
    'skip': ('gc_buffer_stage(edit pool:, edit rows: values, current:, look: 1, value: as_u64(value))', 'current', 'shown'),
    'answer': ('let shown=gc_buffer_find(edit rows: values, token: fresh)', 'let shown=gc_buffer_find(edit rows: values, token: current)', 'shown'),
    'release': ('token!=0 and token!=fresh:', 'token==0 and token!=fresh:', 'shown'),
    'current': ('published[p+2]=as_u32(shown.value)', 'published[p+2]=rows[at+2]', 'shown'),
}
for name, (old, new, observation) in edits.items():
    assert source.count(old) == 1, (name, old)
    Path('changed.lsrk').write_text(source.replace(old, new))
    with Path(name+'.log').open('w') as stream:
        subprocess.run([os.environ['LASER'], 'build', 'changed.lsrk', '--lean', '--release',
                        '--target=wasm32', '-o', 'changed.wasm'], stdout=stream, stderr=subprocess.STDOUT, check=True)
        subprocess.run(['node', Path(__file__).with_name('wasm.mjs'), 'changed.wasm', observation],
                       stdout=stream, stderr=subprocess.STDOUT, check=True)
    print('rejected', name, flush=True)
