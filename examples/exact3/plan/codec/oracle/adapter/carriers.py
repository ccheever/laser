"""Reconstruct typed carriers from fields already admitted and indexed by K."""
from pathlib import Path
import re

def pascal(name):
    return ''.join(w[0].upper()+w[1:] for w in re.split('[-_]',name))

def field(table,f,index):
    kind,_,target=f['codec'].partition(':')
    name=f['name']
    cell=f'payload[start+{index}]'
    low=f'({cell} as u32)'
    high=f'(({cell}>>32) as u32)'
    if kind=='bool':
        value=cell+'!=0'
    elif kind=='enum':
        value=f'{target}::from_wire({cell} as u8).unwrap()'
    elif kind=='f64':
        value=f'f64::from_bits({cell})'
    elif kind in ('u8','u16','u32','i32'):
        value=f'{cell} as {kind}'
    elif kind=='str':
        ctor='IconPathId' if (table,name)==('icons','path') else 'StrId'
        value=f'{ctor}{low}'
    elif kind=='idx':
        value=f'{pascal(target)}Id{low}'
    elif kind=='opt':
        value=f'id({cell}).map({pascal(target)}Id)'
    elif kind=='range':
        value=f'{pascal(target)}Range{{start:{low},len:{high}}}'
    elif kind in ('code','bytes'):
        value=f'{kind.capitalize()}{{offset:{low},len:{high}}}'
    else:
        raise ValueError(f)
    return f'{name}:{value}'

def decode(tables):
    projection=[]
    names=[]
    for i,t in enumerate(tables):
        name=t['name']
        names.append(name)
        at=24+3*i
        row=pascal(name)+'Row'
        fields=','.join(field(name,f,j) for j,f in enumerate(t['fields']))
        construct=f'''(0..w[{at}] as usize).map(|i|{{
            let start=w[{at+1}] as usize+i*{len(t['fields'])};
            {row}{{{fields}}}
        }})'''
        if name in ('nodes','bindings'):
            construct=f'''if let Some(source)=lent {{
                Rows::lent(span(source,w[{at+2}]))
            }} else {{
                let mut v=Rows::default();
                v.to_mut().extend({construct});
                v
            }}'''
        else:
            construct+='.collect()'
        projection.append(f'let {name}={construct};')
    projection.append('Ok(Plan{kernel_schema_digest,compiler_identity,app_id,router,locale,format,snapshot_entry,surface,snapshot_refresh,strings,code,data,'+','.join(names)+'})')
    body=Path(__file__).with_name('decode.rs').read_text()
    return body.replace('// PROJECT_ROWS','\n'.join(projection))

def presence(tables):
    project='fn presence(p:&Plan)->Vec<u8>{ let mut v=vec!['
    project+=''.join('p.'+key+'.is_some() as u8,' for key in ['router','locale','format','snapshot_refresh'])+'];\n'
    for t in tables:
        opts=[f['name'] for f in t['fields'] if f['codec'].startswith('opt:')]
        if opts:
            project+='for r in p.'+t['name']+'.iter(){'
            project+=''.join('v.push(r.'+key+'.is_some() as u8);' for key in opts)+'}\n'
    project+='v}\n'
    return project
