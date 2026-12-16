"""Refresh the checked-in K schema declarations from the pinned input. Never run by a build."""
import json
import struct
import sys
from pathlib import Path

d = json.loads(Path(sys.argv[1]).read_text())
out = Path(sys.argv[2])
notice = '// Scene catalogue declarations. Refresh with oracle/shared_declarations.py.\n'
records = [notice]
names = bytearray()
fields = bytearray()
tables = bytearray()
kinds = bytearray()
roles = bytearray()
traits = bytearray()
types = ['u32', 'f32', 'u64', 'i64', 'ColourRole', 'TransitionTiming', 'GradientRamp', 'GradientStop']
widths = [1, 1, 2, 2, 1, 10, 33, 2]
flags = {None: 0, 'images': 1, 'native': 2, 'admission': 4, 'vectors': 8, 'tier2_text': 16, 'sdui': 32}


def label(s):
    at = len(names)
    names.extend(s.encode())
    return at, len(names)-at


def tiers(t):
    return [d['tiers'].index(t.get(h['name'], t.get(h.get('inherits'), 'Nothing'))) for h in d['hosts']]


def stored(t):
    for group, bit in [('fields', 0), ('typography_fields', 64), ('native_fields', 2)]:
        for n, ty, *rest in t.get(group, []):
            if ty in ('str', 'list'):
                yield n+'_offset', 'u32', bit, ty
                yield n+'_count', 'u32', bit, None
            else:
                yield n, ty, bit, next(iter(rest), None)


def safe(n):
    return n


def add_record(t):
    name = t['name']
    records.append('pub record '+name+':')
    for n, ty, bit, rule in stored(t):
        k = 'u32' if ty in ('f32', 'ColourRole') else ty
        if isinstance(rule, dict):
            for i in range(rule['repeat']):
                records.append(f'\t{n}_{i}: {k}')
        else:
            records.append(f'\t{safe(n)}: {k}')
    records.append('')


for t in d['records']+d['tables']:
    add_record(t)
(out/'scene_records.lsrk').write_text('\n'.join(records))
for i, t in enumerate(d['tables']+d['records'][:3]):
    first = len(fields)//12
    pos, align, text = 0, 1, 255
    for n, ty, bit, rule in stored(t):
        tag = types.index(ty)
        width = widths[tag]
        if width == 2:
            align = 2
            pos += pos % 2
        check, low, high = 0, 0, 0
        if rule == 'str':
            text = pos
        if isinstance(rule, list) and bit != 2:
            check = 2 if ty == 'f32' else 1
            low, high = map(int, rule)
        elif rule == 'finite_nonneg':
            check = 3
        repeat = rule['repeat'] if isinstance(rule, dict) else 1
        fields.extend(struct.pack('<H8BH', *label(n), tag, pos, width, repeat, bit, check, low, high))
        pos += width*repeat
    count = len(fields)//12-first
    feature = flags[t.get('feature')] | (128 if t.get('sparse_extension') else 0)
    tables.extend(struct.pack('<HBH9B', *label(t['name']), first, count, feature, align, text,
                              *tiers(t.get('raises', {})), pos, 0))
for r in d['roles']:
    roles.extend(struct.pack('<HBB', *label(r['name']), int(r['name_from']=='content')))
for k in d['kinds']:
    alt = next((v for v in d['vector_kinds'] if v['name']==k['name']), k)
    kinds.extend(struct.pack('<H9B', *label(k['name']), *tiers(k['tier']), *tiers(alt['tier']),
                             *[[r['name'] for r in d['roles']].index(v['role']) for v in [k, alt]]))
for key, group in d['field_traits'].items():
    for index, (spellings, platform, *extra) in enumerate(group):
        traits.extend(struct.pack('<HBHBHBB', *label(key), *label(spellings), *label(platform), index))
data = [notice]
for name in ['names','fields','tables','kinds','roles','traits']:
    value = globals()[name]
    encoded = ''.join(chr(x) if 32<=x<127 and x not in (34,92) else f'\\x{x:02x}' for x in value)
    data.append('const SCENE_'+name.upper()+': Slice[u8]=b"'+encoded+'"')
(out/'scene_data.lsrk').write_text('\n'.join(data)+'\n')
with (out/'scene_data.lsrk').open('a') as f:
    f.write('\npub fn scene_byte(group, i: u32) -> u32:\n')
    for i, name in enumerate(['names','fields','tables','kinds','roles','traits']):
        const = 'SCENE_'+name.upper()
        f.write(f'\tif group=={i} and i<{const}.len: return as_u32({const}[i])\n')
    f.write('\treturn 0\n')

# These are K field projections. The selected width, range checks, ownership and
# arena addresses remain dynamic in K. The prefix of every record is invariant.
import re
def snake(name):
    return re.sub('([a-z])([A-Z])', r'\1_\2', name).lower()


def project(name, start, path):
    args = []
    pos = start
    for n, ty, bit, rule in stored(next(t for t in d['tables']+d['records'] if t['name']==name)):
        if ty in ('str','list'):
            raise ValueError(n)
        if ty in ('u64','i64'):
            pos += pos%2
        rep = rule['repeat'] if isinstance(rule, dict) else 1
        for j in range(rep):
            field = safe(n) + (f'_{j}' if rep>1 else '')
            dest = path+'.'+field
            if ty in types[5:]:
                val = project(ty, pos, dest)
            elif ty in ('u64','i64'):
                val = f'scene_wide(words:, row:, i: {pos})'
                if ty=='i64':
                    val='as_i64('+val+')'
                writes.append(f'\tdst[{pos}]=as_u32({dest})')
                writes.append(f'\tdst[{pos+1}]=as_u32(as_u64({dest})>>32)')
            else:
                val = f'scene_word(words:, row:, i: {pos})'
                writes.append(f'\tif dst.len>{pos}: dst[{pos}]={dest}')
            args.append(f'{field}: {val}')
            pos+=widths[types.index(ty)]
    return name+'('+', '.join(args)+')'


for number, (a,b) in enumerate([(0,23),(23,44),(44,66)]):
    names = [x['name'] for x in d['tables'][a:b]]+([[],['TransitionTiming'],['GradientRamp','GradientStop']][number])
    code = [notice, 'from "scene_records.lsrk" import '+', '.join(names),
            'from "scene_store.lsrk" import SceneRow, scene_word'+(', scene_wide' if number!=1 else ''),
            'from "scene_catalogue.lsrk" import SceneLayout, SceneName, scene_layout','']
    for i in range(a,b):
        name=d['tables'][i]['name']
        writes=[]
        val=project(name,0,'v')
        code.extend([f'pub fn scene_get_{snake(name)}(words: Arena[u32], row: SceneRow) -> {name}:',
                     '\treturn '+val,'',
                     f'pub fn scene_write_{snake(name)}(features: u32, v: {name}, edit dst: Slice[u32]) -> bool:',
                     '\tfacets fuel',f'\tlet layout=scene_layout(features:, table: {i})',
                     '\tif dst.len!=layout.words or dst.len==0: return false',
                     '\tfor i in 0..<dst.len: dst[i]=0',*writes,'\treturn true',''])
    (out/f'scene_rows{number}.lsrk').write_text('\n'.join(code))
