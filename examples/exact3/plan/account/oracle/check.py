"""Replay Rust's plan-level account classification in K and refuse seeded edits.

The oracle (corpus.rs) compiles every app and the contract tests' account
fixtures with the pinned compiler, derives variants, adds synthetic plans
and records Rust's needs_account_classification, account_call and
resource_sources. K decodes each plan Rust encoded and must agree on the
three arms. Lean must certify the public reach, and the native build must
pass its certify gate.
"""
import hashlib
import json
import os
from pathlib import Path
import platform
import shlex
import shutil
import subprocess
import sys
import tempfile

root = Path(__file__).resolve().parents[2]
here = Path(__file__).resolve().parent
sys.path.insert(0, str(root/'codec/oracle'))
sys.path.insert(0, str(here))
from source import source
from suite import build

env = os.environ
src = root/'account'
work = Path(tempfile.mkdtemp(prefix='plan_account_', dir=env['TMPDIR']))
print(work, flush=True)
laser = env['LASER']
rust = Path(env['RUST_TREE'])
binary = Path(shutil.which(laser))
sha = lambda p: hashlib.sha256(p.read_bytes()).hexdigest()
evidence = dict(host=platform.platform(), rungs={'1': [], '2': []}, files={},
                compiler_pin=env['K_PIN'], compiler_sha256=sha(binary),
                rustc=env['PLAN_TOOLCHAIN'], exact3_pin=env['EXACT3_PIN'])

PUBLIC = ('plan_each_code', 'plan_units_each_unit', 'plan_account_call',
          'plan_needs_account_classification', 'plan_resource_sources')
EXPECTED = {'plans': 112, 'variants': 70, 'needs': 81, 'calls': 78, 'scoped': 71}

MUTATIONS = [
    ('_account', 'if source.kind==PLAN_SOURCE_ORDINARY and plan_is_account_source(name):', 'if false:'),
    ('_credentialed', 'else if source.kind==PLAN_SOURCE_ORDINARY and plan_account_in(names: credentialed, spans:, data:, s: name):', 'else if false:'),
    ('_authorization', 'lower: b"authorization")', 'lower: b"authorizations")'),
    ('_cookie', 'lower: b"cookie")', 'lower: b"cookies")'),
    ('_secret', 'pat: b"{secret:")', 'pat: b"{secrets:")'),
    ('_host', 'host_owned: plan_host_owned(source))', 'host_owned: false)'),
    ('_empty', 'if scoped.len==0:\n\t\tdst.clear()\n', 'if scoped.len==0:\n'),
    ('_reply', 'if not plan_account_edge(edit edges:, read: action, dependent: slot): return PLAN_ACCOUNT_FAILED', 'let _=0'),
    ('_send_scope', 'and marked.at(slot-graph.derives)==0:', 'and false:'),
    ('_writes', 'if not plan_account_edge(edit edges:, read: action, dependent: graph.slots+slot): return PLAN_ACCOUNT_FAILED', 'let _=0'),
    ('_then', 'if not plan_account_edge(edit edges:, read: graph.slots+row.slot, dependent: graph.actions+row.then): return PLAN_ACCOUNT_FAILED', 'let _=0'),
    ('_placeholder', 'if not plan_account_edge(edit edges:, read: p, dependent: i): return PLAN_ACCOUNT_FAILED', 'let _=0'),
    ('_frame', 'arm=plan_regions_read(t: regions, cells:, data:, id: region).arm', 'arm=arm'),
    ('_resources', 'if index and table==PLAN_TABLE_RESOURCES:', 'if false:'),
    ('_derives', 'if index and table==PLAN_TABLE_DERIVES:', 'if false:'),
    ('_slots', 'if op==PLAN_ACCOUNT_OP_LOAD_SLOT:', 'if false:'),
    ('_mutation_reads', 'if index and table==PLAN_TABLE_MUTATIONS:', 'if false:'),
    ('_items', 'if op==PLAN_ACCOUNT_OP_LOAD_ITEM or op==PLAN_ACCOUNT_OP_LOAD_BOUND or op==PLAN_ACCOUNT_OP_LOAD_INDEX:', 'if false:'),
    ('_refresh', 'if op==PLAN_ACCOUNT_OP_REFRESH or op==PLAN_ACCOUNT_OP_MORE', 'if op==PLAN_ACCOUNT_OP_MORE'),
    ('_regions', '\tvar status=plan_account_region_edges(tables:, cells:, data:, code:, graph:, edit edges:)', '\tvar status: u32=0'),
    ('_handlers', 'if status==0: status=plan_account_handler_edges(', 'if false: status=plan_account_handler_edges('),
    ('_pages', 'if status==0: status=plan_account_page_edges(', 'if false: status=plan_account_page_edges('),
    ('_timers', 'if status==0: status=plan_account_timer_edges(', 'if false: status=plan_account_timer_edges('),
    ('_sequences', 'if status==0: status=plan_account_sequence_edges(', 'if false: status=plan_account_sequence_edges('),
    ('_gate_args', 'if status==0: status=plan_account_arg_edges(tables:, cells:, data:, code:, graph:, dependent: i, args: row.gate,',
     'if false: status=plan_account_arg_edges(tables:, cells:, data:, code:, graph:, dependent: i, args: row.gate,'),
    ('_first', 'if found!=PLAN_NONE: return found\n\tif tables.at(PLAN_TABLE_MUTATIONS)', 'if false: return found\n\tif tables.at(PLAN_TABLE_MUTATIONS)'),
    ('_no_resources', 'if tables.at(PLAN_TABLE_RESOURCES).rows==0: return false', 'let _=0'),
]
# Equivalent, so not seeded: removing the `mutations.rows==0` shortcut in
# plan_account_call. A Send names a mutation, so a plan with no mutations
# has no Send to find.


def run(*cmd, cwd=work, rung=2, negative=False, capture=False):
    label = shlex.join(list(map(str, cmd)))
    for folder, key in [(work, 'WORK'), (root, 'PLAN_SRC'), (laser, 'LASER'), (rust, 'RUST_TREE')]:
        label = label.replace(str(folder), '$'+key)
    print(label, flush=True)
    p = subprocess.run(cmd, cwd=cwd, stdout=subprocess.PIPE, stderr=subprocess.PIPE if capture else subprocess.STDOUT, text=True)
    row = dict(command=label, exit=p.returncode)
    evidence['rungs'][str(rung)].append(row)
    if bool(p.returncode) != negative:
        (work/'failure.log').write_text(p.stdout+(p.stderr or ''))
        raise RuntimeError((p.stdout+(p.stderr or ''))[-1800:])
    if '--json' in cmd:
        info = json.loads(p.stdout)
        if 'arms' in info:
            assert set(info['arms']) == {'native-o3', 'native-asan-ubsan', 'pilot'}
            assert bool(info['failed']) == negative and (negative or info['passed'] > 0)
            assert info['fuel_exhausted'] == 0
            row.update({k: info[k] for k in ['passed', 'failed', 'arms', 'pilot_fuel', 'fuel_exhausted']})
        else:
            assert info['lean_certify_ok'] and info['verification_mode'] == 'lean4'
            row.update(approved=info['lean_approved_sites'], sites=info['lean_total_sites'],
                       residual=len(info['lean_residuals']))
    return p.stdout


def oracle():
    """Build corpus.rs against the exact_plan build the compiler links."""
    out = run('cargo', 'build', '--offline', '--locked', '--release', '-p', 'contract', '--lib',
              '--message-format=json', cwd=rust, capture=True)
    rlibs = {}
    for line in out.splitlines():
        if not line.startswith('{'):
            continue
        msg = json.loads(line)
        if msg.get('reason') == 'compiler-artifact':
            name = msg['target']['name']
            libs = [f for f in msg['filenames'] if f.endswith('.rlib')]
            if name in ('exact_plan', 'contract') and libs:
                rlibs[name] = libs[0]
    assert set(rlibs) == {'exact_plan', 'contract'}, rlibs
    release = Path(env['CARGO_TARGET_DIR'])/'release'
    deps = sorted({str(f.parent) for f in release.rglob('*.rlib')} | {str(f.parent) for f in release.rglob('*.so')})
    run(env['PLAN_RUSTC'], '--edition=2021', '-C', 'opt-level=2', '-C', 'panic=abort', here/'corpus.rs',
        '--extern', 'exact_plan='+rlibs['exact_plan'], '--extern', 'contract='+rlibs['contract'],
        *['-Ldependency='+d for d in deps], '-o', 'corpus')
    run('./corpus', rust, 'corpus.bin')
    return work/'corpus.bin'


def lean():
    body = source('// '+' '.join(PUBLIC)+'\n')
    (work/'api.lsrk').write_text(body)
    run(laser, 'verify', 'api.lsrk', '--target=native64', '--lean', '--json', rung=1)
    (work/'probe.lsrk').write_text(source((here/'probe.lsrk').read_text()))
    run(laser, 'build', 'probe.lsrk', '--target=native64', '--release', '--lean',
        '--static-lib', 'libprobe.a', '--emit-abi', 'probeabi', rung=1)


def replay(corpus):
    body, counts = build(corpus)
    assert counts == EXPECTED, counts
    evidence['corpus'] = dict(counts=counts, sha256=sha(corpus))
    for suffix, before, after in [('', None, None), *MUTATIONS]:
        file = 'account'+suffix+'.lsrk'
        if suffix:
            assert body.count(before) == 1, before
        (work/file).write_text(body.replace(before, after) if suffix else body)
        run(laser, 'test', file, '--target=native64', '--pilot-fuel', '200000000', '--json',
            negative=bool(suffix))
        row = evidence['rungs']['2'][-1]
        if suffix:
            row['mutation'] = [before, after]
        else:
            assert row['passed'] == EXPECTED['plans'], row


lean()
replay(oracle())
evidence['files']['plan/src/collection/account.rs'] = 2
evidence['files']['plan/src/units.rs'] = 2
assert evidence['compiler_sha256'] == sha(binary)
assert evidence['compiler_pin'] == (Path(env['KPORT'])/'compiler-pin').read_text().strip()
evidence['ok'] = True
(src/'evidence.json').write_text(json.dumps(evidence, indent=2)+'\n')
print('account check passed', flush=True)
