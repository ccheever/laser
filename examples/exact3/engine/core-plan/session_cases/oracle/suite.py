"""Replay a dictionary of distinct calls in each original case's order."""
from pathlib import Path
import re
import struct

from session.oracle.source import implementation

HERE = Path(__file__).resolve().parent
SESSION = HERE.parents[1] / 'session'
# B marks a bool input. Leave counters and raw floating-point bits wide.
CALLS = {
    'mount': ('mount', 'selection Bneeds'),
    'action': ('preflight', 'action total expected actual'),
    'region': ('region', 'selection Bdata Bhit Blocal Bwindows Bpages Bquestions'),
    'render': ('render', 'Bhit Bouter Brows Bprogram'),
    'prepare': ('prepare', 'selection Bdata timers questions Bmutations'),
    'effects': ('effects', 'commands updates Blive'),
    'spend': ('spend', 'Bfailed Blanded verdict'),
    'sample': ('cases_sample', 'before present now tentative accepted after'),
}


def subset(names):
    """Take complete declarations, in published order, from the joined provider."""
    graph = implementation()
    decl = re.compile(r'^(?:pub )?(?:fn|record|sum|const) (\w+)\b[^\n]*(?:\n[ \t]+[^\n]*)*', re.M)
    blocks = {m[1]: m[0] for m in decl.finditer(graph)}
    selected = set()
    pending = set(names)
    while pending:
        key = pending.pop()
        selected.add(key)
        body = re.sub(r'//[^\n]*', '', blocks[key])
        for word in re.findall(r'\b\w+\b', body):
            if word in blocks and word not in selected:
                pending.add(word)
    return '\n\n'.join(blocks[k] for k in blocks if k in selected) + '\n'


def provider():
    names = ['cp_session_' + name for name, _ in CALLS.values() if name != 'cases_sample']
    names.extend(['cp_session_candidate', 'cp_session_parent', 'cp_session_empty'])
    # Keep both owner arms verbatim, without unrelated dispatch dependencies.
    text = (SESSION / 'dispatch.lsrk').read_text()
    start = text.index('\tif op==16:')
    assert text.count('if op==16:') == text.count('if op==17:') == 1
    guards = [line for line in text[:start].splitlines()
              if line in ('\tif msg.len!=10: return 8', '\tif not s.ready: return 8')]
    assert len(guards) == 2
    arms = '\n'.join(guards) + '\n' + text[start:]
    assert arms.rstrip().endswith('return 8')
    return subset(names) + '''
fn cp_session_cases_call(edit s: CpSessionMeta, op: u32, edit msg: Slice[u64]) -> u32:
\tfacets no_gc
''' + arms + '\n' + (HERE / 'turns.lsrk').read_text()


def literal(raw):
    return 'b"' + ''.join(f'\\x{x:02x}' for x in raw) + '"'


def row_source(op, values):
    if op == 'write':
        tag, status, *data = values
        assert 0 < len(data) <= 0xffffffff
        lines = [f'var value: FixedArray[u8,{len(data)}]=fixed_new()']
        lines.extend(f'value[{j}]={v}' for j, v in enumerate(data))
        lines.append(f'return cp_session_cases_write(tag: {tag}, edit value: value.as_mut_slice())=={status}')
        return '\n\t\t'.join(lines)
    if op == 'parent':
        selection, parent, status, *facts = values
        if not selection:
            assert parent == 0xffffffff and not facts
            facts = [parent, 0]
        node, count, *payload = facts
        n = 2 * count
        lines = [f'var words: FixedArray[u64,{max(1,n)}]=fixed_new()']
        lines.extend(f'words[{i}]={payload[i]}' for i in range(n))
        lines.append(f'return cp_session_parent(selection: {selection}, node: {node}, pool: {literal(payload[n:])}, bindings: words.as_slice().take({n}))=={status}')
        return '\n\t\t'.join(lines)
    fn, labels = CALLS[op]
    args = list(values)
    expected = 1 if op == 'sample' else args.pop()
    fields = []
    assert len(args) == len(labels.split())
    for label, value in zip(labels.split(), args):
        if label.startswith('B'):
            assert value in (0, 1)
            label = label[1:]
            value = ('false','true')[value]
        fields.append(f'{label}: {value}')
    if op == 'sample':
        fields.extend(['mounted: true', 'finish: 17'])
    call = f'cp_session_{fn}(' + ', '.join(fields) + ')'
    if op in ('sample','effects','mount'):
        expected = ('false','true')[expected]
    return f'return {call}=={expected}'


def tests(data):
    unique = {}
    paths = {}
    for name, rows in data.items():
        seq = bytearray()
        for op, args in rows:
            key = (op, tuple(args))
            seq.extend(struct.pack('<I', unique.setdefault(key, len(unique))))
        assert seq
        paths[name] = seq
    lines = ['fn cp_session_cases_row(i: u32) -> bool:', '\tfacets no_gc, fuel']
    for (op, args), index in unique.items():
        lines.append(f'\tif i=={index}:\n\t\t' + row_source(op, args))
    lines.append('\treturn false')
    lines.extend(['pub fn test_cp_session_cases_sample_mismatches() -> bool:', '\tfacets no_gc'])
    args = next(args for op, args in unique if op == 'sample' and args[3] != args[0] and args[4])
    call = row_source('sample', args).removeprefix('return ').removesuffix('==true')
    for old, new in [('mounted: true', 'mounted: false'), ('finish: 17', 'finish: 16'),
                     (f'tentative: {args[3]}', f'tentative: {args[0]}'),
                     (f'after: {args[5]}', f'after: {args[0]}')]:
        assert call.count(old) == 1
        lines.append('\tif ' + call.replace(old, new) + ': return false')
    lines.append('\treturn true')
    for name, seq in paths.items():
        lines += [f"pub fn test_cp_session_cases_{name.split('::')[-1]}() -> bool:",
                  '\tfacets no_gc, fuel', '\tlet sequence=' + literal(seq),
                  f'\tfor j in 0..<{len(seq)//4}:',
                  '\t\tif not cp_session_cases_row(sequence.read_u32_le(4*j)): return false',
                  '\treturn true']
    return '\n'.join(lines) + '\n'


def decode(text):
    result = {}
    for line in text.splitlines():
        name, i, op, values = line.split('\t')
        seq = result.setdefault(name, [])
        assert len(seq) == int(i)
        seq.append((op, list(map(int, values.split(',')))))
    return result


def settings(run, rust, work, flags):
    from session.oracle.inputs import fixtures
    fixture = work / 'settings'
    fixture.mkdir()
    fixtures(rust, fixture)
    (fixture / 'case.rs').write_bytes((HERE / 'settings.rs').read_bytes())
    run(2, 'rustc', '--edition=2024', *flags, fixture / 'case.rs', '-o', work / 'store', cwd=rust)
    data = run(2, './store')
    original = (SESSION / 'oracle/vectors.tsv').read_text()
    expected = ''.join(line for line in original.splitlines(True)
                       if line.startswith(('settings_restore\t','settings_save\t','settings_flow\t')))
    if data != expected or not expected:
        raise ValueError('settings projection diverged')
    return data


def setting_tests(data):
    lines = ['pub fn test_cp_session_cases_settings() -> bool:', '\tfacets no_gc, fuel',
             '\tvar saved=cp_session_no_settings()', '\tvar msg: FixedArray[u64,3]=fixed_new()']
    for index, line in enumerate(data.splitlines()):
        name, op, _, payload, inputs, status, outputs = line.split('\t')
        rows, args, result = [[int(x) for x in s.split(',') if x != '-'] for s in (payload, inputs, outputs)]
        if op == '0':
            assert name == 'settings_flow' and result == [0, 1]
            lines.append(f'\tif not cp_session_mount(selection: {args[3]}, needs: true): return false')
            continue
        reg = 'rows' + str(index)
        n = len(rows)
        lines.append(f'\tvar {reg}: FixedArray[u64,{max(n,1)}]=fixed_new()')
        lines.extend(f'\t{reg}[{j}]={v}' for j, v in enumerate(rows))
        if op == '86':
            lines.append(f'\tif cp_session_settings(attached: true, size: {n}, edit slots: {reg}.as_mut_slice())!={result[0]}: return false')
            lines.extend(f'\tif {reg}[{j}]!={v}: return false' for j, v in enumerate(result[1:]))
        else:
            assert op in ['123','124','125']
            lines.extend(f'\tmsg[{j}]={v}' for j, v in enumerate(args + [0]*(3-len(args))))
            lines.append(f'\tif cp_session_setting_step(edit saved:, op: {op}, rows: {reg}.as_slice().take({n}), edit msg: msg.as_mut_slice())!={status}: return false')
            lines.extend(f'\tif msg[{j}]!={v}: return false' for j, v in enumerate(result))
    return '\n'.join(lines + ['\treturn not saved.waiting',''])


SETTINGS = ['cp_session_setting_step','cp_session_settings','cp_session_no_settings','cp_session_mount']
STORE_EDITS = [
    ('slot_limit', 'size>slots.len', 'size>=slots.len'),
    ('uncommitted', 'phase==2 and not committed', 'phase==2 and committed'),
    ('bad_type', 'present and conforms', 'present or conforms'),
    ('nonpersistent', 'return flags==1', 'return flags==0'),
]

TURN_EDITS = [
    ('mount_bit', '(selection&4)!=0', '(selection&2)!=0'),
    ('timer_bit', '(selection&CP_LINKS_TIMERS)!=0', '(selection&CP_LINKS_WINDOWS)!=0'),
    ('both_tasks', 'tasks+=2', 'tasks=2'),
    ('paginated', 'pages and (selection&CP_LINKS_PAGINATED)!=0', 'pages'),
    ('region_callbacks', 'if not data or not questions: return 1', 'if not data or not questions: return 5'),
    ('parent_width', 'if node>255 or bindings.len', 'if node>256 or bindings.len'),
    ('parent_end', 'size>pool.len-start', 'size>=pool.len-start'),
    ('sample_max', 'now<=9007199254740991.0', 'now<9007199254740991.0'),
    ('sample_tie', 'now>=f64_from_bits(s.clock)', 'now>f64_from_bits(s.clock)'),
    ('spend_boundary', 'if verdict>2: return 8', 'if verdict>=2: return 8'),
    ('render_either', 'if not hit and not outer:', 'if not hit or not outer:'),
    ('text_limit', 's.read_u32_le(1)>67108864', 's.read_u32_le(1)>=67108864'),
    ('write_kind', 'CP_SESSION_CASES_WRITE: u32=1', 'CP_SESSION_CASES_WRITE: u32=2'),
    ('mount', '(selection&4)!=0 and needs', '(selection&4)!=0 or needs'),
    ('arity', 'actual!=expected: return 11', 'actual==expected: return 11'),
    ('region', 'not windows or (selection&CP_LINKS_WINDOWS)==0', 'true or (selection&CP_LINKS_WINDOWS)==0'),
    ('render', 'if rows and program: return 1', 'if rows and program: return 2'),
    ('spend', 'if failed and not landed: return 2', 'if failed and not landed: return 1'),
    ('prepare', 'questions!=0 or mutations', 'questions!=0 and mutations'),
    ('effects', 'commands!=0 or updates!=0 or live', 'commands==0 or updates!=0 or live'),
    ('typed', 'if use_case==1 or status==CE_WORDS: return status', 'if use_case==1 or status==CE_WORDS: return 0'),
    ('sample', 'if msg[1]!=0: s.clock=s.sample', 'if msg[1]==0: s.clock=s.sample'),
    ('parent', 'if (selection&CP_LINKS_WINDOWS)==0: return 0', 'if (selection&CP_LINKS_WINDOWS)==0: return 2'),
]


def compact(data):
    # One dictionary, then an ordered list of row indices per case.
    table = {}
    cases = []
    for name, rows in data.items():
        ids = [table.setdefault((op, tuple(args)), len(table)) for op, args in rows]
        cases.append(name + '\t' + ','.join(map(str, ids)))
    rows = [op + '\t' + ','.join(map(str, args)) for op, args in table]
    return '\n'.join([*rows, '', *cases, ''])


def expand(data):
    rows, cases = data.split('\n\n')
    table = []
    for line in rows.splitlines():
        op, args = line.split('\t')
        table.append((op, list(map(int, args.split(',')))))
    decoded = {}
    for line in cases.splitlines():
        name, indices = line.split('\t')
        decoded[name] = [table[int(i)] for i in indices.split(',')]
    assert compact(decoded) == data
    return decoded
