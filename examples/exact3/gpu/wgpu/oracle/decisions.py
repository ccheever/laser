"""Perturb successful K answers. A panic, status error or call marker is insufficient."""
import json, os, re
from pathlib import Path

# Conditions select an answer the paired test actually consumes. Use another
# valid tag or mutate an initialized output byte, never the ABI status.
portable = {name: ('true', 'out_ret ^= 1', name) for name in (
    'format compare topology vertex step front index filter mipmap address store '
    'blend stencil texture_usage buffer_usage features meter').split()}
portable.update(
    address=('true', 'out_ret = (out_ret + 1) % 3', 'address'),
    samples=('true', 'out_ret = 2', 'samples'),
    binding=('true', 'out_ret ^= 1u64 << 32', 'binding'),
    feature_error=('!dst.is_empty()', 'dst[0] ^= 1', 'feature_error'),
    canvas_descriptor=('true', 'out_ret.width ^= 1', 'canvas_descriptor'),
    canvas=('got == 0', 'out_ret = 1', 'canvas'),
    surface_reason=('!dst.is_empty()', 'dst[0] ^= 1', 'surface_reason'))
live = dict(
    surface_edit=('attached && out_ret == 2', 'out_ret = 1', 'surface_edit'),
    target=('op == 2', 'out_ret &= !32', 'target'),
    receipt=('op == 0', 'slot[2] ^= 1', 'receipt'),
    seed_belt=('option == 0', 'belt[7] = 0', 'excess'),
    feed=('out_ret == 2', 'out_ret = 0', 'feed'),
    copy=('!dst.is_empty()', 'dst[0] ^= 1', 'copy'),
    flush=('out_ret == 1', 'out_ret = 0', 'flush'),
    trim=('out_ret & 4 != 0', 'out_ret &= !4', 'pool'),
    pool_limit=('true', 'out_ret += 1', 'pool'),
    chunk_size=('true', 'out_ret += 8', 'free'),
    belt=('event == 4', 'out_ret = 0', 'free'))


def check_inventory():
    native = ''.join(Path('oracle/adapter/'+name).read_text() for name in ('convert.rs','upload.rs'))
    native += Path('oracle/adapter/surface.py').read_text().split("p=src/'browser.rs'")[0]
    browser=Path('oracle/adapter/surface.py').read_text().split("p=src/'browser.rs'")[1]
    native += browser.split("s=body(s,'canvas_config('")[1].split("s=replace(s,'let got")[0]
    bindings = set(re.findall(r'k::wg_(\w+)', native))
    if bindings != set(portable) | set(live):
        raise SystemExit(f'answer checks differ from native driver calls: {bindings ^ (set(portable) | set(live))}')


def perturb(op):
    if op=='wg_callback':
        return '\n    if loss && super::change_answer("wg_callback") { out_ret ^= 1; }'
    if op=='wg_platform_reason':
        return '\n    if code == 0 && !dst.is_empty() && super::change_answer("wg_platform_reason") { dst[0] ^= 1; }'
    if op=='wg_example':
        return '\n    if out_ret == 8 && super::change_answer("wg_example") { out_ret=0; }\n    if out_ret as u32 == 6 && super::change_answer("wg_example") { dst[0] ^= 1; }'

    change = {**portable, **live}.get(op[3:]) if op.startswith('wg_') else None
    if not change:
        return ''
    guard, action, _ = change
    return f'\n    if ({guard}) && super::change_answer("{op}") {{ {action}; }}'


def probe(gpu, run, cargo, hardware, expected=None):
    check_inventory()
    source = gpu/'wgpu/src/upload.rs'
    original = source.read_bytes()
    case = 'upload::' + ('live_answers' if hardware else 'portable_answers')
    try:
        # Compare the actual descriptor body from each browser module on native.
        browser=(gpu/'wgpu/src/browser.rs').read_text()
        descriptor=browser[browser.index('fn canvas_config('):]
        probe=Path('oracle/decisions.rs').read_text().replace('fn portable_answers() {',
            'fn portable_answers() {\n    use exact_gpu_device::Size;\n'+descriptor+'\n')
        session=(gpu/'wgpu/src/lib.rs').read_text()
        callback=session[session.index('    fn callbacks('):session.index('    fn reply(')]
        mock=Path('oracle/callback.rs').read_text().replace('// CALLBACK_REGISTRATION',callback)
        source.write_bytes(original + b'\n' + probe.encode() + mock.encode())
        artifacts = run(*cargo, '--lib', '--no-run', '--message-format=json', cwd=gpu)
        exe, = [row['executable'] for row in map(json.loads, (line for line in artifacts.splitlines()
                if line.startswith('{'))) if row.get('executable') and row['profile']['test']]
        def answers():
            out = run(exe, case, '--exact', '--nocapture', cwd=gpu)
            assert '1 passed' in out
            rows = re.findall(r'^ANSWER (\w+) (.+)$', out, re.M)
            assert rows and len(dict(rows)) == len(rows)
            return dict(rows), out

        actual, _ = answers()
        if expected is None:
            return actual
        assert actual == expected, (actual, expected)
        rejected = {}
        checks=live if hardware else dict(portable,callback=('loss','signal','callback'))
        for name, (_, _, key) in checks.items():
            op = 'wg_' + name
            os.environ['WG_CHANGE_ANSWER'] = op
            try:
                changed, output = answers()
            finally:
                del os.environ['WG_CHANGE_ANSWER']
            if ('WG_CHANGED '+op not in output or changed.keys() != actual.keys()
                    or changed[key] == expected[key]):
                raise SystemExit(f'{op}: successful answer was skipped or discarded at {key}')
            rejected[op] = dict(field=key, reference=expected[key], changed=changed[key])
        return rejected
    finally:
        source.write_bytes(original)
