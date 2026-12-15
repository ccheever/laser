"""Project K constants for Rust static borrows. Every decision calls the ABI."""
import ast, json, os, re, shutil
from pathlib import Path

here=Path(__file__).resolve().parent
src=here.parents[1]

def replace(s,fn,body):
    start=s.index('{',s.index('fn '+fn+'('))
    end=s.index('\n}',start)
    return s[:start+1]+'\n'+body+s[end:]

def rom(path,key):
    return ast.literal_eval(re.search(r'^const '+key+r': Slice\[u8\]=(.+)$',path.read_text(),re.M)[1])

def strings(data):
    return json.dumps(data.decode().split('\0'),ensure_ascii=False)

def install(lower):
    for module in ['metrics','containment','box_transform']:
        shutil.copy(here/(module+'.rs'),lower)
    shutil.copy(here/'common.rs',lower/'values_ffi.rs')
    with (lower/'lib.rs').open('a') as f:
        f.write('\nmod values_ffi;\n')
    shutil.copy(here/'stream.rs',lower/'values_stream.rs')
    with (lower/'lib.rs').open('a') as f:
        f.write('mod values_stream;\n')
    edits=lower/'edits.rs'
    s=edits.read_text()
    edits.write_text((here/'edits.rs').read_text()+'\n'+s[s.index('#[cfg(test)]'):])
    ov=lower/'overflow.rs'
    original=ov.read_text()
    ov.write_text((here/'overflow.rs').read_text()+'\n'+original[original.index('#[cfg(test)]'):])
    bits=rom(src/'contain.lsrk','CL_VALUES_CONTAINS_ABSOLUTE')
    const='/// Style rows that form a containing block.\npub const CONTAINS_ABSOLUTE: [StyleId;16] = ['+','.join(f'StyleId::ALL[{i}]' for i in bits)+'];\n'
    (lower/'contain.rs').write_text((here/'contain.rs').read_text()+'\n'+const)
    prop=lower/'values/prop_syntax.rs'
    pre=prop.read_text().split('pub(crate) fn prop_syntax')[0]
    k=src/'prop_syntax.lsrk'
    s=pre+(here/'prop.rs').read_text()
    s+='\npub(super) const WORDS: &[(&str, &[&str])] = &[\n'
    for i in range(19):
        label,words=rom(k,'CL_VALUES_WORDS_'+str(i)).split(b'\0',1)
        s+='('+json.dumps(label.decode(),ensure_ascii=False)+', &'+strings(words)+'),\n'
    s+='];\n'
    for name in ['PRELOAD','CROSS']:
        s+='const '+name+': &[&str] = &'+strings(rom(src.parent/'locales/media.lsrk','CL_LOCALES_'+name))+';\n'
    prop.write_text(s)
    style=lower/'values/style_syntax.rs'
    original=style.read_text()
    style.write_text('use super::{tags, Attr, Expr, StyleId};\n'+original[original.index('/// Syntax consumed'):original.index('pub(crate) fn style_syntax')]+(here/'style.rs').read_text())
    f=lower/'values.rs'
    s=f.read_text()
    s=s[:s.index('fn literal_text(')]+(here/'literals.rs').read_text()+s[s.index('fn named('):]
    s=s[:s.index('pub(crate) fn flex_component(')]+(here/'flex.rs').read_text()+s[s.index('fn multicol_value('):]
    s=s[:s.index('pub(crate) fn check_prop_value(')]+(here/'admission.rs').read_text()+s[s.index('pub(crate) fn flex_component('):]
    s=s[:s.index('pub(crate) fn describe(')]+(here/'describe.rs').read_text()+s[s.index('pub(crate) fn four_sided('):]
    s=s[:s.index('pub(crate) fn scheme_colours(')]+(here/'fields.rs').read_text()+s[s.index('fn builds_platform_color('):]
    s=s[:s.index('pub(crate) fn check_position_area(')]+s[s.index('fn refused_keyword('):]
    s=s[:s.index('pub(crate) fn check_paragraph_dirs(')]+s[s.index("impl crate::Lowerer<'_>"):]
    s=s[:s.index('fn named(')]+s[s.index('fn reason_parts('):]
    s=s[:s.index('fn builds_platform_color(')]+(here/'checks.rs').read_text()+s[s.index('#[derive(Clone)]\nstruct Bound'): ]
    s=s[:s.index('fn multicol_value(')]+s[s.index('#[cfg(test)]\nmod tests;'):]
    s=replace(s,'four_sided','    cl_ffi::cl_values_four_sided(&rows.iter().map(|r|*r as u8).collect::<Vec<_>>()).unwrap()')
    s=replace(s,'target_literal','    cl_ffi::cl_values_target_literal(s.as_bytes()).unwrap()')
    s=replace(s,'aria_takes_bool','''    cl_ffi::cl_values_aria_takes_bool(words.first().unwrap_or(&"").as_bytes(), words.get(1).unwrap_or(&"").as_bytes()).unwrap()''')
    s=replace(s,'aria_words','''    prop_syntax::WORDS.get(cl_ffi::cl_values_aria_words(prop as u32).unwrap() as usize).copied()''')
    s=replace(s,'aria_bool_literal','''    let (k,t) = crate::values_ffi::string(value);
    match cl_ffi::cl_values_aria_bool_literal(k,t).unwrap() {
        0 => Some(Expr::Bool(false,value.span())),
        1 => Some(Expr::Bool(true,value.span())),
        _ => None,
    }''')
    pairs=[strings(rom(k,'CL_VALUES_'+key)) for key in ['SPELL','CORRECT']]
    s=replace(s,'bool_words','    '+str('['+','.join(pairs)+']')+'.get(cl_ffi::cl_values_bool_words(prop as u32).unwrap() as usize).map(|w| (w[0],w[1]))')
    start=s.index('{',s.index("fn computed_string_arm<'a>"))
    end=s.index('\n}',start)
    s=s[:start]+'''{
    assert!(bound.is_empty());
    let mut graph=arm_projection::Arms::default();
    graph.push(e,scope,shapes,rows);
    let mut work=vec![0;graph.spans.len()*4];
    let r=cl_ffi::cl_values_computed_string_arm(&graph.rows,&mut work).unwrap();
    assert_ne!(r,u64::MAX);
    crate::values_ffi::trace("arms");
    #[cfg(test)]
    for _ in 0..(r>>32) { tests::record_string_arm_visit(); }
    graph.spans.get(r as u32 as usize).copied()
''' +s[end:]
    f.write_text(s+'\nmod arm_projection;\n')
    shutil.copy(here/'arms.rs',lower/'values/arm_projection.rs')
