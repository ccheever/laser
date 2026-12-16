"""Build a standalone oracle for the pin's pure tables without modifying their bodies."""
import json
import re
from pathlib import Path

def sections(root):
    schema=json.loads((root/'kernel/tables/schema.json').read_text())
    nodes=(root/'web/src/nodes.rs').read_text()
    props=(root/'web/src/props.rs').read_text()
    tests=(root/'web/src/nodes_tests.rs').read_text()
    controls=(root/'kernel/schema/src/control.rs').read_text()
    def enum(name, items):
        return '#[derive(Debug,Copy,Clone,PartialEq,Eq)] pub enum '+name+'{'+','.join(f'{k}={v}' for k,v in items)+'}\nimpl '+name+'{const ALL:[Self;'+str(len(items))+']=['+','.join('Self::'+k for k,v in items)+'];}\n'
    def pascal(name):
        return ''.join(x[:1].upper()+x[1:] for x in re.split(r'[-_\s]',name))
    generated=enum('NodeType',[(x['name'],x['id']) for x in schema['nodeTypes']])
    generated+=enum('PropId',[(pascal(x['name']),x['id']) for x in schema['props']])
    generated+=enum('ControlKind',list(zip(re.findall(r'^    (\w+),',controls,re.M),range(12))))
    generated+='impl PropId { fn name(self)-> &\'static str { match self {'+''.join('Self::'+pascal(x['name'])+'=>'+json.dumps(x['name'])+',' for x in schema['props'])+'}}}\n'
    display=next(x['bit'] for x in schema['styles'] if x['field']=='display')
    generated+='pub enum StyleId { Display='+str(display)+' }\n'
    for name,file in [('grouped','grouped'),('drawing','drawing')]:
        raw=(root/f'web/src/{file}.rs').read_text()
        generated+='mod '+name+' {'+'\n'.join(re.findall(r'^pub\(crate\) const (?:LIST|ROW|WRAPPER): .+$',raw,re.M))+'}\n'
    generated+='mod nodes { use super::{NodeType,exact_kernel_style};\n'
    generated+=nodes[nodes.index('pub(crate) const SVG'):nodes.index('pub(crate) fn heading_tag')]
    generated+=nodes[nodes.index('pub(crate) fn default_css'):nodes.index("pub(crate) fn element")]+ '}\n'
    generated+='mod props { use super::PropId;\n'
    generated+=props[props.index('#[derive(Clone, Copy'):props.index('impl SiteValue')]
    generated+=props[props.index('#[rustfmt::skip]'):props.index('pub(crate) fn inert_binding')]
    generated+=props[props.index('pub(crate) fn omitted'):props.index('// Compare with the last request')]
    generated+=props[props.index('pub(crate) fn accepts'):props.index('#[cfg(test)]\npub(crate) fn attribute')]
    generated+='}\nuse PropId as P;\n'+tests[tests.index('fn prop_values'):tests.index('fn cases()')]
    source=(root/'web/src/projection.rs').read_text()
    generated+=source[source.index('pub(crate) fn escape('):source.index('\n}', source.index('pub(crate) fn escape('))+2]
    generated+="impl PropId { fn image_hint(self)->Option<(&'static [&'static str],&'static str)>{match self {"
    for x in schema['props']:
        if 'image_hint' in x:
            generated+='Self::'+pascal(x['name'])+'=>Some((&'+json.dumps(x['image_hint'][0])+',"")),'
    generated+='_=>None}}} mod serde_json {pub fn to_string(s: &str)->Result<String,()>{Ok(format!("{s:?}"))}}\n'
    source=(root/'web/src/idref.rs').read_text()
    generated+=source[source.index('#[derive(Clone)]'):source.index('#[derive(Default)]')]
    urls=(root/'contract/types/src/url.rs').read_text()
    generated+='mod sanitize {\n'+urls[urls.index('pub const RASTER_DATA_IMAGE_PREFIXES'):urls.index('/// Generates the emitted JS runtime')]+ ' }\n'
    generated+=props[props.index('pub(crate) fn image_url'):props.index('pub(crate) fn binding(')]
    for test,name in [('image_sources_refuse_unsafe_constant_urls_by_name','IMAGES'),('href_refuses_unsafe_constant_and_svg_urls_by_name','HREFS')]:
        body=tests.split('fn '+test+'()',1)[1].split('\n}',1)[0]
        arrays=re.findall(r'for (?:source|bad|ok) in \[(.*?)\] \{',body,re.S)
        assert len(arrays)==2
        generated+='const '+name+': &[&str]=&['+''.join(arrays)+'];\n'
    return '#![allow(dead_code)]\nextern crate self as exact_kernel_style;\n'+generated

def capture(root,work,run,mode):
    src=work/'tables.rs'
    src.write_text(sections(root)+Path('oracle/tables.rs').read_text())
    run('rustc','--edition=2021',src,'-o',work/'tables')
    data=run(work/'tables')
    vectors=Path('oracle/tables.tsv')
    if mode=='capture': vectors.write_text(data)
    assert vectors.read_text()==data
    return data

def pack(data,literal,stage):
    import struct
    rows,values,edges,urls=bytearray(),bytearray(),bytearray(),bytearray()
    counts=dict(rows=0,values=0,edges=0,urls=0)
    for line in data.splitlines():
        kind,*args=line.split('\t')
        if kind=='url':
            raw=bytes.fromhex(args[1])
            why=bytes.fromhex(args[3])
            urls.extend(bytes([int(args[0]),len(raw),int(args[2]),len(why)])+raw+why)
            counts['urls']+=1
        elif kind=='edges':
            a,b,c=[s.encode() for s in args[:3]]
            edges.extend(bytes([len(a),len(b),len(c),int(args[3]),int(args[4])])+a+b+c)
            counts['edges']+=1
        elif kind=='attr':
            a,b,c=[s.encode() for s in args[3:]]
            values.extend(struct.pack('<HBBBBB',*map(int,args[:3]),len(a),len(b),len(c))+a+b+c)
            counts['values']+=1
        else:
            ident,label,tag,text,*extra=args
            printer,target,tags=extra or ('0','0','')
            for field,expected in enumerate([text.encode(),tags.encode(),label.encode(),bytes(map(int,[tag,printer,target]))]):
                rows.extend(struct.pack('<BHBH',['node','control','prop'].index(kind),int(ident),field,len(expected))+expected)
            counts['rows']+=1
    stage['tables']=counts
    assert counts['rows']==376 and min(counts.values())>0
    return Path('oracle/replay.lsrk').read_text()+''.join(
        f'\npub fn test_web_nodes_{k}() -> u32:\n\treturn web_nodes_check_{k}({literal(v)})\n'
        for k,v in [('rows',rows),('values',values),('edges',edges),('urls',urls)])
