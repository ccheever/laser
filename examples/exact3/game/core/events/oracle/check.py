import hashlib
import json
import os
import platform
import re
import subprocess
from pathlib import Path

root = Path(os.environ["E"])
laser = os.environ["LASER"]
source = Path("events.lsrk").read_text()
topics = re.findall(r"VECTOR (\d) ([a-f0-9]*)", Path("topics.log").read_text())
assert len(topics) == 76, len(topics)


def literal(data):
    return 'b"' + ''.join(f'\\x{x:02x}' for x in data) + '"'


tests = ['pub fn test_gc_events_topics() -> bool:']
for expected, data in topics:
    tests.append(f'\tif gc_development_topic_reserved({literal(bytes.fromhex(data))})!={["false","true"][int(expected)]}: return false')
tests.append('\treturn true')
def lit(x):
    return literal(bytes.fromhex(x))


rows = re.findall(r'(SLOT|KIND|ANCHOR) (.*)', Path('topics.log').read_text())
assert len(rows) == 27
for i, (kind, args) in enumerate(rows):
    if kind == 'KIND':
        a,b = args.split(' ')
        call = f'kind(src: {lit(a)}, cancel: {lit(b)})'
    elif kind == 'SLOT':
        a,b,c,d,e,f,g,h,j,k = args.split(' ')
        call = f'slot(src: {lit(a)}, sample: {lit(b)}, player: {c}, slot: {d}, owned: {e}, seen: {f}, want: {lit(g)}, view: {h}, present: {j}, x: {k})'
    else:
        a,b = args.split()
        call = f'anchor(src: {lit(a)}, ok: {b})'
    tests.extend([f'pub fn test_gc_events_{kind.lower()}{i}() -> bool:', f'\treturn gc_events_test_{call}'])
from frames import examples
admissions=list(examples(literal))
tests.extend(admissions)
source_tests = (root/'oracle/replay.lsrk').read_text()
program = source + source_tests + '\n'.join(tests) + '\n'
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
for name, original, changed in edits:
    assert program.count(original) == 1
    Path('mutant.lsrk').write_text(program.replace(original, changed))
    trial = subprocess.run([laser, 'test', 'mutant.lsrk'], stdout=subprocess.PIPE,
                           stderr=subprocess.STDOUT, text=True)
    Path(name+'.log').write_text(trial.stdout)
    assert trial.returncode and 'FAIL test_gc_' in trial.stdout, name


def lean(target):
    data = json.loads(Path(target+'.json').read_text())
    assert data['ok'] and data['verification_mode'] == 'lean4' and data['lean_certify_ok']
    approved = data['lean_approved_sites']
    return dict(approved=approved, residual=data['lean_total_sites'] - approved)


def pin(key, fallback):
    p = Path(os.getenv('KPORT', '.')) / (key+'-pin')
    return p.read_text().strip() if p.exists() else os.getenv(key.upper()+'_PIN', fallback)


receipt = dict(group='events', host=platform.platform(),
               compiler_pin=pin('compiler', hashlib.sha256(Path(laser).read_bytes()).hexdigest()),
               exact3_pin=pin('exact3', 'fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f'),
               source_sha256=hashlib.sha256(source.encode()).hexdigest(),
               rungs={'1': dict(commands=['laser verify events.lsrk --lean --target={native64,wasm32} --json',
                                           'laser build events.lsrk --lean --release --target={native64,wasm32}'],
                                native64=lean('native64'), wasm32=lean('wasm32')),
                      '2': dict(commands=['cargo build --offline --locked --release -p exact-game-core',
                                          'topics --nocapture --test-threads=1',
                                          'laser test replay.lsrk --target=native64', 'laser test mutant.lsrk per edit'],
                                topics=len(topics), kinds_and_anchors=len(rows), tests=int(count), refused=[e[0] for e in edits])})
(root/'evidence.json').write_text(json.dumps(receipt, indent=2)+'\n')
