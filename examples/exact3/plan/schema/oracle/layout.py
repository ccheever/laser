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
