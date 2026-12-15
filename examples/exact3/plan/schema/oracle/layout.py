"""Audit the frozen projections independently of both emitters."""
import hashlib
import json
import re

def audit(src, work):
    raw=(src.parent/'types.lsrk').read_bytes()
    assert hashlib.sha256(raw).hexdigest()=='56c6fa004b608f50f6f913f11d860621bbcc18fe888dd2f83e8439497d016ce6'
    declarations=raw.decode()
    spec=json.loads((work/'format.json').read_text())
    records=re.findall(r'^record (Plan\w+Row):\n((?:\t.*\n)+)',declarations,re.M)
    records=dict(records)
    generated=(work/'typed.lsrk').read_text()
    count=0
    types={'str':'PlanStrId','range':'PlanRange','opt':'u32','idx':'u32','code':'PlanCode',
           'bytes':'PlanBytes','u16':'u32','f64':'u64'}
    widths={'u8':1,'bool':1,'enum':1,'u16':2,'range':8,'f64':8,'code':8,'bytes':8}
    for i,t in enumerate(spec['tables']):
        name=t['name']
        key='Plan'+''.join(x.capitalize() for x in name.split('_'))+'Row'
        expected=''
        layout=''
        for field in t['fields']:
            tag,_,arg=field['codec'].partition(':')
            ty=types.get(tag,tag)
            if tag=='enum': ty='Plan'+arg
            if name=='icons' and field['name']=='path': ty='PlanIconPathId'
            expected+=f"\t{field['name']}: {ty}\n"
            layout+=str(widths.get(tag,4))
            count+=1
        assert records[key]==expected,key
        assert f'const PLAN_TABLE_{name.upper()}: u32={i}\n' in generated
        assert f'const PLAN_LAYOUT_{name.upper()}: Slice[u8]=b"{layout}"\n' in generated
        for suffix in ['read','replace','append']:
            assert generated.count('fn plan_'+name+'_'+suffix+'(')==1
    return dict(rows=len(spec['tables']),fields=count,enums=len(spec['enums']),
                opcodes=len(spec['opcodes']),stdlib=len(spec['stdlib']))

def projections(work):
    """Exercise every projection, even fields absent in the Cargo fixtures."""
    spec=json.loads((work/'format.json').read_text())
    cases=[]
    for i,t in enumerate(spec['tables']):
        name=t['name']
        layout='PLAN_LAYOUT_'+name.upper()
        width=len(t['fields'])
        lines=[f'pub fn test_plan_schema_projection_{i}() -> bool:',
               'facets no_gc, fuel','var cells: Arena[u64]=arena_new(0)',
               f'var t=plan_rows_new({layout})',
               f'var raw: FixedArray[u64,{width}]=fixed_new()']
        checks=[]
        for j,f in enumerate(t['fields']):
            tag,_,arg=f['codec'].partition(':')
            key='row.'+f['name']
            value=0xf0000000+17*i+j
            if tag in ['code','range','bytes']:
                hi=0x80000000+j
                start='start' if tag=='range' else 'offset'
                checks.append(f'if {key}.{start}!={value} or {key}.len!={hi}: return false')
                value+=hi<<32
            elif tag=='bool':
                value=1
                checks.append(f'if not {key}: return false')
            else:
                if tag=='enum':
                    value=len(spec['enums'][arg])-1
                    key+='.wire'
                if tag=='u8': value=200+j
                if tag=='u16': value=63000+j
                if tag=='str': key+='.index'
                if tag=='opt' and j%2==0: value=0xffffffff
                checks.append(f'if {key}!={value}: return false')
            lines.append(f'raw[{j}]={value}')
        lines.extend([
            f'if not plan_rows_append(edit t:, edit cells:, data: b"", layout: {layout}, row: raw.as_slice(), limit: PLAN_NONE): return false',
            f'let row=plan_{name}_read(t:, cells:, data: b"", id: 0)',*checks,
            f'if not plan_{name}_append(edit t:, edit cells:, data: b"", value: row, limit: PLAN_NONE): return false',
            f'if not plan_{name}_replace(edit t:, edit cells:, data: b"", id: 0, value: row, limit: PLAN_NONE): return false',
            f'for j in 0..<{width}:',
            f'\tif raw[j]!=cells.at(j) or raw[j]!=cells.at({width}+j): return false',
            'return t.rows==2'])
        cases.append('\n\t'.join(lines))
    return '\n\n'.join(cases)+'\n'
