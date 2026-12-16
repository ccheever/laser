"""Check the shared K the web groups import: Lean on both targets, the
tests beside each file on every native arm and on Wasm, and seeded faults
that the tests must refuse."""
import json
import os
from pathlib import Path
import platform
import shlex
import shutil
import subprocess
import sys

env = os.environ
work = Path(env['TMPDIR'])
laser = env['LASER']
evidence = dict(compiler_pin=env.get('K_PIN') or env['LASER_PIN'], host=platform.platform(),
                files={}, failures=[])
commands = evidence['commands'] = []
# Each shared file with the test file beside it.
FILES = {'plan_view.lsrk': 'tests.lsrk', 'file_map.lsrk': 'file_map_tests.lsrk',
         'style_parts.lsrk': 'style_parts_tests.lsrk', 'plan_view_more.lsrk': 'plan_view_more_tests.lsrk'}
# (label, good, bad): the good text occurs exactly once in its file.
FAULTS = {'plan_view.lsrk': [
    ('containing parent', 'p=regions[r*WEB_VIEW_REGION+1]', 'p=regions[r*WEB_VIEW_REGION+2]'),
    ('binding kind', 'if bindings[b]==kind and bindings[b+1]==id', 'if bindings[b+1]==id'),
    ('route input press', 'if inputs[i]==h: return 0', 'if inputs[i]==h: return 1'),
    ('parameter bound', 'if p<actions[action*WEB_VIEW_ACTION+2]: return p', 'if p<=actions[action*WEB_VIEW_ACTION+2]: return p'),
    ('literal return', 'code[off+5]!=40', 'code[off+5]!=41'),
    ('literal length', 'if len!=6 or off>code.len', 'if off>code.len'),
    ('baked ordinal', 'arm-first==ordinal', 'arm-first>=ordinal'),
    ('baked absent', 'if ordinal==WEB_VIEW_NONE: return true', 'if ordinal==WEB_VIEW_NONE: return false'),
    ('component child', 'and component[r]==0: return r', ': return r'),
    ('arm reference', 'if arms[a]>=nr: return false', 'if arms[a]>nr: return false'),
    ('span end', 'return first<=size and count<=size-first', 'return first<=size and count<size-first'),
    ('handler action', 'if handlers[h*WEB_VIEW_HANDLER+1]>=nc: return false', 'if handlers[h*WEB_VIEW_HANDLER+1]>nc: return false'),
    ('loop bound', 'if a==WEB_VIEW_NONE or a>=arms.len: return WEB_VIEW_NONE', 'if a==WEB_VIEW_NONE: return WEB_VIEW_NONE'),
    ('string length', 'len!=want.len', 'len<want.len'),
    ('node parent', 'web_view_ref(id: nodes[at+1], size: nn)', 'web_view_ref(id: nodes[at+1], size: nr)'),
], 'file_map.lsrk': [
    ('prefix order', '\tif len<key.len: return -1', '\tif len<key.len: return 1'),
    ('byte order', '\t\tif a<b: return -1', '\t\tif a<=b: return -1'),
    ('lower step', '<0: lo=mid+1', '<=0: lo=mid+1'),
    ('replace in place', 'found=web_files_cmp(bytes:, off: f.path, len: f.path_len, key: path)==0', 'found=false'),
    ('replaced length', 'index[r]=WebFile(path: f.path, path_len: f.path_len, body:, body_len: content.len)', 'index[r]=WebFile(path: f.path, path_len: f.path_len, body:, body_len: f.body_len)'),
    ('insert shift', 'while i>r:', 'while i>r+1:'),
    ('remove shift', 'for i in r+1..<index.len:', 'for i in r+2..<index.len:'),
    ('splice suffix', 'for i in at+remove..<f.body_len:', 'for i in at..<f.body_len:'),
    ('splice range', 'if at>f.body_len or remove>f.body_len-at: return false', 'if at>f.body_len: return false'),
    ('suffix offset', 'at: f.path_len-suffix.len, want: suffix', 'at: 0, want: suffix'),
    ('rfind start', 'var at=f.body_len-needle.len+1', 'var at=f.body_len-needle.len'),
    ('store length', 'v: f.body_len', 'v: f.path_len'),
    ('load bound', '\t\tif m>flat.len-at: return false\n', ''),
    ('valid order', '!=-1: return false', '==1: return false'),
    ('span end', 'return off<=size and len<=size-off', 'return off<=size'),
    ('stored size', 'n+=8+', 'n+=4+'),
], 'plan_view_more.lsrk': [
    ('surface mode', 'if surfaces[at]>1: return false', 'if surfaces[at]>2: return false'),
    ('surface count', 'surface.len!=nodes.len/WEB_MORE_NODE', 'surface.len>nodes.len/WEB_MORE_NODE'),
    ('surface reference', 'web_more_ref(id: surface[n], size: ns)', 'web_more_ref(id: surface[n], size: ns+1)'),
    ('route parent', 'web_more_ref(id: routes[at+2], size: nr)', 'web_more_ref(id: routes[at+2], size: nr+1)'),
    ('route render', 'routes[at+5]>3', 'routes[at+5]>4'),
    ('route paint', 'routes[at+7]>1', 'routes[at+7]>2'),
    ('route arm ordinal', 'size: regions[g*WEB_MORE_REGION+9])', 'size: regions[g*WEB_MORE_REGION+9]+1)'),
    ('derive owner', 'web_more_ref(id: derives[d*WEB_MORE_DERIVE], size: arms.len)', 'web_more_ref(id: derives[d*WEB_MORE_DERIVE], size: arms.len+1)'),
    ('timer action', 'if timers[at]>=actions: return false', 'if timers[at]>actions: return false'),
    ('timer key span', 'web_more_span(first: timers[at+5], count: timers[at+6], size: code)', 'web_more_span(first: timers[at+5], count: timers[at+6], size: code+1)'),
    ('use definition', 'if uses[at]>=defs: return false', 'if uses[at]>defs: return false'),
    ('frame use', 'if use_frames[at]>=nu: return false', 'if use_frames[at]>nu: return false'),
    ('use action target', 'if use_actions[at]>=actions: return false', 'if use_actions[at]>actions: return false'),
    ('mutation mode', 'if mutations[at+4]>2: return false', 'if mutations[at+4]>3: return false'),
    ('mutation then', 'web_more_ref(id: mutations[at+1], size: actions)', 'web_more_ref(id: mutations[at+1], size: actions+1)'),
    ('region component', 'and component[r]==0: return r', ': return r'),
    ('use baked', 'not web_view_baked_arm(regions:, arms:, baked:, arm:): return WEB_MORE_NONE\n\tlet nu', 'false: return WEB_MORE_NONE\n\tlet nu'),
    ('route name length', 'len==name.len:', 'len>=name.len:'),
], 'style_parts.lsrk': [
    ('live bound', 'if style>65535: return false', 'if style>65536: return false'),
    ('static kind', 'id: WEB_STYLE_STATIC, text:)', 'id: WEB_STYLE_LINK, text:)'),
    ('static count', 'if css[r].id==WEB_STYLE_STATIC: n+=1', 'if css[r].id>=WEB_STYLE_STATIC: n+=1'),
    ('live count', 'if css[r].id<=65535: n+=1', 'if css[r].id<65535: n+=1'),
    ('nth step', '\t\t\tseen+=1', '\t\t\tseen+=2'),
    ('link last', 'if css[r].id==WEB_STYLE_LINK: found=r', 'if css[r].id==WEB_STYLE_LINK and found==WEB_STYLE_NONE: found=r'),
    ('text length', 'if c.len!=want.len or', 'if c.len<want.len or'),
    ('declare bit', 'declared[w]|(as_u64(1)<<as_u64(style%64))', 'declared[w]|(as_u64(1)<<as_u64(style%63))'),
    ('declared test', '&1)==1', '&1)==0'),
    ('paint index', 'let at=web_style_static_count(css:)', 'let at=css.len'),
    ('paint bound', 'if part>1 or k>=paint.len/2', 'if part>2 or k>=paint.len/2'),
    ('load id', '\t\tif id>65535 and id!=WEB_STYLE_STATIC and id!=WEB_STYLE_LINK: return false\n', ''),
    ('load length', '\t\tif n>flat.len-at: return false\n\t\tif id>', '\t\tif n>flat.len: return false\n\t\tif id>'),
    ('store size', 'if as_u64(at)+8+as_u64(c.len)>as_u64(dst.len): return -1', 'if as_u64(at)+8+as_u64(c.len)>=as_u64(dst.len): return -1'),
    ('store span', 'if not web_style_span(off: c.text, len: c.len, size: bytes.len): return -2', 'if not web_style_span(off: c.text, len: 0, size: bytes.len): return -2'),
    ('stored size', 'n+=8+as_u64(css[r].len)', 'n+=4+as_u64(css[r].len)'),
    ('span end', 'return off<=size and len<=size-off', 'return off<=size and len<size-off'),
]}


def clean(text):
    for k in ('LASER', 'TMPDIR', 'CARGO_TARGET_DIR', 'LASER_CACHE_DIR'):
        if k in env:
            text = text.replace(env[k], '$'+k).replace(str(Path(env[k]).resolve()), '$'+k)
    return text.replace(str(Path.cwd()), '$SHARED')


def run(*cmd, reject=False):
    label = clean(shlex.join(map(str, cmd)))
    commands.append(label)
    print(label[:140], flush=True)
    p = subprocess.run(list(map(str, cmd)), capture_output=True, text=True)
    if bool(p.returncode) != reject:
        raise RuntimeError(clean(label+'\n'+p.stdout[-3000:]+p.stderr[-3000:]))
    return p.stdout


def test(folder, tests):
    # Update 7: one file per call, a long native timeout on a loaded
    # machine, and the file's entry must be complete. An entry error or
    # an invalidated (timed out) entry is neither a pass nor a refusal.
    cmd = [laser, 'test', str(folder/tests), '--json', '--native-timeout-ms', '3600000']
    p = subprocess.run(cmd, capture_output=True, text=True)
    commands.append(clean(shlex.join(cmd)))
    try:
        result = json.loads(p.stdout)
    except ValueError:
        raise RuntimeError(clean('no JSON from laser test\n'+p.stdout[-1500:]+p.stderr[-1500:]))
    entries = result.get('entries', [])
    if (result.get('test_report_version') != 2 or len(entries) != 1
            or entries[0]['status'] != 'complete' or result.get('entry_errors')):
        raise RuntimeError(clean(f'incomplete laser test run (exit {p.returncode}): '
                                 + json.dumps({k: result.get(k) for k in ('entry_errors', 'entries')})[:3000]))
    result['exit'] = p.returncode
    return result


def main():
    # `python3 oracle/check.py FILE...` checks only those files and keeps
    # the other files' rows of evidence.json.
    only = [a for a in sys.argv[1:] if a.endswith('.lsrk')]
    if only:
        before = json.loads(Path('evidence.json').read_text())
        evidence['files'] = before.get('files', {})
        commands.extend(before.get('commands', []))
    for name, tests in FILES.items():
        if only and name not in only:
            continue
        row = evidence['files'][name] = {'tests': tests}
        for target in ('native64', 'wasm32'):
            data = json.loads(run(laser, 'verify', name, '--lean', '--target='+target, '--json'))
            assert data['ok'] and data['lean_certify_ok'], data
            row[target] = dict(approved=data['lean_approved_sites'],
                               residual=data['lean_total_sites']-data['lean_approved_sites'])
        result = test(Path('.'), tests)
        declared = Path(tests).read_text().count('pub fn test_')
        assert result['ok'] and result['exit'] == 0 and result['passed'] == declared and result['failed'] == 0, result
        assert result['arms'] == ['native-o3', 'native-asan-ubsan', 'pilot'], result['arms']
        row.update(passed=result['passed'], arms=result['arms'])
        wasm = work/(Path(tests).stem+'.wasm')
        run(laser, 'build', tests, '--release', '--lean', '--target=wasm32', '-o', wasm)
        row['wasm_tests'] = int(run('node', 'oracle/wasm.mjs', wasm, str(declared)))
        assert row['wasm_tests'] == declared
        # Seeded faults: a mutated copy beside an unchanged test file.
        row['refused'] = []
        source = Path(name).read_text()
        seeded = work/'seeded'
        for label, good, bad in FAULTS.get(name, []):
            assert source.count(good) == 1, (name, good)
            if seeded.exists():
                shutil.rmtree(seeded)
            seeded.mkdir()
            for other in Path('.').glob('*.lsrk'):
                shutil.copyfile(other, seeded/other.name)
            (seeded/name).write_text(source.replace(good, bad))
            refused = test(seeded, tests)
            assert not refused['ok'] and refused['exit'] == 1 and refused['failed'] > 0, (name, label, refused)
            row['refused'].append(label)
        print(name, row['passed'], 'tests,', row['wasm_tests'], 'on wasm,', len(row['refused']), 'faults refused', flush=True)


try:
    main()
except Exception as error:
    evidence['failures'].append(clean(str(error) or repr(error)))
    raise
finally:
    Path('evidence.json').write_text(json.dumps(evidence, indent=2)+'\n')
