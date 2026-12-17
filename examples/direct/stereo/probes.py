"""Probe portable proof coverage and reject machine mutations against stereo.cases."""
import json
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory

laser = Path(sys.argv[1] if len(sys.argv) > 1 else '../laser').resolve()
src = Path('stereo.lsrk').read_text()
listing = Path('stereo.lsrm').read_text()

def run(*args):
    return subprocess.run([laser, *args], capture_output=True, text=True)

def check_k(tag, text):
    name = work / (tag + '.lsrk')
    name.write_text(text)
    reply = run('verify', name, '--lean', '--json')
    doc = json.loads(reply.stdout)
    actual = (reply.returncode, doc["lean_approved_sites"], len(doc["lean_residuals"]),
              [p["status"] for p in doc["postconditions"]])
    expected = {
        'original': (0, 5, 0, []),
        'unguarded': (0, 4, 1, []),
        'unchecked_mode': (0, 4, 1, []),
        'range_in': (0, 3, 2, []),
        'range_out': (1, 5, 0, ['Unproved']),
        'post': (0, 5, 0, ['Proved']),
        'post_caller': (1, 5, 0, ['Proved', 'Unproved']),
        'post_guarded': (0, 5, 0, ['Proved', 'Proved']),
    }
    if actual != expected[tag]:
        raise RuntimeError((tag, actual))
    print(tag, 'exit', reply.returncode, 'ok', doc['ok'], 'Lean', doc['lean_approved_sites'],
          '/', doc['lean_total_sites'], 'residuals', len(doc['lean_residuals']),
          'ensures', [p['status'] for p in doc['postconditions']], flush=True)

def mutation(tag, text, replay=False):
    name = work / (tag+'.lsrm')
    name.write_text(text)
    if replay:
        reply = run('test-region', 'stereo.lsrk', name, '--replay', 'stereo.cases',
                    '--exact-body', '--caller', 'shape', '--json')
    else:
        reply = run('query', 'region', 'stereo.lsrk', name, '--strict')
    message = reply.stderr + reply.stdout
    marker = {
        'helper': 'unsupported Arm64 instruction bl pack_eight',
        'clobber': 'x2 from dispatch not preserved',
        'early_store': 'can precede tail',
        'missing_low': 'undefined input v16',
        'short': 'byte range 4..8',
        'rounding': 'Pilot Int(',
    }[tag]
    if reply.returncode == 0 or marker not in message:
        raise RuntimeError((tag, message[-240:]))
    line = next(line for line in message.splitlines() if marker in line)
    print(tag, 'exit', reply.returncode, line.strip()[:225], flush=True)

with TemporaryDirectory(dir='.') as temp:
    work = Path(temp)
    # One full vector and a tail, with an invalid selector. Check the
    # caller returns without entering the leaf or touching any output.
    extra = work / 'invalid.cases'
    nine = json.dumps(list(range(9)), separators=(',', ':'))
    dest = json.dumps(list(range(91, 100)), separators=(',', ':'))
    extra.write_text(Path('stereo.cases').read_text() + f'{nine} {dest} 2 => 0 {dest}\n')
    reply = run('test-region', 'stereo.lsrk', 'stereo.lsrm', '--replay', extra,
                '--exact-body', '--caller', 'shape', '--json')
    if reply.returncode:
        raise RuntimeError((reply.stdout[-300:], reply.stderr[-300:]))
    report = json.loads(reply.stdout)
    if not (report['passed'] and report['cases'] == report['expected_cases'] == 129
            and report['cases_without_calls'] == 15 and report['region_calls'] == 114):
        raise RuntimeError(report)
    print('Invalid 9-frame mode rejected without output changes or a leaf call.')
    check_k('original',src)
    check_k('unguarded',src.replace('  if src.len!=dst.len: return 0\n',''))
    check_k('unchecked_mode',src.replace('  if mode>1: return 0\n',''))
    check_k('range_in',src.replace('  let a=', '  requires primary<=65535\n  requires cross<=65535\n  let a='))
    check_k('range_out',src.replace('  let a=', '  ensures result<=65535\n  let a='))
    check_k('post',src.replace('  for i','  ensures result==1\n  for i'))
    combined = src.replace('  for i','  ensures result==1\n  for i').replace(
        '  if mode>1','  ensures result<=1\n  if mode>1')
    check_k('post_caller', combined)
    check_k('post_guarded', combined.replace('  return matrix(src:,edit dst:,mode:)',
        '  let status=matrix(src:,edit dst:,mode:)\n  if status>1: return 0\n  return status'))
    pack = listing[listing.index('    shrn v0.4h'):listing.index('    subs x3')]
    mutation('helper',listing.replace(pack,'    bl pack_eight\n')+'  pack_eight:\n'+pack+'    ret\n')
    mutation('clobber',listing.replace('  side:\n','  side:\n    mov x2, #0\n'))
    mutation('early_store',listing.replace('before_store start', 'before_store tail'))
    mutation('missing_low',listing.replace('    shrn v0.4h, v4.4s, #2\n','').replace(
        'shrn2 v0.8h','shrn2 v16.8h'))
    mutation('short',listing.replace('    ldr w8, [x0], #4','    ldr w8, [x0, #4]'),True)
    mutation('rounding',listing.replace('shrn v0.4h','rshrn v0.4h'),True)

# Exhaustive arithmetic identities for individual input codes and every
# possible weighted numerator. These checks do not execute the native leaf.
for value in range(-32768, 32768):
    code = value % 65536
    biased = code ^ 32768
    if biased != value + 32768 or (biased ^ 65535) + 1 != 32768 - value:
        raise RuntimeError(('input', value))
for total in range(-131072, 131070):
    wanted = total // 4
    narrowed = ((total % (1 << 32)) >> 2) & 65535
    tail = ((total + 131072) >> 2) ^ 32768
    if not -32768 <= wanted <= 32767 or narrowed != wanted % 65536 or tail != narrowed:
        raise RuntimeError(('numerator', total))
print('Arithmetic identities passed for 65,536 PCM codes and 262,142 weighted numerators.')
