"""Write the shared K modules from the sources the joined build uses.

records.lsrk declares the published records once, as `pub record`, with
the names and field layouts of types.lsrk. rows.lsrk holds the table-row
functions of schema/wire.lsrk and schema/rows.lsrk, made public and
importing those records. tables.lsrk holds generated/typed.lsrk's typed
accessors for every table, and tables_test.lsrk a round trip of each. Neither file is edited by hand: run this script
after a change to its sources, and `publish.py --check` fails when a
committed file differs from what the sources give.
"""
from pathlib import Path
import re
import sys

here = Path(__file__).resolve().parent
plan = here.parent

# The thin slice: a table's descriptor, its byte spans and its cursor.
RECORDS = ['PlanBytes', 'PlanTable', 'PlanRowsIter']
# Create, lend, find, iterate, copy and edit rows held in a K arena.
PUBLIC = ['plan_rows_new', 'plan_rows_lent', 'plan_rows_iter', 'plan_rows_next', 'plan_rows_next_back',
          'plan_schema_wire_row', 'plan_rows_fits', 'plan_rows_get', 'plan_rows_copy',
          'plan_rows_materialize', 'plan_rows_replace', 'plan_rows_append', 'plan_rows_equal']
# Helpers the public functions call; they stay private to rows.lsrk.
PRIVATE = ['plan_schema_wire_size', 'plan_schema_little', 'plan_schema_cell', 'plan_schema_rollback']
# Constants are not importable (BLOCKERS.md, Friction), so rows.lsrk
# repeats the ones it uses from types.lsrk.
CONSTANTS = ['PLAN_NONE']


def blocks(text):
    """Top-level declarations with the comments and annotation above them."""
    out, head, body = {}, [], []
    def close():
        if body:
            m = re.match(r'(?:pub )?fn (\w+)\(', body[0])
            if m:
                out[m[1]] = (head, body)
    lines = text.split('\n')
    for line in lines:
        if line.startswith('\t') or line == '':
            if body:
                body.append(line)
            continue
        if line.startswith('//') or line.startswith('@'):
            if body:
                close()
                head, body = [], []
            head.append(line)
            continue
        if body:
            # A declaration straight after the previous body has no comment.
            close()
            head = []
        if not line.startswith(('fn ', 'pub fn ')):
            head, body = [], []
            continue
        body = [line]
    close()
    return out


def fields(types, name):
    m = re.search(r'(?m)^record ' + name + r':\n((?:\t.*\n)+)', types)
    assert m, name
    return [tuple(x.strip() for x in line.split(':', 1)) for line in m[1].strip('\n').split('\n')]


def published(types):
    """RECORDS, then each record typed.lsrk names, nested ones first."""
    names = set(re.findall(r'(?m)^record (\w+):', types))
    typed = (plan/'generated/typed.lsrk').read_text()
    order = list(RECORDS)
    def add(name):
        for _, ty in fields(types, name):
            if ty in names and ty not in order:
                add(ty)
        if name not in order:
            order.append(name)
    for name in sorted(set(re.findall(r'\b(Plan\w+)\b', typed)) & names):
        add(name)
    for module in APIS:
        for name in sorted(api_closure(module)[1] & names):
            add(name)
    # Then every other shared record, in types.lsrk's order: all 131
    # import (PLAN.md, "Record imports at 3214567e"), so a group imports
    # any of them here in place of joining types.lsrk.
    for name in re.findall(r'(?m)^record (\w+):', types):
        add(name)
    return order


def closure_of(types, named):
    """named and every record they nest."""
    names = set(re.findall(r'(?m)^record (\w+):', types))
    found = set()
    def add(name):
        if name in found:
            return
        found.add(name)
        for _, ty in fields(types, name):
            if ty in names:
                add(ty)
    for name in named:
        add(name)
    return found


# The builder's public surface: each PlanBuilder method m is
# plan_builder_m and each Asm method m is plan_asm_m (builder/README.md),
# plus what a caller needs to start one and to build values.
BUILDER_METHODS = """new from_plan str code data no_data primitive string_enum option list
list_with_maximum record theme_entry theme_token keyframes sound color_profile font_family
font_stack axis icon set_router set_locale set_format locale slot set_slot_init set_slot_owner
set_slot_late set_slot_persist derive set_derive_body set_derive_unsettled mutation set_mutation_mode
set_mutation_then mutation_refreshes resource args set_resource_args set_resource_context
set_resource_placeholder set_resource_placeholder_value set_resource_initial
set_resource_initial_args set_resource_reader set_resource_transient set_resource_keep
set_resource_gate set_resource_mount set_resource_each resource_pages source module module_event
tool fetch timer frame_timer change_task set_timer_wait set_timer_tolerance set_timer_name
set_timer_gate sequence action set_action_body region node set_looks route set_route_presentation route_param
redirect route_guard route_guard_full route_split route_split_bounds route_inspector route_window
set_route_pages set_route_policy surface component_def component_use component_def_frame
component_use_frame component_slot query_param constant plan finish""".split()
ASM_METHODS = """new position op number bool str load_slot load_derive load_resource load_param
load_item load_index load_bound field record list native_props call store_slot command send
refresh pending_resource pending_mutation failed_mutation failure_mutation failed_resource
failure_resource current_resource bind_local load_local drop_local label place jump
jump_if_false jump_if_none each_item simple finish is_placed""".split()
BUILDER_SUPPORT = ['plan_builder_empty', 'plan_builder_pair', 'plan_builder_bindings', 'plan_strings_new', 'plan_codec_empty_header', 'plan_encode',
                   'plan_value_unit', 'plan_value_bool', 'plan_value_number', 'plan_value_str',
                   'plan_value_some', 'plan_value_list', 'plan_value_record']


def builder_public():
    return ([f'plan_builder_{m}' for m in BUILDER_METHODS] + [f'plan_asm_{m}' for m in ASM_METHODS]
            + BUILDER_SUPPORT)


VALUE_PUBLIC = """plan_value_unit plan_value_none plan_value_number plan_value_bool plan_value_str
plan_value_str_shared_for_tests plan_value_some plan_value_list plan_value_record plan_items_from
plan_str_new plan_value_from_shared plan_value_to_shared_str plan_value_tag plan_value_text
plan_value_text_len plan_value_is_str plan_value_as_number plan_value_as_bool plan_value_as_str
plan_value_retain plan_value_release plan_value_str_strong_count plan_value_same_str
plan_value_str_identity plan_str_strong_count plan_str_ptr_eq plan_str_addr plan_items_strong_count
plan_items_ptr_eq plan_items_addr plan_items_as_slice plan_items_iter plan_value_eq plan_items_eq
plan_str_eq plan_str_cmp plan_str_hash plan_value_debug plan_items_debug plan_str_debug plan_str_as_str
plan_str_push_to plan_untyped_json plan_quote_json plan_push_json_number plan_value_encode
plan_value_to_bytes plan_value_decode plan_value_from_bytes plan_value_from_bytes_bounded
plan_reader_new plan_values_budget""".split()

# (API file, production functions made public), one per generated module.
APIS = {'plan.lsrk': ('plan_api.lsrk.in', ()), 'builder.lsrk': ('builder_api.lsrk.in', 'builder'),
        'values.lsrk': ('values_api.lsrk.in', 'values'), 'stdlib.lsrk': ('stdlib_api.lsrk.in', ())}


def k_bytes(data):
    """A K byte literal: printable ASCII as is, other bytes escaped."""
    return 'b"' + ''.join(chr(b) if 32 <= b < 127 and b not in (34, 92) else f'\\x{b:02x}' for b in data) + '"'


def stdlib_tables():
    """stdlib.lsrk's tables from format.json's stdlib list, the list
    Rust's build.rs generates Stdlib from (stdlib_api.lsrk.in)."""
    import gzip, json, struct
    schema = json.loads(gzip.decompress((plan/'schema/inputs/format.json.gz').read_bytes()))
    text, at = bytearray(), {}
    def span(s):
        b = s.encode()
        if b not in at:
            at[b] = len(text)
            text.extend(b)
        return at[b], len(b)
    rows, params, defaults = [], [], []
    for f in schema['stdlib']:
        name = span(f['name'])
        first, first_default = len(params) // 2, len(defaults) // 2
        for ty in f['params']:
            params.extend(span(ty))
        for d in f.get('optional', []):
            defaults.extend(span(d))
        rows.extend([*name, first, len(f['params']), first_default, len(f.get('optional', [])),
                     *span(f['returns']), int(bool(f.get('locale', False)))])
    words = lambda w: k_bytes(struct.pack('<%dI' % len(w), *w))
    return ('\n// Generated by shared/publish.py from schema/inputs/format.json.gz.\n'
            'const PLAN_STDLIB_COUNT: u32=' + str(len(schema['stdlib'])) + '\n'
            'const PLAN_STDLIB_TEXT: Slice[u8]=' + k_bytes(bytes(text)) + '\n'
            'const PLAN_STDLIB_ROWS: Slice[u8]=' + words(rows) + '\n'
            'const PLAN_STDLIB_PARAMS: Slice[u8]=' + words(params) + '\n'
            'const PLAN_STDLIB_DEFAULTS: Slice[u8]=' + words(defaults) + '\n')

_RAW = {}


def api_public(module):
    kind = APIS[module][1]
    return builder_public() if kind == 'builder' else VALUE_PUBLIC if kind == 'values' else []


def api_raw(module):
    """(declaration blocks, public names, public signature lines) of module."""
    if module not in _RAW:
        sys.path.insert(0, str(plan/'codec/oracle'))
        from source import source
        sys.path.pop(0)
        api = (here/APIS[module][0]).read_text()
        if module == 'stdlib.lsrk':
            api += stdlib_tables()
        public = api_public(module)
        names = set(re.findall(r'(?m)^pub fn (\w+)\(', api)) | set(public)
        text = source(api, exports=sorted(public)).replace('@export_abi\n', '')
        blocks = re.split(r'(?m)(?=^(?:pub )?(?:fn|owner|const|record|sum) \w+)', text)
        found = {re.match(r'(?:pub )?fn (\w+)', b)[1] for b in blocks if re.match(r'(?:pub )?fn \w+', b)}
        assert names <= found, sorted(names - found)
        signatures = ' '.join(b.split('\n', 1)[0] for b in blocks
                              if (m := re.match(r'(?:pub )?fn (\w+)', b)) and m[1] in names)
        _RAW[module] = (blocks, names, signatures)
    return _RAW[module]


def group_records():
    """Group records (not in types.lsrk) that a public signature names,
    with the records they nest: published once in records.lsrk."""
    types = (plan/'types.lsrk').read_text()
    shared_types = set(re.findall(r'(?m)^record (\w+):', types))
    found = {}
    for module in APIS:
        blocks, _, signatures = api_raw(module)
        local = {m[1]: re.sub(r'^pub ', '', b).split('\n\n')[0].rstrip('\n') + '\n'
                 for b in blocks if (m := re.match(r'(?:pub )?record (\w+)', b)) and m[1] not in shared_types}
        queue = [n for n in local if re.search(r'\b' + n + r'\b', signatures)]
        while queue:
            name = queue.pop()
            if name in found:
                continue
            found[name] = local[name]
            queue += [t for t in re.findall(r'\b(Plan\w+)\b', local[name].split('\n', 1)[1]) if t in local]
    return dict(sorted(found.items()))


def api_closure(module):
    """(module text without its import line, records.lsrk records it names)."""
    blocks, names, _ = api_raw(module)
    types = (plan/'types.lsrk').read_text()
    shared_types = set(re.findall(r'(?m)^record (\w+):', types))
    shared = shared_types | set(group_records())
    out = []
    for block in blocks:
        m = re.match(r'(?:pub )?(fn|owner|const|record|sum) (\w+)', block)
        if not m:
            out.append(block)
            continue
        kind, name = m[1], m[2]
        assert kind in ('fn', 'const', 'record'), (kind, name)
        if kind == 'record' and name in shared:
            continue
        body = re.sub(r'^pub ', '', block)
        if kind == 'fn' and name in names:
            body = 'pub ' + body
        out.append(body)
    module_text = ''.join(out)
    used = set(re.findall(r'\b(Plan\w+)\b', module_text))
    named = closure_of(types, used & shared_types)
    for name, text in group_records().items():
        if name in used:
            named |= {name} | closure_of(types, set(re.findall(r'\b(Plan\w+)\b', text)) & shared_types)
    return module_text, named


def plan_closure():
    return api_closure('plan.lsrk')


def builder_closure():
    return api_closure('builder.lsrk')


def api_module(module):
    text, named = api_closure(module)
    api_file = APIS[module][0]
    return ('// Generated by shared/publish.py from ' + api_file + ' and the production\n'
            '// functions it reaches. Do not edit. Public: see ' + api_file + '.\n'
            'from "records.lsrk" import ' + ', '.join(sorted(named)) + '\n' + text)


def importing(text, modules):
    """Import lines for a test module: each public name of modules (file
    name to text) that text uses, plus the constants it uses, copied."""
    lines, used = [], set(re.findall(r'\b\w+\b', text))
    # A record an imported function names must be imported too (LSR0203),
    # with the records it nests.
    signatures = {m[1]: m[0] for module in modules.values()
                  for m in re.finditer(r'(?m)^pub fn (\w+)\(.*$', module)}
    records = {m[1]: m[2] for module in modules.values()
               for m in re.finditer(r'(?m)^pub record (\w+):\n((?:\t.*\n)+)', module)}
    # Records the text names nest records too.
    queue = [w for n in used & set(signatures) for w in re.findall(r'\b(Plan\w+)\b', signatures[n])]
    queue += sorted(used & set(records))
    seen = set()
    while queue:
        name = queue.pop()
        if name in records and name not in seen:
            seen.add(name)
            used.add(name)
            queue += re.findall(r'\b(Plan\w+)\b', records[name])
    for name, module in modules.items():
        public = re.findall(r'(?m)^pub (?:fn|record) (\w+)', module)
        mine = [n for n in public if n in used]
        if mine:
            lines.append(f'from "{name}" import ' + ', '.join(mine))
    defined = set(re.findall(r'(?m)^const (\w+)', text))
    consts = {}
    for source_text in [(plan/'types.lsrk').read_text()] + list(modules.values()):
        for m in re.finditer(r'(?m)^const (\w+)(:.*)$', source_text):
            consts.setdefault(m[1], 'const ' + m[1] + m[2])
    lines += [''] + [consts[n] for n in sorted(used & set(consts) - defined)]
    return '\n'.join(lines) + '\n\n'


def records():
    types = (plan/'types.lsrk').read_text()
    parts = ['// Generated by shared/publish.py from types.lsrk. Do not edit.\n'
             '// Published records keep their names and layouts; a change is a new record.\n']
    for name in published(types):
        m = re.search(r'(?m)^record ' + name + r':\n((?:\t.*\n)+)', types)
        assert m, name
        parts.append('pub record ' + name + ':\n' + m[1])
    parts.append('// Group records named by the public functions of plan.lsrk, builder.lsrk\n'
                 '// and values.lsrk, from their groups\' sources.')
    for text in group_records().values():
        parts.append('pub ' + text)
    return '\n'.join(parts)


def rows():
    types = (plan/'types.lsrk').read_text()
    found = {}
    for path in ('schema/wire.lsrk', 'schema/rows.lsrk'):
        for name, block in blocks((plan/path).read_text()).items():
            assert name not in found, name
            found[name] = block
    parts = ['// Generated by shared/publish.py from schema/wire.lsrk and schema/rows.lsrk.\n'
             '// Do not edit. Rows of one table are a PlanTable descriptor over u64 cells\n'
             '// in the caller\'s arena, or over lent wire bytes. Each public function\n'
             '// checks its inputs and returns false or PLAN_NONE; none assumes a\n'
             '// precondition, so none carries a requires.\n'
             'from "records.lsrk" import ' + ', '.join(RECORDS) + '\n']
    for name in CONSTANTS:
        m = re.search(r'(?m)^const ' + name + r':.*$', types)
        assert m, name
        parts.append(m[0])
    parts.append('')
    for name in PRIVATE + PUBLIC:
        head, body = found[name]
        head = [line for line in head if not line.startswith('@')]
        signature = re.sub(r'^(?:pub )?fn ', 'pub fn ' if name in PUBLIC else 'fn ', body[0])
        text = '\n'.join(head + [signature] + body[1:]).rstrip('\n')
        parts.append(text + '\n')
    return '\n'.join(parts)


def tables():
    """The typed accessors of generated/typed.lsrk, public, with new and lent."""
    types = (plan/'types.lsrk').read_text()
    typed = (plan/'generated/typed.lsrk').read_text()
    used = sorted(set(re.findall(r'\b(Plan\w+)\b', typed)) & set(published(types)))
    parts = ['// Generated by shared/publish.py from generated/typed.lsrk. Do not edit.\n'
             '// One typed row per call over a PlanTable (shared/rows.lsrk). For each\n'
             '// table: plan_<t>_new, plan_<t>_lent and plan_<t>_of (the table among an\n'
             '// opened plan\'s) carry its layout or ID, which cannot be imported, and\n'
             '// plan_<t>_read, _append and _replace convert one row.\n'
             '// A read of an absent id returns a zeroed row, as the joined build does.\n'
             'from "records.lsrk" import ' + ', '.join(used) + '\n'
             'from "rows.lsrk" import plan_rows_new, plan_rows_lent, plan_rows_get, plan_rows_append, plan_rows_replace\n']
    parts.append('\n'.join(re.findall(r'(?m)^const PLAN_(?:TABLE|LAYOUT)_\w+:.*$', typed)) + '\n')
    for name, (head, body) in blocks(typed).items():
        public = not re.match(r'plan_schema_\w+_pack$', name)
        signature = re.sub(r'^(?:pub )?fn ', 'pub fn ' if public else 'fn ', body[0])
        parts.append('\n'.join(head + [signature] + body[1:]).rstrip('\n') + '\n')
    for table in TABLES(typed):
        key = table.upper()
        parts.append(f'pub fn plan_{table}_new() -> PlanTable:\n\tfacets no_gc\n\treturn plan_rows_new(PLAN_LAYOUT_{key})\n')
        parts.append(f'pub fn plan_{table}_lent(edit t: PlanTable, data: Slice[u8], span: PlanBytes) -> bool:\n'
                     f'\tfacets no_gc\n\treturn plan_rows_lent(edit t:, data:, span:, layout: PLAN_LAYOUT_{key})\n')
        parts.append(f'pub fn plan_{table}_of(tables: Arena[PlanTable]) -> PlanTable:\n'
                     f'\tfacets no_gc\n\tif PLAN_TABLE_{key}>=tables.len: return plan_rows_new(PLAN_LAYOUT_{key})\n'
                     f'\treturn tables.at(PLAN_TABLE_{key})\n')
    return '\n'.join(parts)


def TABLES(typed):
    return re.findall(r'(?m)^const PLAN_TABLE_(\w+):', typed) and \
        [m.lower() for m in re.findall(r'(?m)^const PLAN_TABLE_(\w+):', typed)]


def table_tests():
    """Per table: (name, records named, functions called, test text).

    Two rows are appended to an owned table and read back, one replaced,
    and both read from wire bytes built from the layout.
    """
    types = (plan/'types.lsrk').read_text()
    typed = (plan/'generated/typed.lsrk').read_text()
    names = set(re.findall(r'(?m)^record (\w+):', types))
    def leaves(name, prefix):
        for key, ty in fields(types, name):
            if ty in names:
                yield from leaves(ty, prefix + key + '.')
            else:
                yield prefix + key, ty
    def nested(name):
        found = {name}
        for _, ty in fields(types, name):
            if ty in names:
                found |= nested(ty)
        return found
    def literal(name, value, prefix=''):
        parts = []
        for key, ty in fields(types, name):
            if ty in names:
                parts.append(f'{key}: {literal(ty, value, prefix + key + ".")}')
            else:
                parts.append(f'{key}: {value(prefix + key)}')
        return f'{name}(' + ', '.join(parts) + ')'
    out = []
    for table in TABLES(typed):
        row = re.search(r'fn plan_' + table + r'_read\(.*\) -> (\w+):', typed)[1]
        layout = re.search(r'(?m)^const PLAN_LAYOUT_' + table.upper() + r': Slice\[u8\]=b"(\d*)"', typed)[1]
        table_id = int(re.search(r'(?m)^const PLAN_TABLE_' + table.upper() + r': u32=(\d+)', typed)[1])
        pack = typed[typed.index('fn plan_schema_' + table + '_pack('):]
        pack = pack[:pack.index('\n\treturn r\n')]
        paths = list(leaves(row, ''))
        def values(seed):
            v = {}
            for j, (path, ty) in enumerate(paths):
                v[path] = ('true' if (seed + j) % 2 else 'false') if ty == 'bool' else str((seed * 37 + j * 11) % 200 + 1)
            return v
        def wire(v):
            cells = [0] * len(layout)
            for line in pack.split('\n'):
                line = line.strip()
                m = re.match(r'if value\.([\w.]+): r\[(\d+)\]=1$', line)
                if m:
                    cells[int(m[2])] = 1 if v[m[1]] == 'true' else 0
                    continue
                m = re.match(r'r\[(\d+)\]=as_u64\(value\.([\w.]+)\)(?:\|\(as_u64\(value\.([\w.]+)\)<<32\))?$', line)
                if m:
                    cells[int(m[1])] = int(v[m[2]]) | (int(v[m[3]]) << 32 if m[3] else 0)
                else:
                    assert line.startswith(('var r', 'facets', 'fn plan_schema_')) or line == '', line
            return b''.join(cell.to_bytes(int(width), 'little') for cell, width in zip(cells, layout))
        a, b = values(1), values(2)
        data = wire(a) + wire(b)
        def same(x, v):
            return ' and '.join(f'{x}.{path}=={v[path]}' if ty != 'bool' else (f'{x}.{path}' if v[path] == 'true' else f'not {x}.{path}')
                                for path, ty in paths)
        escaped = ''.join(f'\\x{byte:02x}' for byte in data)
        text = (
            f'pub fn test_plan_shared_table_{table}() -> bool:\n\tfacets no_gc, fuel\n'
            f'\tvar cells: Arena[u64]=arena_new(0)\n\tvar t=plan_{table}_new()\n'
            f'\tlet a={literal(row, lambda path: a[path])}\n\tlet b={literal(row, lambda path: b[path])}\n'
            f'\tif not plan_{table}_append(edit t:, edit cells:, data: b"", value: a, limit: PLAN_NONE): return false\n'
            f'\tif not plan_{table}_append(edit t:, edit cells:, data: b"", value: b, limit: PLAN_NONE): return false\n'
            f'\tif t.rows!=2 or cells.len!={2*len(layout)}: return false\n'
            f'\tlet x=plan_{table}_read(t:, cells:, data: b"", id: 0)\n\tif not ({same("x", a)}): return false\n'
            f'\tlet y=plan_{table}_read(t:, cells:, data: b"", id: 1)\n\tif not ({same("y", b)}): return false\n'
            f'\tif not plan_{table}_replace(edit t:, edit cells:, data: b"", id: 0, value: b, limit: PLAN_NONE): return false\n'
            f'\tlet z=plan_{table}_read(t:, cells:, data: b"", id: 0)\n\tif not ({same("z", b)}): return false\n'
            f'\tlet wire=b"{escaped}"\n\tvar lent=plan_{table}_new()\n'
            f'\tif not plan_{table}_lent(edit t: lent, data: wire, span: PlanBytes(offset: 0, len: {len(data)})): return false\n'
            f'\tif lent.rows!=2 or not lent.lent: return false\n'
            f'\tlet u=plan_{table}_read(t: lent, cells:, data: wire, id: 0)\n\tif not ({same("u", a)}): return false\n'
            f'\tlet w=plan_{table}_read(t: lent, cells:, data: wire, id: 1)\n\tif not ({same("w", b)}): return false\n'
            f'\tvar all: Arena[PlanTable]=arena_new(0)\n'
            f'\tif plan_{table}_of(all).rows!=0 or plan_{table}_of(all).width!={len(layout)}: return false\n'
            f'\tif not plan_shared_test_pad(edit all:, n: {table_id}) or not all.push(lent): return false\n'
            f'\tlet o=plan_{table}_of(all)\n'
            f'\treturn o.rows==2 and o.lent and o.source.len=={len(data)}\n')
        functions = [f'plan_{table}_{k}' for k in ('read', 'append', 'replace', 'new', 'lent', 'of')]
        out.append((table, sorted(nested(row) | {'PlanBytes', 'PlanTable'}), functions, text))
    return out


def test_module(parts):
    """An importing test module for the given table tests."""
    records = sorted({r for _, rs, _, _ in parts for r in rs})
    functions = [f for _, _, fs, _ in parts for f in fs]
    return ('// Generated by shared/publish.py: typed round trips through a separate\n'
            '// importing module (see table_tests).\n'
            'from "records.lsrk" import ' + ', '.join(records) + '\n'
            'from "tables.lsrk" import ' + ', '.join(functions) + '\n\n'
            'const PLAN_NONE: u32=4294967295\n\n'
            '// n empty tables, so the next pushed table has ID n.\n'
            'fn plan_shared_test_pad(edit all: Arena[PlanTable], n: u32) -> bool:\n'
            '\tfacets no_gc, fuel\n'
            '\tfor i in 0..<n:\n'
            '\t\tif not all.push(PlanTable(first: 0, rows: 0, width: 0, lent: false, source: PlanBytes(offset: 0, len: 0), wire_size: 0)): return false\n'
            '\treturn true\n\n' + '\n'.join(text for _, _, _, text in parts))


def record_table(text, prefix):
    """A markdown table of the records text declares with the given prefix."""
    lines = ['| Record | Fields |', '|---|---|']
    for m in re.finditer(r'(?m)^' + prefix + r'record (\w+):\n((?:\t.*\n)+)', text):
        lines.append(f'| {m[1]} | ' + ', '.join(x.strip() for x in m[2].strip('\n').split('\n')) + ' |')
    return '\n'.join(lines) + '\n'


def exports(records_text):
    """EXPORTS.md with its generated record table replaced."""
    text = (plan/'EXPORTS.md').read_text()
    start, end = '<!-- records: generated by shared/publish.py -->\n', '<!-- end records -->'
    a = text.index(start) + len(start)
    return text[:a] + record_table(records_text, 'pub ') + text[text.index(end, a):]


def main():
    outputs = {'records.lsrk': records(), 'rows.lsrk': rows(), 'tables.lsrk': tables(),
               'tables_test.lsrk': test_module(table_tests())}
    for module in APIS:
        outputs[module] = api_module(module)
    outputs['../EXPORTS.md'] = exports(outputs['records.lsrk'])
    stale = [name for name, text in outputs.items()
             if not (here/name).exists() or (here/name).read_text() != text]
    if '--check' in sys.argv:
        assert not stale, 'stale shared modules: ' + ', '.join(stale) + ' (run shared/publish.py)'
        return
    for name, text in outputs.items():
        (here/name).write_text(text)
    print('wrote', ', '.join(outputs))


if __name__ == '__main__':
    main()
