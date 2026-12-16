from pathlib import Path
import shutil, re

here=Path(__file__).resolve().parent
adapter=here/'adapter'
# Original signatures are shared between the observation and replacement runs.
# mode + appends, * returns a vector, ? returns one optional diagnostic.
entries=[
    ('counts','count_plural',21,'Tree::counts(checked)','checked','*'),
    ('miswiring','swipe',16,'Tree::wiring("",attrs,children,None,false,false,fresh)','attrs,children,fresh,out','+'),
    ('miswiring','navigation_keys',17,'Tree::wiring("",root,children,declared,false,false,fresh)','root,children,declared,fresh,out','+'),
    ('miswiring','navigation_split',18,'Tree::wiring(tag,attrs,&[],None,keyed,is_root,fresh)','tag,attrs,keyed,is_root,fresh,out','+'),
    ('miswiring','image_source',19,'Tree::image(positional,fresh)','positional,fresh,out','+'),
    ('sounds','undeclared',11,'Tree::sounds(checked)','checked,out','+'),
    ('names','refusals',6,'Tree::view(view)','view','*'),
    ('roles','keys',7,'Tree::group(attrs,children,span,controlled.wc_view)','attrs,children,span,controlled','?'),
    ('roles','button',8,'Tree::element(tag,&[],Span::default(),children)','tag,children','?'),
    ('roles','dialog_role',9,'Tree::element(tag,attrs,span,&[])','tag,attrs,span','?'),
    ('roles','level_without_heading',10,'Tree::element(tag,attrs,Span::default(),&[])','tag,attrs','?'),
    ('states','dead',1,'Tree::view(view)','view,out','+'),
    ('svg','use_foreign_object',2,'Tree::view(view)','view,out','+'),
    ('parts','round_button_label',3,'Tree::file(checked)','checked','*'),
    ('parts','empty_state_in_list',4,'Tree::file(checked)','checked','*'),
    ('parts','summary_card_in_list',5,'Tree::file(checked)','checked','*'),
]

def install(lower,work,harvest=False):
    src=lower/'src'
    warnings=src/'warnings'
    root=warnings/'wc'
    root.mkdir(exist_ok=True)
    shutil.copyfile(adapter/'tree.rs',root/'tree.rs')
    driver=here/'count_capture.inc' if harvest else adapter/'count_driver.inc'
    (root/'counts.rs').write_text((adapter/'counts.inc').read_text()+driver.read_text())
    shared,body=(adapter/'mod.rs').read_text().split('// HARVEST')
    capture,run=body.split('// ADAPTER')
    (root/'mod.rs').write_text(shared+(capture if harvest else run))
    table=(here.parent/'roles.lsrk').read_text().split('"')[1]
    with (root/'mod.rs').open('a') as f:
        f.write('pub(super) const ARIA:&str="'+table+'";\n')
    if harvest:
        with (root/'mod.rs').open('a') as f:
            f.write('pub(super) use counts::observe;\n')
    if not harvest:
        ffi=lower/'wc_ffi'
        ffi.mkdir(exist_ok=True)
        (ffi/'Cargo.toml').write_text('[package]\nname="wc-ffi"\nversion="0.1.0"\nedition="2021"\n[lib]\npath="content.rs"\n')
        (ffi/'build.rs').write_text('''fn main() {
    println!("cargo:rustc-link-search=native={}", std::env::var("WC_LIB").unwrap());
    println!("cargo:rustc-link-lib=static=content");
}
''')
        bindings=(work/'abi/content.rs').read_text()
        def traced(m):
            name=m[1]
            label='"'+name+'"'
            if name=='cl_warnings_content':
                label='&format!("op{}",op)'
            # Trace completed calls, then optionally discard the reply.
            # A poisoned reply can affect the caller only if it is consumed.
            bad='!out_ret' if 'Result<bool,' in m[0] else 'out_ret ^ 1'
            if name=='cl_warnings_content':bad='0'
            hook="""
    let label: &str = """+label+""";
    if let Ok(path)=std::env::var("WC_TRACE"){
        use std::io::Write;
        let mut f=std::fs::OpenOptions::new().append(true).create(true).open(path).unwrap();
        f.write_all(format!("{}\\n",label).as_bytes()).unwrap();
    }
    if std::env::var("WC_DROP").ok().as_deref()==Some(label) {
        eprintln!("discarded {label}");
        return Ok("""+bad+""");
    }
"""
            assert m[0].count('    Ok(out_ret)')==1,name
            return m[0].replace('    Ok(out_ret)',hook+'    Ok(out_ret)')
        bindings=re.sub(r'^pub fn (cl_warnings_\w+)\(.*?\n}',traced,bindings,flags=re.M|re.S)
        (ffi/'content.rs').write_text(bindings)
        with (lower/'Cargo.toml').open('a') as f:
            f.write('\n[dependencies.wc-ffi]\npath="wc_ffi"\n')
        lock=lower.parents[1]/'Cargo.lock'
        raw=lock.read_text()
        i=raw.index('dependencies = [',raw.index('name = "contract-lower"'))+len('dependencies = [')
        lock.write_text(raw[:i]+'\n "wc-ffi",'+raw[i:]+'\n[[package]]\nname = "wc-ffi"\nversion = "0.1.0"\n')
    main=src/'warnings.rs'
    end='    crate::error::distinct_errors(crate::theme::shown_errors(cx, out), usize::MAX)'
    assert main.read_text().count(end)==1
    main.write_text(main.read_text().replace(end,'    let result='+end.strip()+'; wc_observe(0,&result); result')
                    +(here/'observations.inc').read_text())
    fixtures=(here/'fixtures.rs').read_text()
    if not harvest:
        # This one harvest-only case uses BTreeMap's RangeTo and insert.
        fixtures=fixtures[:fixtures.index('#[test]\nfn style_cases')]+fixtures[fixtures.index('#[test]\nfn dialog_and_branch_edges'):]
    (warnings/'wc_fixtures.rs').write_text(fixtures+(here/'count_cases.inc').read_text()+(here/'boundaries.inc').read_text())
    with main.open('a') as f:
        f.write('\nmod wc;\n#[cfg(test)] mod wc_fixtures;\n')
        if not harvest:
            helpers=fixtures.split('#[test]')[0]
            (warnings/'wc_reach.rs').write_text(helpers+(here/'reach.inc').read_text())
            f.write('#[cfg(test)] mod wc_reach;\n')
    for module in sorted({r[0] for r in entries}):
        path=warnings/(module+'.rs')
        original=path.read_text()
        functions=[]
        for mod,name,op,tree,args,mode in entries:
            if mod!=module: continue
            start=re.search(r'pub\(\w+\) fn '+name+r'\b',original).start()
            signature=original[start:original.index('{',start)+1]
            original=original.replace('fn '+name+'(', 'fn original_'+name+'(',1)
            call=f'original_{name}({args})'
            if harvest:
                if mode=='+':
                    body=f'let offset=out.len(); {call}; capture({tree},{op},&out[offset..]);'
                elif mode=='?':
                    body=f'let r={call}; capture({tree},{op},r.as_slice()); r'
                else:
                    body=f'let r={call}; capture({tree},{op},&r); r'
            else:
                e=f'evaluate({tree},{op})'
                body={'+':f'out.extend({e});','*':e,'?':e+'.into_iter().next()'}[mode]
            if mode=='+':
                body=f'let start=out.len(); {body} super::wc_observe({op},&out[start..]);'
            else:
                rows='r.as_slice()' if mode=='?' else '&r'
                body=f'let r={{ {body} }}; super::wc_observe({op},{rows}); r'
            functions.append(signature+'\n    '+body+'\n}\n')
        if not harvest:
            original='use contract_syntax::{Node,Expr,Span,Attr};\nuse contract_types::Checked;\nuse crate::LowerError;\n'
        if module=='counts' and harvest:
            assert 'use contract_types::{infer, Checked' in original
            original=original.replace('use contract_types::{infer, Checked',
                'use super::wc::observe as infer;\nuse contract_types::{Checked')
        if module=='miswiring':
            if harvest:
                original=original.replace('fn names_may_match(', 'fn original_names_may_match(')+"""
pub(super) fn names_may_match(a:&Expr,b:&Expr)->bool{
    let r=original_names_may_match(a,b);
    let mut tree=Tree::pair(a,b);
    tree.classify();
    super::wc::save(20,&tree.data,&[r as u8]);
    r
}
"""
            else:
                original+="""
pub(super) fn names_may_match(a:&Expr,b:&Expr)->bool{
    match super::wc::api::cl_warnings_names_may_match(&Tree::pair(a,b).data).unwrap(){
        0=>false,1=>true,status=>panic!("invalid names {status}")
    }
}
"""
        if module=='sounds'  and not harvest:
            rust=path.read_text()
            original+='#[cfg(test)]\n'+rust[rust.index('#[derive(Debug, PartialEq)]'):rust.index('pub(super) fn undeclared')]
            original+=(adapter/'fits.inc').read_text()+rust[rust.index('#[cfg(test)]'):]
        if module=='roles':
            if harvest:
                original=original.replace('fn applied(', 'fn original_applied(')+"""
pub(super) fn applied(written:&str)->Option<&'static str>{
    let r=original_applied(written);
    super::wc::save(15,written.as_bytes(),r.unwrap_or("").as_bytes());
    r
}
"""
                original=original.replace("    ids: BTreeSet<","    wc_view:&'a [Node],\n    ids: BTreeSet<").replace("        ids: BTreeSet::","        wc_view:&checked.expanded.root.view,\n        ids: BTreeSet::")
            else:
                original+=(adapter/'roles.inc').read_text()
        path.write_text(original+'\nuse super::wc::{Tree,'+('capture' if harvest else 'evaluate')+'};\n'+''.join(functions))
    path=warnings/'contrast.rs'
    if harvest:
        path.write_text(path.read_text().replace('pub(super) fn ','fn original_')+(here/'contrast.inc').read_text())
    else:
        shutil.copyfile(adapter/'contrast.inc',path)
    if not harvest:
        path=warnings/'text_styles.rs'
        rust=path.read_text()
        path.write_text('use contract_syntax::{Attr,Span};\n'+rust[rust.index('#[derive'):]+(adapter/'styles.inc').read_text())
