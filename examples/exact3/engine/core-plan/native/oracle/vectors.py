from pathlib import Path
import struct

def policies(literal, suite):
    tests=[]
    for row in Path('oracle/policies.tsv').read_text().splitlines():
        kind,*v=row.split('\t')
        if kind=='tables':
            tests.append(f'cp_native_test_tables(kind:{v[0]},data:{literal(v[1])})')
        elif kind=='owners':
            tests.append(f'cp_native_test_owners({literal(v[0])})')
        elif kind=='none':
            tests.append(f'cp_native_tables_binding_is_refreshing(kind:0,id:{v[0]},code:b"\\x03\\x28")=={v[1]}')
        elif kind=='style':
            i,s,c,r,l,o,d=v
            data=bytes.fromhex(s)
            tag,num=1,0
            if data.startswith(b'#'):
                tag,num=2,int.from_bytes(struct.pack('<d',float(data[1:])),'little')
            tests.append(f'cp_native_test_style(id:{i},tag:{tag},num:{num},s:{literal(s)},carries:{c},rotation:{r},layout:{l},origin:{o},data:{literal(d)})')
        elif kind=='styled':
            tests.append(f'cp_native_test_styled(m:{v[0]},expected:{v[1]},rotation:{v[2]})')
        else:
            assert kind=='nodes'
            n,e,d,b,p=v
            tests.append(f'cp_native_test_nodes(raw:{literal(n)},events:{literal(e)},expected:{literal(d)},bad:{literal(b)},pan:{p})')
    return suite('policies',tests)


def fixtures(literal,suite):
    tests=[]
    for row in Path('oracle/fixtures.tsv').read_text().splitlines():
        if row.startswith('sheet'):
            _,i,u,d,t,f,x=row.split('\t')
            tests.append(f'cp_native_test_sheet(id:{i},ios:{u},dialog:{d},text:{literal(t)},first:{f},expect:{x})')
            continue
        kind,b,e,g,m,h,c,s=row.split('\t')
        assert kind=='fixture'
        tests.append(f'cp_native_test_fixture(data:{literal(b)},events:{literal(e)},selection:{g},mask:{m},host:{h},choices:{literal(c)},expected:{literal(s)})')
    return suite('fixtures',tests)


def readers(literal,suite):
    tests=[]
    trace='\n@export_abi\npub fn test_cp_native_map_trace() -> bool:\n\tvar rows: FixedArray[u32,10]=fixed_new()\n\tvar pool: FixedArray[u8,4]=fixed_new()\n'
    rows=Path('oracle/readers.tsv').read_text().splitlines()
    for row in rows:
        kind,data,*v=row.split('\t')
        if kind=='autocomplete':
            tests.append(f'cp_native_autocomplete({literal(data)})=={v[0]}')
        else:
            assert kind=='target'
            trace+=f'\tif cp_command_targets_record(edit rows:rows.as_mut_slice(),edit pool:pool.as_mut_slice(),key:{literal(data)},node:{v[0]})!=0: return false\n'
            trace+=f'\tif cp_command_targets_resolve(rows:rows.as_slice(),pool:pool.as_slice(),key:{literal(data)})!={v[1]}: return false\n'
    return suite('readers',tests)[0]+trace+'\treturn true\n',len(rows)
