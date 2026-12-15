"""Private input snapshot, queue, and press-limit differential vectors."""
from pathlib import Path
import json
import os
import re
import subprocess

root = Path(os.environ["E"])
laser = os.environ["LASER"]
source = Path("events.lsrk").read_text()
helpers = (root / "oracle/private.lsrk").read_text()
cases = []


def literal(s):
    return 'b"' + ''.join(f'\\x{x:02x}' for x in bytes.fromhex(s)) + '"'


for line in Path('private.log').read_text().splitlines():
    if not line.startswith("EV "):
        continue
    kind, src, *rest = line[3:].split(' ')
    arg = f'src: {literal(src)}'
    if kind == 'validate':
        now, code = rest
        expr = f'gc_events_validate({arg}, now: {now}, slots: false)=={code}'
    elif kind == 'save':
        version, hashing, want = rest
        expr = f'gc_events_test_save({arg}, version: {version}, hashing: {hashing}, want: {literal(want)})'
    elif kind == 'digest':
        omit, expected = rest
        expr = f'gc_events_test_digest({arg}, omit: {omit}, expected: {expected})'
    elif kind == 'limit':
        player, name, refused = rest
        expr = f'gc_input_check_press({arg}, player: {player}, name: {literal(name)}, fault: 0)=={refused}'
    else:
        assert kind == "insert"
        tick, rank = rest
        expr = f'gc_events_test_insert({arg}, tick: {tick}, rank: {rank})'
    cases.append((kind, expr))


def entry(name, expression):
    return f'pub fn test_gc_events_{name}() -> bool:\n\treturn {expression}\n'


def run(file, program):
    Path(file+'.lsrk').write_text(program)
    result = subprocess.run([laser, 'test', file+'.lsrk', '--target=native64'],
                            stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    Path(file+'.log').write_text(result.stdout)
    print(result.stdout[-1600:])
    return result


assert len(cases) > 0
tests = ''.join(entry(kind+str(i), expr) for i,(kind,expr) in enumerate(cases))
assert tests == (root/'oracle/pending_cases.lsrk').read_text()
baseline = run('pending_checks', source+helpers+tests)
assert baseline.returncode == 0 and f'{len(cases)}/{len(cases)} passed' in baseline.stdout

# Compile separate function copies in one program. Each mutant test calls
# just its own modified body. The baseline above must pass the same input.
edits = [
    ('backwards', 'validate', 'if tick<prev: return 11', 'if tick<prev: return 0'),
    ('too_many', 'validate', 'return 12', 'return 0'),
    ('stale_move', 'validate', 'src.read_u64_le(at)<now', 'src.read_u64_le(at)>now'),
    ('wrong_phase', 'validate', 'src[p+20]!=1', 'src[p+20]!=0'),
    ('orphan', 'validate', 'if not found: return 14', 'if not found: return 0'),
    ('duplicate', 'validate', 'if duplicate: return 15', 'if duplicate: return 0'),
    ('v3', 'save', 'if version==3:', 'if version==4:'),
    ('hash_idle', 'save', 'hashing and not s.active', 'hashing and s.active'),
    ('move_order', 'digest', 'anchors: group==1)>key', 'anchors: group==1)<key'),
    ('omit', 'digest', 'group==0 and omit', 'group==0 and not omit'),
    ('action_cap', 'limit', 'if used>=GC_PLAYER_INPUT_MAX_ACTIONS', 'if used>GC_PLAYER_INPUT_MAX_ACTIONS'),
    ('repeat', 'limit', 'if gc_events_same(src:, p:, name:): return 0',
                        'if gc_events_same(src:, p:, name:): return 1'),
    ('equal_tick', 'insert', 'if ticks[mid]<=tick', 'if ticks[mid]<tick'),
    ('arg_rank', 'insert', 'if tags[i]==4', 'if tags[i]==3'),
]
names = dict(validate='gc_events_validate', save='gc_events_pending', digest='gc_events_hash_moves',
             limit='gc_input_check_press', insert='gc_events_insertion')


def function(program, name):
    return re.search(r'^(?:pub )?fn '+name+r'\(.*\n(?:\t.*\n)+', program, re.M).group()


mutants = []
for name, kind, before, after in edits:
    symbol = names[kind]
    body = function(source, symbol)
    assert body.count(before)==1, name
    body = body.replace(before,after)
    if kind in ('digest','save','insert'):
        body += function(helpers, 'gc_events_test_'+kind)
    for i, (other, expr) in enumerate(cases):
        if other == kind:
            body += entry('mutant_'+name+'_'+str(i), expr)
    body = re.sub(r'\b' + re.escape(symbol) + r'\b', symbol + '_' + name, body)
    body = body.replace('gc_events_test_'+kind, 'gc_events_test_'+kind+'_'+name)
    mutants.append(body)
trial = run('pending_mutants', source+''.join(mutants))
assert trial.returncode
for name, *_ in edits:
    assert 'FAIL test_gc_events_mutant_'+name+'_' in trial.stdout, name
Path('private.json').write_text(json.dumps(dict(tests=len(cases), refused=[e[0] for e in edits])))
