import ast
import json
import re
from pathlib import Path

here=Path(__file__).resolve().parent
group=here.parents[1]

def constant(file,name):
    k=(group/file).read_text()
    return ast.literal_eval(re.search('^const '+name+r': Slice\[u8\]=(.*)$',k,re.M)[1]).decode()

def replace(text, start, body):
    a=text.index(start)
    b=text.index('{',a)+1
    end=text.index('\n}\n',b)
    return text[:b]+'\n    '+body+text[end:]

def install(lower):
    test_modules={}
    for name in ('vocab.rs','dataset.rs','editor_grammar.rs'):
        raw=(lower/name).read_text()
        test_modules[name]=raw[raw.index('#[cfg(test)]'):]
    code=(here/'part_colors.rs').read_text()
    table=constant('part_colors.lsrk','CL_PART_COLORS_COLORS').split('\0')[:-1]
    rows=['('+', '.join(map(json.dumps,table[i:i+3]))+')' for i in range(0,len(table),3)]
    code+='\n/// Declaration, dataset key and property.\npub const COLORS: &[(&str, &str, &str)] = &['+',\n'.join(rows)+'];\n'
    code+='const PAIR_ERROR: &str = '+json.dumps(constant('part_colors.lsrk','CL_PART_COLORS_PAIR_ERROR'))+';\n'
    (lower/'part_colors.rs').write_text(code)
    d=lower/'dataset.rs'
    text=d.read_text().replace('use crate::{err, LowerError, Lowerer};','use crate::{LowerError, Lowerer};')
    text=text[:text.index('/// Words the web targets')] + text[text.index("/// The word of a "):]
    text=text.replace('use exact_kernel_style::PropId;', '')
    paints=constant('dataset.lsrk','CL_DATASET_PAINT_PARTS').split('\0')[:-1]
    assert len(paints)==13*3, "incomplete K paint table"
    rows=['('+', '.join(map(json.dumps,paints[i:i+3]))+')' for i in range(0,len(paints),3)]
    start=text.index('= &[',text.index('pub const PAINT_PARTS:'))
    text=text[:start]+'= &[ '+',\n'.join(rows)+text[text.index('];',start):]
    for name in ('word','is_word','reserved'):
        arg='name' if name=='word' else 'word'
        body=f'crate::cl_ffi::cl_dataset_{name}({arg}.as_bytes()).unwrap()'
        if name=='word':
            body='name.get('+body+' as usize..)'
        text=replace(text,'pub fn '+name+'(',body)
    text=replace(text,'pub(crate) fn paint_part(', 'crate::cl_ffi::cl_dataset_paint_part(name.as_bytes()).unwrap()')
    text=replace(text,'pub(crate) fn refused(', """let mut dst=vec![0;a.name.len()+256];
    let n=crate::cl_ffi::cl_dataset_refused(a.name.as_bytes(),&mut dst).unwrap();
    (n!=0).then(||decode_error(&dst[..n as usize],a.span))""")
    text=text[:text.index('fn hatch_refusal(')]+text[text.index('/// Reserved dataset keys'):]
    text=text[:text.index('pub fn part_value(')]+text[text.index('pub(crate) fn paint_part('):]
    text=text[:text.index("impl Lowerer<")]+(here/'dataset.rs').read_text()+text[text.index('#[cfg(test)]'):]
    d.write_text(text)
    g=lower/'editor_grammar.rs'
    text=g.read_text()
    for style in ['textmate','treesitter']:
        name='generate_'+style+'_grammar'
        result='serde_json::from_slice(&buf).unwrap()' if style=='textmate' else 'String::from_utf8(buf).unwrap()'
        text=replace(text,'pub fn '+name+'(',f'''let mut buf=vec![0;65536];
    let n=crate::cl_ffi::cl_editor_grammar_{name}(&mut buf).unwrap();
    assert_ne!(n,u32::MAX);
    buf.truncate(n as usize);
    {result}''')
    text=replace(text,'pub fn check_source(', (here/'stages.inc').read_text())
    text=text[:text.index('fn alternation(')]+text[text.index('/// Generates the canonical TextMate'):]
    for helper in ('use crate::vocab;', 'use contract_syntax::HOST_COMMANDS;', 'fn regex_escape('):
        text=text.replace(helper,'#[cfg(test)]\n'+helper)
    text=text.replace(', KNOWN_UNITS, OPERATORS','').replace('use serde_json::{json, Value};','use serde_json::Value;')
    g.write_text(text)
    v=lower/'vocab.rs'
    text=replace(v.read_text(),'pub fn compile_attr(', 'COMPILE_ATTRS.get(crate::cl_ffi::cl_vocab_compile_attr(name.as_bytes()).unwrap() as usize)')
    for name in ['tags','attrs_ref','renamed','html_tags']:
        key='attrs' if name=='attrs_ref' else name
        target={'tags':'tag','attrs':'attr','renamed':'renamed','html_tags':'html_tag'}[key]
        conversion={'tag':'tag_by_id(id,data).unwrap()','attr':'target_by_id(id,data).unwrap()',
                    'renamed':'std::str::from_utf8(data).unwrap()','html_tag':'std::str::from_utf8(data).unwrap()'}[target]
        collection=f'''let mut buf=vec![0;24576];
        let n=crate::cl_ffi::cl_vocab_{key}(&mut buf).unwrap();
        let names=std::str::from_utf8(&buf[..n as usize]).unwrap();
        names.split_terminator(char::from(0)).map(|word| {{
            let id=crate::cl_ffi::cl_tags_{target}(word.as_bytes()).unwrap();
            let (name,data)=descriptor(word,id,{str(target=='tag').lower()});
            (name,{conversion})
        }}).collect()'''
        if name=='attrs_ref':
            collection="static ATTRS: std::sync::OnceLock<Vec<(&'static str, AttrTarget)>> = std::sync::OnceLock::new();\n    ATTRS.get_or_init(|| {\n        "+collection+"\n    })"
        text=replace(text,'fn '+name+'(',collection)
    text=text.replace('PropId, StyleCodec, StyleId','PropId, StyleId')
    text=text.replace('use crate::tags::{self, AttrTarget, Tag};',
                      'use crate::tags::{AttrTarget, Tag};\n#[cfg(test)] use crate::tags;')
    text=text[:text.index('fn sorted(')]+text[text.index('/// Tags handled by'):]
    text=text[:text.index('macro_rules! button_default')]+text[text.index('pub const BUTTON_DEFAULT_NOTE:'):]
    import runpy
    extras=runpy.run_path(str(here/'vocabulary.py'))
    bridge=runpy.run_path(str(here/'descriptors.py'))['bridge']
    v.write_text(extras['bypass'](extras['constants'](text,constant),replace)+'\n'+bridge(group.parent))
    projection=(group.parent/'tags/oracle/adapter/valued.rs').read_text()
    projection=projection[projection.index('pub(crate) fn project('):projection.index('pub(crate) fn requires_authored_value(')]
    design=(group.parent/'design_rows/oracle/adapter/view.rs').read_text()
    helpers=design[design.index('    fn word('):design.index('    pub fn attributes(')]
    host=(here/'style_hosts.rs').read_text()
    assert host.count('    fn attributes(')==1
    (lower/'style_hosts.rs').write_text(host.replace('    fn attributes(',helpers+'    fn attributes(')+projection)
    text=replace(d.read_text(),'pub fn data_words(','attr_words(file, false)')
    text=replace(text,'pub fn hatch_words(','attr_words(file, true)')
    a=text.index('fn attr_words(')
    b=text.index('\n}',a)+2
    d.write_text(text[:a]+(here/'words.rs').read_text()+text[b:])
    for name in ('vocab.rs','dataset.rs','editor_grammar.rs'):
        assert str(test_modules[name]) in (lower/name).read_text(),name
