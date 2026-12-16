from pathlib import Path
import json
import re
import shutil


def prepare(rust,work,repo):
    (work/'bridge').mkdir(exist_ok=True)
    shutil.copyfile(work/'abi/bindings.rs',work/'bridge/bindings.rs')
    shutil.copyfile(work/'abi/actions.rs',work/'bridge/actions.rs')
    shutil.copyfile(repo/'oracle/adapter/inert.rs',work/'adapted.rs')
    src=rust/'contract/cli'
    test=(src/'tests/it/gallery.rs').read_text()
    names=['LIB','CARD','HANDLED','BOUNDARIES','PICS','STYLED','PATHS',
           'BADGES','ENUM_BADGES','NE_BADGES']
    fixtures=[]
    for name in names:
        val=re.search(r'const '+name+r': &str = (r#".*?"#);',test,re.S)[1]
        fixtures.append('("'+name+'",'+val+')')
    fixtures.append('("edges",r#"'+(repo/"oracle/inert/boundaries.contract").read_text()+'"#)')
    (work/'fixtures.in').write_text('[\n'+',\n'.join(fixtures)+'\n]')
    s=(src/'src/gallery.rs').read_text()
    (work/'unique.in').write_text('fn unique('+s.split('fn unique(',1)[1].split('\n}',1)[0]+'\n}\n')
    stock=(src/'src/gallery/inert.rs').read_text()
    (work/'stock_inert.rs').write_text(stock+'''
pub fn oracle_handler(c:&Component,file:&File,name:&str)->Option<Signature> {
    handler(c,file,name)
}
''')
    terms=(repo/'vendor/types/roster.lsrk').read_text().split('CT_EV_TERMS: Slice[u8]=b"',1)[1].split('"',1)[0]
    (work/'names.txt').write_text(terms)
    shutil.copyfile(repo/'oracle/adapter/tree.rs',work/'tree.rs')
    shutil.copyfile(repo/'oracle/inert.rs',work/'inert_cases.rs')


def events(repo,work):
    for p in (repo/'vendor/base').glob('*.lsrk'):
        latest=max((repo/'../../../base/snapshot').glob('[0-9]*'))
        published=latest/p.name
        if not published.exists(): published=latest/'libm'/p.name
        assert p.read_bytes()==published.read_bytes()
        print(p.name,latest.name)
        shutil.copyfile(p,work/p.name)
    parts=['from "text.lsrk" import base_compare']
    for folder,name in [('algebra','support'),('events','roster'),('events','payload')]:
        p=repo/'vendor/types'/(name+'.lsrk')
        assert p.read_bytes()==(repo/'../../types'/folder/p.name).read_bytes()
        parts.append(p.read_text())
    parts.append((repo/'events.lsrk').read_text())
    (work/'events.lsrk').write_text('\n'.join(parts))

    roles=repo/'vendor/lower/roles.lsrk'
    assert roles.read_bytes()==(repo/'../../lower/assets/roles.lsrk').read_bytes()
    (work/'roles.lsrk').write_text((repo/'role_support.lsrk').read_text()+roles.read_text())


def preview(rust,work,repo):
    cli=rust/'contract/cli'
    src=(cli/'src/previews.rs').read_text()
    opts=src[src.index('#[derive(Debug, Clone)]'):src.index('impl PreviewOptions {')]
    opts+=src[src.index('fn parse_preview_options'):src.index('fn verify_one_preview')]
    (work/'options.in').write_text(opts.replace('crate::LINT_VIEWPORT','contract::LINT_VIEWPORT'))
    tests=(cli/'tests/vnext/llp1223_003.rs').read_text().split('// 2. Hostless-verified')[1]
    parts=[re.search('let '+name+r' = r#"(.*?)"#;',tests,re.S)[1]
           for name in ('card_src','valid_preview_addon','broken_previews_addon')]
    (work/'preview.contract').write_text(''.join(parts))
    shutil.copyfile(repo/'oracle/previews.rs',work/'preview_cases.rs')
    shutil.copyfile(repo/'oracle/adapter/preview_options.rs',work/'preview_options.rs')


def gallery(rust,work,repo):
    src=(rust/'contract/cli/src/gallery.rs').read_text()
    fns=[]
    for name in ('unique','line_of','literal'):
        fns.append('fn '+name+'('+src.split('fn '+name+'(',1)[1].split('\n}',1)[0]+'\n}')
    expression=src.split('    let fields: Vec<&[u8]> = listed.stdout',1)[1].split('\n}',1)[0]
    fns.append('fn ignored(data:&[u8])->Option<bool>{\n    let fields: Vec<&[u8]> = data'+expression+'\n}')
    (work/'gallery.in').write_text('\n'.join(fns))
    shutil.copyfile(repo/'oracle/gallery.rs',work/'gallery_cases.rs')


def inspection(rust,work,repo):
    src=(rust/'contract/cli/src/previews.rs').read_text()
    stock=src[src.index('fn preview_diag'):src.index('fn verify_one_preview')]
    stock+=src[src.index('fn read_text_runs'):]
    (work/'stock_view.in').write_text(stock)
    shutil.copyfile(repo/'oracle/inspection.rs',work/'view_cases.rs')
    shutil.copyfile(repo/'oracle/adapter/inspection.rs',work/'inspection_adapter.rs')


def generate(rust,work,repo):
    src=(rust/'contract/cli/src/gallery.rs').read_text()
    loop=src[src.index('    for _ in 0..=cells.len() + 1 {'):].split('\n}',1)[0]
    (work/'loop.in').write_text('{\n'+loop.replace('crate::compile_path_all','compile')+'\n}\n')
    shutil.copyfile(repo/'oracle/generate.rs',work/'generate_cases.rs')


def placement(rust,work,repo):
    src=(rust/'contract/cli/src/gallery.rs').read_text()
    relative=src[src.index('fn relative('):].split('\n}',1)[0]+'\n}'
    body=src[src.index('    if root.starts_with(&canon)'):src.index('    // And git ignores')]
    # Keep the cache and prefix decisions verbatim. The host supplies
    # a discovered ancestor instead of probing the real checkout.
    body=re.sub(r'    let repository = canon.ancestors\(\).*?;','',body)
    s=relative+'''
fn scope(root:&Path,canon:&Path,repository:Option<&Path>)->Result<(),String>{
    let out=canon;
    let root=root.to_owned();
'''+body+'    Ok(())\n}\n'
    (work/'stock_place.in').write_text(s)
    shutil.copyfile(repo/'oracle/placement.rs',work/'place_cases.rs')
    shutil.copyfile(repo/'oracle/adapter/placement.rs',work/'placement_adapter.rs')
