"""Install thin wrappers into an isolated copy. Only constants cross at build time."""
from pathlib import Path
import ast,json,re
here=Path(__file__).resolve().parent
src=here.parent.parent
def quote(s):
    return json.dumps(s,ensure_ascii=False)
def rom(file,name):
    text=(src/(file+'.lsrk')).read_text()
    raw=re.search(r'^const '+name+r': [^=]+=(.+)$',text,re.M)[1]
    return ast.literal_eval(raw)
def constant(file,name):
    return 'pub(crate) const '+name+': &str = '+quote(rom(file,name).decode())+';\n'
def array(name,file,key,public=False):
    items=rom(file,key).decode().split('\0')
    prefix='/// Ordered names from the K declaration.\npub ' if public else ''
    return f'{prefix}const {name}:[&str;{len(items)}] = ['+','.join(map(quote,items))+'];\n'
def install(lower):
    main=lower/'lib.rs'
    main.write_text(main.read_text()+'\nmod locales_projection;\n')
    ids=set()
    for path in (src/'sources.txt').read_text().splitlines():
        if path not in ('cldr.lsrk','unicode.lsrk','directions.lsrk'):
            ids.update(re.findall(r'b"(lower-[a-z-]+)(?:"|\\x00)',(src/path).read_text()))
    projection=(here/'projection.rs').read_text()+'\nconst IDS:&[&str]=&'+json.dumps(sorted(ids))+';\n'
    (lower/'locales_projection.rs').write_text(projection)
    for name in ['intersect','live_time','media','frames','formats','strings']:
        if name+'.lsrk' not in (src/'sources.txt').read_text().splitlines(): continue
        path=lower/(name+'.rs')
        original=path.read_text()
        body='//! K adapter for '+name+'.\n'+(here/path.name).read_text()
        if name=='intersect':
            for key in ['CL_INTERSECT_ID','CL_INTERSECT_MSG']: body+=constant(name,key)
        if name=='live_time':
            body+=constant(name,'CL_LIVE_TIME_INSTANT_REFUSAL').replace('CL_LIVE_TIME_','')
        if name=='strings':
            for key in ['STRINGS_ID','NAMED_ERROR','KEY_ERROR','SLOT','FORMAT_SLOT','FIELD']:
                body+=constant(name,'CL_LOCALES_'+key)
        if name=='formats':
            body+=array('FIELDS','cldr','CL_FORMATS_FIELDS',True)
            tests=original[original.index('#[test]'):]
            body+=tests
        if name=='media':
            body+=array('FIELDS',name,'CL_LOCALES_FIELDS')
            body+=array('SESSION_ACTIONS',name,'CL_MEDIA_SESSION_ACTIONS',True)
            body+=array('AUDIO_NAMES',name,'CL_LOCALES_AUDIO_NAMES')
            for key in ['WIDTH','HEIGHT']:
                body+=f'const {key}: f64 = '+str(rom(name,'CL_LOCALES_AUDIO_'+key))+'.0;\n'
            tag=rom(name,'CL_MEDIA_AUDIO')
            body+='''pub(crate) const AUDIO: crate::tags::Tag = crate::tags::Tag {
    node_type: exact_kernel_style::NodeType::Video, fixed_styles:&[],
    fixed_props:&[(PropId::SemanticTag,'''+quote(tag[3:].decode())+''')],
    positional:Some(PropId::Src),
};
'''
            body+=f'const _: () = assert!(AUDIO.node_type as u8=={tag[0]} && PropId::SemanticTag as u8=={tag[1]} && PropId::Src as u8=={tag[2]});\n'
        # Record actual completed adapter calls once per process and module.
        body=re.sub(r'(cl_ffi::cl_\w+\([^;]*?\)\s*\.unwrap\(\))',r'crate::locales_projection::trace("'+name+r'",\1)',body)
        path.write_text(body)
