"""Extract the pinned ICU4X 2.4 likely-script and RTL tables, once."""
import ast, re,sys
from pathlib import Path
root=Path(sys.argv[1])
def read(crate,name):
    return (root/('icu_locale'+crate+'_data-2.4.0/data/locale_'+name+'_v1.rs.data')).read_text()
def arrays(s):
    return [ast.literal_eval(x).lower() for x in re.findall(r'b"[^"]*"',s)]
def emit(name,data):
    print('const CL_LOCALES_'+name+': Slice[u8]=b"'+data.decode().replace('\0',r'\x00')+'"')
print('// ICU4X 2.4.0 likely subtag and script direction data. See oracle/icu.py.')
emit('RTL',arrays(read('','script_direction').split('rtl: unsafe')[1])[0])
for field,ks,vs,index in [('language',3,7,0),('language_region',6,4,0),('region',3,7,3)]:
    rows={}
    sources=[('_fallback','language'),('','extended')] if field!='region' else [('','script_region'),('','extended')]
    for crate,name in sources:
        s=read(crate,'likely_subtags_'+name).split(' '+field+': unsafe')[1].split('},\n')[0]
        keys,values=arrays(s)
        assert len(keys)//ks==len(values)//vs
        for i in range(len(keys)//ks):
            rows.setdefault(keys[i*ks:i*ks+ks],values[i*vs+index:i*vs+index+4])
    emit(field.upper(),b''.join(k+v for k,v in sorted(rows.items())))
