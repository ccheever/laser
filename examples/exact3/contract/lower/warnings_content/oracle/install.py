from pathlib import Path
import shutil, re

here=Path(__file__).resolve().parent
adapter=here/'adapter'
# Original signatures are shared between the observation and replacement runs.
# mode + appends, * returns a vector, ? returns one optional diagnostic.
entries=[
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
    shared,body=(adapter/'mod.rs').read_text().split('// HARVEST')
    capture,run=body.split('// ADAPTER')
    (root/'mod.rs').write_text(shared+(capture if harvest else run))
    table=(here.parent/'roles.lsrk').read_text().split('"')[1]
    with (root/'mod.rs').open('a') as f:
        f.write('pub(super) const ARIA:&str="'+table+'";\n')
    if not harvest:
        shutil.copyfile(work/'abi/content.rs',root/'api.rs')
        with (lower/'build.rs').open('a') as f:
            f.write('\n')
        build=lower/'build.rs'
        assert 'fn main() {' in build.read_text()
        build.write_text(build.read_text().replace('fn main() {','''fn main() {
    println!("cargo:rustc-link-search=native={}",std::env::var("WC_LIB").unwrap());
    println!("cargo:rustc-link-lib=static=content");'''))
    with (src/'warnings.rs').open('a') as f:
        f.write('\nmod wc;\n')
        if harvest:
            shutil.copyfile(here/'fixtures.rs',warnings/'wc_fixtures.rs')
            f.write('#[cfg(test)] mod wc_fixtures;\n')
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
            functions.append(signature+'\n    '+body+'\n}\n')
        if not harvest:
            original='use contract_syntax::{Node,Expr,Span,Attr};\nuse contract_types::Checked;\nuse crate::LowerError;\n'
        if module=='sounds' and not harvest:
            rust=path.read_text()
            original+='#[cfg(test)]\n'+rust[rust.index('#[derive(Debug, PartialEq)]'):rust.index('pub(super) fn undeclared')]
            original+=(adapter/'fits.inc').read_text()+rust[rust.index('#[cfg(test)]'):]
        if module=='roles':
            if harvest:
                original=original.replace("    ids: BTreeSet<","    wc_view:&'a [Node],\n    ids: BTreeSet<").replace("        ids: BTreeSet::","        wc_view:&checked.expanded.root.view,\n        ids: BTreeSet::")
            else:
                original+=(adapter/'roles.inc').read_text()
        path.write_text(original+'\nuse super::wc::{Tree,'+('capture' if harvest else 'evaluate')+'};\n'+''.join(functions))
