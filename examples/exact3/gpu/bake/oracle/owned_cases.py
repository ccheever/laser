"""Replay supplementary rows and isolate their implementation for kmutate."""
from pathlib import Path
import os, re, struct, shutil, sys

def pack(items):
    data=b'' if items=='-' else b''.join(struct.pack('<I',int(x)) for x in items.split(','))
    return 'b"'+''.join('\\x%02x'%b for b in data)+'"'

def raw(data):
    return 'b"'+''.join('\\x%02x'%b for b in bytes.fromhex(data.replace('-','')))+'"'

def suite(name):
    base=Path('oracle/owned')/name
    yield base.with_suffix('.lsrk').read_text()
    for i,line in enumerate(base.with_suffix('.vectors').read_text().splitlines()):
        kind,*a=line.split()
        if kind=='stream':
            expr=f'gb_stream_test(data: {pack(a[0])}, expected: {pack(a[1])})'
        elif kind=='message':
            expr=f'gb_message_test(code: {a[0]}, name: {raw(a[1])}, detail: {raw(a[2])}, data: {pack(a[3])}, expected: {raw(a[4])})'
        elif kind=='projection':
            expr=f'gb_result_test(count: {a[0]}, full: {a[1]}, expected: {raw(a[2])})'
        elif kind=='reading':
            expr=f'gb_paths_test(step: {a[0]}, nonce: {a[1]}, result: {a[2]}, expected: {raw(a[3])})'
        elif kind=='fixture':
            expr=f'gb_fixture_test(data: {pack(a[0])}, keys: {raw(a[1])}, sources: {raw(a[2])}, calls: {pack(a[3])}, order: {pack(a[4])})'
        elif kind=='census':
            expr=f'gb_census_test(names: {raw(a[0])}, lengths: {pack(a[1])}, game: {raw(a[2])}, id: {a[3]}, data: {raw(a[4])}, code: {a[5]}, expected: {pack(a[6])}, msg: {raw(a[7])})'
        elif kind=='payload':
            expr=f'gb_payload_test(expected: {raw(a[0])})'
        elif kind=='required':
            expr=f'gb_required_test(data: {pack(a[0])}, names: {raw(a[1])}, stage: {a[2]}, name: {raw(a[3])}, want: {a[4]}, expected: {raw(a[5])})'
        elif kind=='slottext':
            expr=f'gb_slot_test(code: {a[0]}, limit: {a[1]}, expected: {raw(a[2])})'
        elif kind=='pipeline':
            expr=f'gb_pipeline(stage: {a[0]}, mappings: {a[1]})=={a[2]}'
        elif kind=='diagnostic':
            expr=f'gb_validator_test(op: {a[0]}, detail: {raw(a[1])}, expected: {raw(a[2])})'
        elif kind=='dxc':
            expr=f'gb_dxc_open(ok: {a[0]}, version: {raw(a[1])})=={a[2]} and gb_dxc_space(group: {a[3]})=={a[4]}'
        elif kind=='target':
            expr=f'gb_target(mode: {a[0]}, count: {a[1]}, stages: {raw(a[2])})=={a[3]}'
        elif kind=='keyorder':
            expr=f'gb_order_test(keys: {raw(a[2])}, width: {a[0]}, unique: {a[1]}, expected: {pack(a[3])})'
        elif kind=='rows':
            expr=f'gb_rows_test(mode: {a[0]}, data: {pack(a[1])}, expected: {pack(a[2])})'
        elif kind=='conflict':
            expr=f'gb_conflict_test(data: {pack(a[0])}, code: {a[1]})'
        elif kind=='stage':
            expr=f'gb_dims_test(tag: {a[0]}, data: {pack(a[1])}, code: {a[2]}, expected: {pack(a[3])})'
        else:
            raise ValueError(line)
        yield f'pub fn test_{name}_{i}() -> bool:\n\tfacets no_gc, fuel\n\treturn {expr}'

def isolated(name):
    directory=Path(os.environ['S'])
    shutil.copyfile('owned/fields.lsrk',directory/'fields.lsrk')
    with (directory/'unit.lsrk').open('w') as out:
        print(Path('owned',name+'.lsrk').read_text(),file=out)
        if name=='census':
            for part in Path('order').read_text().split():
                if part.startswith('vendor/') or part in ('types','game'):
                    print(Path(part+'.lsrk').read_text(),file=out)
        if name in ('pipeline','reading','messages'):
            print(Path('vendor/manifest/bytes.lsrk').read_text().split('fn gm_err')[0],file=out)
        if name in ('diagnostic','required'):
            print(Path('vendor/manifest/bytes.lsrk').read_text().split('fn gm_put')[0],file=out)
            print(Path('output.lsrk').read_text().split('@export_abi')[0],file=out)
        for file,names in [('vendor/base/006/text','base_compare|base_find|base_scalar'),('reflect','gb_vertex_kind'),('oracle/replay','gb_unpack|gb_same')]:
            if name=='census' and file.startswith('vendor/'): continue
            for part in re.split(r'(?=^(?:pub )?fn )',Path(file+'.lsrk').read_text(),flags=re.M):
                if re.match(r'(?:pub )?fn ('+names+r')\(',part):
                    print(part.split('@export_abi')[0],file=out)
        for text in suite(name):
            print(text,file=out)

if __name__=='__main__':
    isolated(sys.argv[1])
