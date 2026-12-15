"""Project owned K results into the generated Rust carrier for host tests."""
from pathlib import Path
import json
import sys
from .project import projection

here=Path(__file__).resolve().parent
codec=here.parents[2]/'codec/oracle'

def camel(name):
    return ''.join(x.capitalize() for x in name.split('_'))

def cell(table, field):
    kind,_,target=field['codec'].partition(':')
    if kind=='str':
        name='IconPathId' if (table,field['name'])==('icons','path') else 'StrId'
        return name+'(x as u32)'
    if kind=='bool': return 'x!=0'
    if kind=='enum': return target+'::from_wire(x as u8).unwrap()'
    if kind=='opt': return '(x!=u32::MAX as u64).then_some('+camel(target)+'Id(x as u32))'
    if kind=='idx': return camel(target)+'Id(x as u32)'
    if kind=='range': return camel(target)+'Range{start:x as u32,len:(x>>32) as u32}'
    if kind in ('bytes','code'): return kind.capitalize()+'{offset:x as u32,len:(x>>32) as u32}'
    assert kind in ('u8','u16','u32')
    return 'x as '+kind

def install(src,work,rust):
    sys.path.insert(0,str(codec))
    import names
    sys.path.pop(0)
    sys.path.insert(0,str(codec/'adapter'))
    from carriers import presence
    sys.path.pop(0)
    schema=(rust/'plan/tables/format.json').read_text()
    (work/'format.json').write_text(schema)
    names.write(work)
    tables=json.loads(schema)['tables']
    body=['use super::*;','use plan_semantics_k::ffi;',projection(tables,[t['name'] for t in tables])]
    adapter=(codec/'adapter/codec_k.rs').read_text()
    adapter=adapter.replace('ffi::plan_adapter_image(', 'ffi::plan_semantics_image(')
    # The codec adapter's header columns and presence flags, as its
    # overlay generates them: an all-ones optional ID may be present.
    body.append(adapter[adapter.index('fn columns'):adapter.index('pub(super) fn validate')])
    body.append(presence(tables))
    start=adapter.index('pub(super) fn image')
    body.append(adapter[start:adapter.index('    static FIRST:',start)])
    body.append(adapter[adapter.index('    (dst, values.into_iter()'):])
    body.append((work/'field_names.rs').read_text())
    body.append((here/'publish.rs').read_text())
    body.append('fn publish(p:&mut Plan, counts:&[u32], rows:&[u64]) {let mut cells=rows.iter().copied();')
    for i,t in enumerate(tables):
        table=t['name']
        access='.to_mut()' if table in ('nodes','bindings') else ''
        body.append(f'for _ in 0..counts[{i}] {{p.{table}{access}.push({camel(table)}Row {{')
        for f in t['fields']:
            body.append(f["name"]+':{let x=cells.next().unwrap();'+cell(table,f)+'},')
        body.append('});}')
    body.append('assert!(cells.next().is_none());}')
    (src/'codec_k.rs').write_text('\n'.join(body))
    pool=src/'pool.rs'
    pool.write_text(pool.read_text()+'''
impl Strings {
    pub(crate) fn from_semantics(pool:Vec<u8>,at:Vec<u32>)->Self {
        Self {pool:Cow::Owned(pool),at,extra:Vec::new()}
    }
}
''')
