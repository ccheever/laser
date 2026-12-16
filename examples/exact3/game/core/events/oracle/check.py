import json
import os
import re
import subprocess
from pathlib import Path
from frames import emit, examples, harvest

root = Path(os.environ["E"])
laser = os.environ["LASER"]
source = Path("events.lsrk").read_text()
topics = re.findall(r"VECTOR (\d) ([a-f0-9]*)", Path("topics.log").read_text())
assert len(topics) > 0


def literal(data):
    return 'b"' + ''.join(f'\\x{x:02x}' for x in data) + '"'


tests = ['pub fn test_gc_events_topics() -> bool:']
for expected, data in topics:
    tests.append(f'\tif gc_development_topic_reserved({literal(bytes.fromhex(data))})!={["false","true"][int(expected)]}: return false')
tests.append('\treturn true')
def lit(x):
    return literal(bytes.fromhex(x))


rows = re.findall(r'(SLOT|KIND|ANCHOR|TRIM) (.*)', Path('topics.log').read_text())
assert len(rows) > 0
for i, (kind, args) in enumerate(rows):
    if kind == 'KIND':
        name,a,b = args.split(' ')
        call = (f'kind(src: {lit(a)}, cancel: {lit(b)}) and '
                f'gc_events_test_tag(src: {lit(a)}, name: {literal(name.encode())})')
    elif kind == 'TRIM':
        a,b = args.split()
        call = f'trim(src: {lit(a)}, want: {lit(b)})'
    elif kind == 'SLOT':
        a,b,c,d,e,f,g,h,j,k = args.split(' ')
        call = f'slot(src: {lit(a)}, sample: {lit(b)}, player: {c}, slot: {d}, owned: {e}, seen: {f}, want: {lit(g)}, view: {h}, present: {j}, x: {k})'
    else:
        a,b,c,d = args.split()
        call = f'anchor(src: {lit(a)}, ok: {b}, code: {c}, at: {d})'
    tests.extend([f'pub fn test_gc_events_{kind.lower()}{i}() -> bool:', f'\treturn gc_events_test_{call}'])
cases = re.findall(r'(CAP|DEV|PRESS) (.*)', Path('topics.log').read_text()+Path('queries.log').read_text())
assert len(cases) > 0
for i,(kind, args) in enumerate(cases):
    if kind=='CAP':
        a,b,c=args.split()
        call=f'dev_case(topic: {lit(a)}, tag: {b}, code: {c})'
    elif kind=='DEV':
        a,b,c,d,e=args.split()
        call=f'dev_command(name: {lit(a)}, topic: {lit(b)}, payload: {lit(c)}, event: {lit(d)}, tick: {e})'
    else:
        a,b,c,d,e,f=args.split()
        call=f'press_case(presses: {lit(a)}, done: {lit(b)}, player: {c}, tick: {d}, ticks: {e}, expect: {f})'
    tests.extend([f'pub fn test_gc_events_{kind.lower()}{i}() -> bool:', f'\treturn gc_events_{call}'])

# Prove the mutation corpus is the current Rust result, including case order.
assert '\n'.join(tests)+'\n' == (root/'oracle/vectors.lsrk').read_text()
admissions=list(examples(literal))
smoke = tests.copy()
tests.extend(admissions)
source_tests = (root/'oracle/replay.lsrk').read_text()
source_tests += (root/'oracle/private.lsrk').read_text()
source_tests += (root/'oracle/corpus.lsrk').read_text()
import admit_corpus
assert admit_corpus.text() == (root/'oracle/admit_corpus.lsrk').read_text()
source_tests += (root/'oracle/admit_corpus.lsrk').read_text()
# Rust's snapshots of each generated input and its pending checkpoint corpus.
import snapshot_corpus, pending_corpus
assert snapshot_corpus.text() == (root/'oracle/snapshot_corpus.lsrk').read_text()
source_tests += (root/'oracle/snapshot_corpus.lsrk').read_text()
assert pending_corpus.text(['generated-admissions.log', 'generated-slots.log']) == (root/'oracle/pending_corpus.lsrk').read_text()
source_tests += (root/'oracle/pending_corpus.lsrk').read_text()
for limits in sorted((root/'oracle').glob('*_limits.lsrk')):
    source_tests += limits.read_text()
program = source + source_tests + (root/'oracle/large.lsrk').read_text() + '\n'.join(tests) + '\n'
Path('replay.lsrk').write_text(program)
cmd = [laser, 'test', 'replay.lsrk', '--target=native64']
log = subprocess.check_output(cmd, text=True)
print(log)
count, total = re.search(r'(\d+)/(\d+) passed', log).groups()
assert int(count) == int(total) > 0
edits = [('prefix', 'topic[9]==47', 'topic[9]==48')]
edits += [('phase', 'if phase==1: return 2', 'if phase==1: return 0'),
          ('owner', 'if owned: visible=1', 'if owned: visible=0'),
          ('order', 'k<=prev', 'k<prev'),
          ('phase_check', 'src[p+25]>1', 'src[p+25]>2'),
          ('cancel', 'dst[p+20]=3', 'dst[p+20]=2'),
          ('kind', 'if tag==4: return gc_events_blob', 'if tag==8: return gc_events_blob')]
edits += [
    ('empty_slots', 'if m==0: return a', 'if m==4294967295: return a'),
    ('tag_write', 'pat: b"Axis", at: 0): return 2', 'pat: b"Axis", at: 0): return 3'),
    ('tag_read', 'return tag<=7 and gc_events_kind_write', 'return tag<7 and gc_events_kind_write'),
    ('capsule', 'if delivery: return 760', 'if delivery: return 761'),
    ('recording', 'return 761', 'return 760'),
    ('command', 'dst[8]=0', 'dst[8]=1'),
    ('topic_suffix', 'topic.len-10==name.len', 'topic.len-10!=name.len'),
    ('window', 'now-at<=as_u64(ticks)', 'now-at<as_u64(ticks)'),
    ('consumption', 'edges: consumed, player:, name:): return 0', 'edges: consumed, player:, name:): return 1'),
    ('player', 'presses[p]==player', 'presses[p]!=player'),
    ('generation', 'handle.generation!=store.generation', 'false'),
    ('release', 'if tag!=1: v.flags=1', 'if tag!=0: v.flags=1'),
    ('fold', 'if state.fold and state.fault!=4:', 'if state.fold and state.fault==4:'),
    ('arguments', 'if tag==4: state.args+=1', 'if tag==4: state.args+=0'),
    ('timing', 'src.read_u64_le(at)<=tick:', 'src.read_u64_le(at)<tick:'),
    ('message', 'msg.aux=payload+4+', 'msg.aux=payload+3+'),
    ('stable', 'return a.view<b.view', 'return a.view>b.view'),
]
# Keep unique shapes and faults, avoiding recompiling long idle runs.
representatives = {}
for t,f,x,q,c,a,b,d in harvest():
    if len(b)<=500 and len(d)<=1024:
        representatives.setdefault((f,x,len(b),len(d),q,a), (t,f,x,q,c,a,b,d))
smoke.extend(emit(i,row,literal) for i,row in enumerate(representatives.values()))
assert '\n'.join(smoke[len(tests)-len(admissions):]) == (root/'oracle/admissions.lsrk').read_text()
mutation_program=source+source_tests+'\n'.join(smoke)+'\n'
for name, original, changed in edits:
    assert mutation_program.count(original) == 1, (name,mutation_program.count(original))
    Path('mutant.lsrk').write_text(mutation_program.replace(original, changed))
    trial = subprocess.run([laser, 'test', 'mutant.lsrk'], stdout=subprocess.PIPE,
                           stderr=subprocess.STDOUT, text=True)
    Path(name+'.log').write_text(trial.stdout)
    assert trial.returncode and 'FAIL test_gc_' in trial.stdout, name
    print('rejected',name,flush=True)

summary = dict(topics=len(topics),kinds_and_anchors=len(rows), query_cases=len(cases),
               admissions_per_arm=len(admissions), tests=int(count), refused=[e[0] for e in edits])
Path('replay.json').write_text(json.dumps(summary,indent=2)+'\n')
