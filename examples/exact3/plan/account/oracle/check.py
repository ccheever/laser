"""Replay Rust's account classification and envelopes in K and refuse seeded edits.

The classification oracle (corpus.rs) compiles every app and the contract
tests' account fixtures with the pinned compiler, derives variants, adds
synthetic plans and records Rust's needs_account_classification,
account_call and resource_sources. K decodes each plan Rust encoded and
must agree on the three arms.

The envelope oracle (envelope.rs) records Rust's account origin and
served paged envelopes: every decoder, admission and reader, seeded byte
edits, plan edits validation reads, and each paging and URL query. The
release build of oracle/envelope_probe.lsrk replays every record
(drive.rs). One record of each op and outcome replays on the three arms.

The AccountFrameWork oracle (workgen.rs, work.rs) compiles the sources
contract/tests/account_work.rs builds and compares K's account-work
counters with an account-work build of exact_plan in its own target.

Lean must certify the public reach, and each native build must pass its
certify gate.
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
import envelopes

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
          'plan_needs_account_classification', 'plan_resource_sources',
          'plan_account_keep_sealed', 'plan_collection_plan_from_plan_account',
          'plan_collection_plan_decode_account', 'plan_collection_plan_decode_with_account',
          'plan_collection_plan_needs_account_classification', 'plan_collection_plan_classifications',
          'plan_paging_new', 'plan_paging_body_cursor', 'plan_paging_query_param_ok',
          'plan_paging_query_collision', 'plan_collection_plan_from_plan_paged',
          'plan_collection_plan_decode_paged', 'plan_collection_plan_decode_with_paging')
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

ENV_EXPECTED = {'op1': 91, 'op2': 91, 'op3': 16, 'op4': 295, 'op5': 295, 'op6': 253,
                'ok': 513, 'format': 129, 'refused': 385, 'links': 14, 'cases': 1041}
ENV_MUTATIONS = [
    ('_authority', 'if d.authority!=PLAN_COLLECTION_ORIGIN or d.served!=PLAN_NONE: return', 'if false: return'),
    ('_policy', 'if partition.policy!=PLAN_ACCOUNT_POLICY_KEEP_SEALED: return', 'if false: return'),
    ('_fetched', '\tif fetched!=PLAN_NONE:\n', '\tif false:\n'),
    ('_projection', 'if projection==2: return', 'if false: return'),
    ('_source', 'if projection==0: return', 'if false: return'),
    ('_field_name', 'if plan_account_field(data.tail(at.offset).take(at.len))!=as_u32(PLAN_ACCOUNT_TYPE_STRING): return false', 'let _=0'),
    ('_field_type', 'if field.ty>=types.rows or plan_types_read(t: types, cells:, data:, id: field.ty).kind.wire!=PLAN_ACCOUNT_TYPE_STRING: return false', 'let _=0'),
    ('_no_fields', 'if row.kind.wire!=PLAN_ACCOUNT_TYPE_RECORD or row.fields.len==0: return false', 'if row.kind.wire!=PLAN_ACCOUNT_TYPE_RECORD: return false'),
    ('_validate_decode', 'let refused=plan_account_partition_validate(partition: read,', 'let refused=plan_collection_status(name: plan_collection_empty_text(), reason: 0)\n\tlet _=plan_account_partition_validate(partition: read,'),
    ('_validate_encode', 'let refused=plan_account_partition_validate(partition:, d:,', 'let refused=plan_collection_status(name: plan_collection_empty_text(), reason: 0)\n\tlet _=plan_account_partition_validate(partition:, d:,'),
    ('_account_digest', 'if digest!=PLAN_ACCOUNT_ORIGIN_DIGEST: return', 'if false: return'),
    ('_settings_trailing', 'if left!=0: return plan_collection_format(plan_error(tag: PLAN_TRAILING_BYTES, x: as_u64(left), y: 0))\n\tlet size', 'let size'),
    ('_account_trailing', 'if rest!=0: return plan_collection_format(plan_error(tag: PLAN_TRAILING_BYTES, x: as_u64(rest), y: 0))\n\tpartition=read', 'partition=read'),
    ('_with_account', 'if plan_account_digest_is(source:, digest: PLAN_ACCOUNT_ORIGIN_DIGEST):', 'if false:'),
    ('_cache', 'if answer!=0: return answer==2', 'let _=answer'),
    ('_pages', 'if p.max_pages<1 or p.max_pages>1000: return bad', 'if p.max_pages<1: return bad'),
    ('_pages_zero', 'if p.max_pages<1 or p.max_pages>1000: return bad', 'if p.max_pages>1000: return bad'),
    ('_get', 'b: b"GET"): return bad', 'b: data.tail(method.offset).take(method.len)): return bad'),
    ('_body', 'if plan_account_span(spans:, id: fetch.body.index).len!=0: return bad', 'let _=0'),
    ('_asked', 'if plan_paging_asked(tables:, cells:, data:, spans:, source: name): return bad', 'let _=0'),
    ('_sends', 'if sends==1: return bad', 'let _=0'),
    ('_prefix', 'if plan_paging_prefix(tokens:, owned:, a:, b:, end:): return false', 'let _=0'),
    ('_prefix_rev', 'if plan_paging_prefix_rev(tokens:, owned:, a:, b:, end:): return false', 'let _=0'),
    ('_items_pointer', 'if a==PLAN_NONE: return false', 'let _=0'),
    ('_cursor_pointer', 'if b==PLAN_NONE: return false', 'let _=0'),
    ('_query_ok', 'if not plan_paging_query_param_ok(query): return false', 'let _=0'),
    ('_collision', 'return not plan_paging_query_collision(url:, name: query)', 'return true'),
    ('_link', 'else if p.next_kind!=PLAN_PAGED_LINK or p.cursor_pointer.len!=0 or p.query_param.len!=0:', 'else if false:'),
    ('_link_query', 'or p.cursor_pointer.len!=0 or p.query_param.len!=0:', 'or p.cursor_pointer.len!=0:'),
    ('_length', 'if name.len==0 or name.len>256: return false', 'if name.len==0: return false'),
    ('_empty_name', 'if name.len==0 or name.len>256: return false', 'if name.len>256: return false'),
    ('_ascii_space', 'if c<=32 or (c>=127 and c<=160): return true', 'if c<32 or (c>=127 and c<=160): return true'),
    ('_c1', 'if c<=32 or (c>=127 and c<=160): return true', 'if c<=32 or c==127 or c==160: return true'),
    ('_delims', 'if c==63 or c==38 or c==61 or c==35: return true', 'if c==63 or c==38 or c==61: return true'),
    ('_ogham', 'if c==5760 or (c>=8192 and c<=8202): return true', 'if c>=8192 and c<=8202: return true'),
    ('_quads', 'if c==5760 or (c>=8192 and c<=8202): return true', 'if c==5760 or (c>=8193 and c<=8202): return true'),
    ('_ideographic', '\treturn c==8232 or c==8233 or c==8239 or c==8287 or c==12288', '\treturn c==8232 or c==8233 or c==8239 or c==8287'),
    ('_narrow', '\treturn c==8232 or c==8233 or c==8239 or c==8287 or c==12288', '\treturn c==8232 or c==8233 or c==8287 or c==12288'),
    ('_plus', '\t\tif c==43:\n\t\t\tbyte=32', '\t\tif false:\n\t\t\tbyte=32'),
    ('_percent', 'else if c==37 and n-i>=3:', 'else if false:'),
    ('_lower_hex', 'if c>=97 and c<=102: return as_u32(c)-87', 'let _=0'),
    ('_lossy', '\t\t\ti+=w-16', '\t\t\ti+=1'),
    ('_fragment', 'let head=url.take(plan_paging_find(s: url, c: 35))', 'let head=url'),
    ('_value', 'let key=field.take(plan_paging_find(s: field, c: 61))', 'let key=field'),
    ('_paged_digest', 'if digest!=PLAN_SERVED_PAGED_DIGEST: return', 'if false: return'),
    ('_paging_trailing', 'if left!=0: return plan_collection_format(plan_error(tag: PLAN_TRAILING_BYTES, x: as_u64(left), y: 0))\n\tif rest', 'if rest'),
    ('_paged_trailing', 'if rest!=0: return plan_collection_format(plan_error(tag: PLAN_TRAILING_BYTES, x: as_u64(rest), y: 0))\n\tserved=second', 'served=second'),
    ('_paged_validate', 'var refused=plan_paging_validate(p: paging, text: source,', 'var refused=plan_collection_status(name: plan_collection_empty_text(), reason: 0)\n\tlet _=plan_paging_validate(p: paging, text: source,'),
    ('_with_paging', 'if plan_account_digest_is(source:, digest: PLAN_SERVED_PAGED_DIGEST):', 'if false:'),
    ('_units_sites', 'if not dst.push(sites.at(start+i).argument): return false', 'let _=0'),
    # Each entry returning without K's work must fail too (R9).
    ('_skip_decode_account', '\tvar read=plan_account_keep_sealed()\n\tvar block=PlanBytes(offset: 0, len: 0)\n', '\tif true: return plan_collection_status(name: plan_collection_empty_text(), reason: 0)\n\tvar read=plan_account_keep_sealed()\n\tvar block=PlanBytes(offset: 0, len: 0)\n'),
    ('_skip_from_account', '\torigin.clear()\n\tvar candidate=opened\n', '\tif true: return plan_collection_status(name: plan_collection_empty_text(), reason: 0)\n\torigin.clear()\n\tvar candidate=opened\n'),
    ('_skip_decode_paged', '\tvar first=PlanBytes(offset: 0, len: 0)\n\tvar second=PlanBytes(offset: 0, len: 0)\n', '\tif true: return plan_collection_status(name: plan_collection_empty_text(), reason: 0)\n\tvar first=PlanBytes(offset: 0, len: 0)\n\tvar second=PlanBytes(offset: 0, len: 0)\n'),
    ('_skip_from_paged', '\tserved.clear()\n\tvar candidate=opened\n', '\tif true: return plan_collection_status(name: plan_collection_empty_text(), reason: 0)\n\tserved.clear()\n\tvar candidate=opened\n'),
    ('_skip_units', '\tif not plan_each_code(tables:, cells:, data:, edit dst:): return false\n\tif rows.start', '\tif true: return true\n\tif not plan_each_code(tables:, cells:, data:, edit dst:): return false\n\tif rows.start'),
    ('_skip_needs', '\tlet answer=opened.classification&3\n', '\tif true: return false\n\tlet answer=opened.classification&3\n'),
]


def run(*cmd, cwd=work, rung=2, negative=False, capture=False, target=None):
    label = shlex.join(list(map(str, cmd)))
    for folder, key in [(work, 'WORK'), (root, 'PLAN_SRC'), (laser, 'LASER'), (rust, 'RUST_TREE')]:
        label = label.replace(str(folder), '$'+key)
    print(label, flush=True)
    child = dict(env, CARGO_TARGET_DIR=str(target)) if target else None
    p = subprocess.run(cmd, cwd=cwd, stdout=subprocess.PIPE, stderr=subprocess.PIPE if capture else subprocess.STDOUT, text=True, env=child)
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


LINK = []
FUZZ_ITERATIONS = 1_000_000
FUZZ_SEED = 20261215


def oracle():
    """Build corpus.rs and envelope.rs against the exact_plan build the compiler links."""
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
    LINK[:] = ['--extern', 'exact_plan='+rlibs['exact_plan'], '--extern', 'contract='+rlibs['contract'],
               *['-Ldependency='+d for d in deps]]
    for name in ('corpus', 'envelope'):
        run(env['PLAN_RUSTC'], '--edition=2021', '-C', 'opt-level=2', '-C', 'panic=abort', here/(name+'.rs'),
            *LINK, '-o', name)
    run('./corpus', rust, 'corpus.bin')
    (work/'apps').mkdir()
    run('./envelope', rust, work, 'envelope.bin')
    return work/'corpus.bin', work/'envelope.bin'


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


def drive(body, name, rung, lean):
    """Build the probe from body and replay every envelope record natively."""
    (work/(name+'.lsrk')).write_text(body)
    run(laser, 'build', name+'.lsrk', '--target=native64', '--release', *(['--lean'] if lean else []),
        '--static-lib', 'lib'+name+'.a', '--emit-abi', name+'abi', rung=rung)
    env['ENVELOPE_BINDINGS'] = str(work/(name+'abi')/(name+'.rs'))
    run(env['PLAN_RUSTC'], '--edition=2021', '-O', '-Cpanic=abort', here/'drive.rs', '-L.',
        '-lstatic='+name, '-o', 'drive_'+name, rung=rung)
    if lean:
        result = json.loads(run('./drive_'+name, 'envelope.bin', rung=rung))
    else:
        # A seeded edit may also trap; that refuses it too.
        p = subprocess.run(['./drive_'+name, 'envelope.bin'], cwd=work, stdout=subprocess.PIPE,
                           stderr=subprocess.STDOUT, text=True)
        evidence['rungs'][str(rung)].append(dict(command='./drive_'+name+' envelope.bin', exit=p.returncode))
        print('./drive_'+name+' envelope.bin', flush=True)
        result = json.loads(p.stdout) if p.returncode == 0 else dict(cases=0, failed=['trap'])
    evidence['rungs'][str(rung)][-1].update(cases=result['cases'], unmatched=len(result['failed']))
    return result


def fuzz():
    """Generated inputs: edited frames, random pagings, query names and URLs, every scalar."""
    (work/'fuzz.lsrk').write_text(source((here/'envelope.lsrk').read_text()+(here/'fuzz.lsrk').read_text()))
    run(laser, 'build', 'fuzz.lsrk', '--target=native64', '--release', '--lean',
        '--static-lib', 'libfuzz.a', '--emit-abi', 'fuzzabi', rung=1)
    env['FUZZ_BINDINGS'] = str(work/'fuzzabi'/'fuzz.rs')
    run(env['PLAN_RUSTC'], '--edition=2021', '-C', 'opt-level=2', '-C', 'panic=abort', here/'fuzz.rs',
        '-L.', '-lstatic=fuzz', *LINK, '-o', 'fuzz')
    result = json.loads(run('./fuzz', 'envelope.bin', str(FUZZ_ITERATIONS), str(FUZZ_SEED)))
    print(result, flush=True)
    assert result['record_failures'] == 0 and result['query'][1] == [] and result['collision'][1] == [], result
    assert result['chars'] == [0x110000-0x800, []], result
    assert result['iterations'] == FUZZ_ITERATIONS and result['records'] >= 2*FUZZ_ITERATIONS
    assert all(result['outcomes']) and 0 < result['accepted'] < FUZZ_ITERATIONS and 0 < result['collided'] < FUZZ_ITERATIONS
    evidence['envelopes']['generated'] = result


WORK_MUTATIONS = [
    ('_work_blocks', 'frame_work[1]=frame_work[1]+%2', 'frame_work[1]=frame_work[1]+%1'),
    ('_work_payload', 'frame_work[4]=frame_work[4]+%as_u64(settings.len)+%as_u64(origin.len)', 'frame_work[4]=frame_work[4]+%as_u64(origin.len)'),
    ('_work_frame', 'frame_work[3]=plan_write_sites_visits(sites: d.sites, work:)-%inner', 'frame_work[3]=plan_write_sites_visits(sites: d.sites, work:)'),
    ('_work_bytes', 'frame_work[5]=as_u64(dst.len-mark)', 'frame_work[5]=as_u64(dst.len)+%1'),
    ('_work_encodes', 'frame_work[0]=plan_write_sites_encodes(sites:, work:)', 'frame_work[0]=1'),
]


def frame_work():
    """AccountFrameWork: K's counters against an account-work build of exact_plan."""
    run(env['PLAN_RUSTC'], '--edition=2021', '-C', 'opt-level=2', '-C', 'panic=abort', here/'workgen.rs',
        *LINK, '-o', 'workgen')
    assert run('./workgen', rust, work).strip() == '9'
    # A separate target keeps the feature out of the exact_plan other checks link.
    target = Path(env['CARGO_TARGET_DIR']).parent/'target-account-work'
    out = run('cargo', 'build', '--offline', '--locked', '--release', '-p', 'exact-plan', '--features',
              'account-work', '--message-format=json', cwd=rust, capture=True, target=target)
    rlib, = [f for line in out.splitlines() if line.startswith('{') for msg in [json.loads(line)]
             if msg.get('reason') == 'compiler-artifact' and msg['target']['name'] == 'exact_plan'
             for f in msg['filenames'] if f.endswith('.rlib')]
    deps = sorted({str(f.parent) for f in (target/'release').rglob('*.rlib')})
    body = source((here/'envelope.lsrk').read_text()+(here/'work.lsrk').read_text())

    def build(name, text, lean):
        (work/(name+'.lsrk')).write_text(text)
        run(laser, 'build', name+'.lsrk', '--target=native64', '--release', *(['--lean'] if lean else []),
            '--static-lib', 'lib'+name+'.a', '--emit-abi', name+'abi', rung=1 if lean else 2)
        env['WORK_BINDINGS'] = str(work/(name+'abi')/(name+'.rs'))
        run(env['PLAN_RUSTC'], '--edition=2021', '-C', 'opt-level=2', '-C', 'panic=abort', here/'work.rs',
            '--extern', 'exact_plan='+rlib, *['-Ldependency='+d for d in deps], '-L.', '-lstatic='+name,
            '-o', name, rung=1 if lean else 2)
        p = subprocess.run(['./'+name, 'frames.bin'], cwd=work, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
        print('./'+name+' frames.bin', flush=True)
        evidence['rungs']['1' if lean else '2'].append(dict(command='./'+name+' frames.bin', exit=p.returncode))
        return json.loads(p.stdout) if p.returncode == 0 else dict(cases=0, failed=['trap'], counts=[])

    result = build('work', body, True)
    print(result, flush=True)
    assert result['cases'] == 18 and result['failed'] == [], result
    evidence['frame_work'] = dict(cases=result['cases'], counts=result['counts'], sha256=sha(work/'frames.bin'))
    for suffix, before, after in WORK_MUTATIONS:
        assert body.count(before) == 1, before
        mutated = build('work'+suffix, body.replace(before, after), False)
        evidence['rungs']['2'][-1]['mutation'] = [before, after]
        assert mutated['failed'], suffix
    evidence['frame_work']['mutations_refused'] = len(WORK_MUTATIONS)


def replay_envelopes(path):
    data = path.read_bytes()
    counts = envelopes.stats(data)
    if ENV_EXPECTED is not None:
        assert counts == ENV_EXPECTED, counts
    evidence['envelopes'] = dict(counts=counts, sha256=sha(path))
    helpers = (here/'envelope.lsrk').read_text()
    probe = source(helpers+(here/'envelope_probe.lsrk').read_text())
    subset, n = envelopes.build(data)
    result = drive(probe, 'envprobe', 1, True)
    assert result['failed'] == [] and result['cases'] == counts['cases'], result
    fuzz()
    (work/'envelope.lsrk').write_text(subset)
    run(laser, 'test', 'envelope.lsrk', '--target=native64', '--pilot-fuel', '200000000', '--json')
    assert evidence['rungs']['2'][-1]['passed'] == n
    evidence['envelopes']['three_arm'] = n
    refused = []
    for suffix, before, after in ENV_MUTATIONS:
        assert probe.count(before) == 1 and subset.count(before) == 1, before
        mutated = drive(probe.replace(before, after), 'envprobe'+suffix, 2, False)
        row = evidence['rungs']['2'][-1]
        row['mutation'] = [before, after]
        if mutated['failed']:
            refused.append(suffix)
            continue
        (work/('envelope'+suffix+'.lsrk')).write_text(subset.replace(before, after))
        run(laser, 'test', 'envelope'+suffix+'.lsrk', '--target=native64', '--pilot-fuel', '200000000',
            '--json', negative=True)
        evidence['rungs']['2'][-1]['mutation'] = [before, after]
        refused.append(suffix)
    assert len(refused) == len(ENV_MUTATIONS)
    evidence['envelopes']['mutations_refused'] = len(refused)


lean()
corpus, envelope = oracle()
replay(corpus)
replay_envelopes(envelope)
frame_work()
evidence['files']['plan/src/collection/account.rs'] = 2
evidence['files']['plan/src/collection/paging.rs'] = 2
evidence['files']['plan/src/units.rs'] = 2
assert evidence['compiler_sha256'] == sha(binary)
assert evidence['compiler_pin'] == (Path(env['KPORT'])/'compiler-pin').read_text().strip()
evidence['ok'] = True
(src/'evidence.json').write_text(json.dumps(evidence, indent=2)+'\n')
print('account check passed', flush=True)
