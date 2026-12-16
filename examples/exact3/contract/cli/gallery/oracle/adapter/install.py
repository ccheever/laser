"""Install hand-written boundary shims only on the scratch copy."""
from pathlib import Path
import shutil
import re
import subprocess

here=Path(__file__).resolve().parent


def replace(src, name, body):
    signature=re.search(r'(?m)^(?:pub(?:\(super\))? )?fn '+name+r'\b',src)
    assert signature,name
    end=src.index('\n}',signature.start())+2
    return src[:signature.start()]+body+src[end:]


def install(src,work):
    # Use the provider's complete text dispatcher. The host retains
    # real syntax, analysis and plan objects across K stage transitions.
    provider=here.parents[2]/'driver/oracle/adapter/compile.rs'
    text_driver=provider.read_text().split('pub(super) fn path(',1)[0]
    text_driver=text_driver.replace('use cli_k as k;', 'use cli_k::visual_driver as k;')
    trace='''    if log.is_empty() {
        if let Some(path)=std::env::var_os("CLI_GALLERY_DRIVER_TRACE") {
            use std::io::Write;
            let thread=std::thread::current();
            let row=format!("{}\\n",thread.name().unwrap_or("unnamed"));
            std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap()
                .write_all(row.as_bytes()).unwrap();
        }
    }
'''
    text_driver=text_driver.replace('    assert_eq!(stage, dst[0]);',trace+'    assert_eq!(stage, dst[0]);')
    (src/'gallery_driver.rs').write_text(text_driver)
    lib=src/'lib.rs'
    lib.write_text(replace(lib.read_text(),'compile','''pub fn compile(src: &str) -> Result<Plan, CompileError> {
    gallery_driver::text(src,None,None).0
}''')+'\nmod gallery_driver;\n')
    gallery=src/'gallery.rs'
    text=replace(gallery.read_text(),'cells','pub use gallery_cells::cells;')
    cells=(here/'cells.rs').read_text().split('mod cell_abi;')[1]
    (src/'gallery_cells.rs').write_text('use cli_k::catalog as cell_abi;'+cells)
    start=text.index('            let all = cells(&p.variants);')
    end=text.index('                component: p.local.clone(),',start)
    text=text[:start]+"""            let (all, varied) = gallery_cells::catalog(&p.variants);
            all.into_iter().zip(varied).map(move |(values,index)| Cell {
                varied: values.get(index as usize).cloned(),
"""+text[end:]
    abi=src/'abi'
    abi.mkdir(exist_ok=True)
    modules=['visual_driver','catalog','inert','handler','actions','bindings','previews']
    preview=src/'previews.rs'
    options=(here/'preview_options.rs').read_text()
    body=replace(preview.read_text(),'parse_preview_options',options)
    body=body.replace('p.name.contains(f)','kpreview::cli_preview_match(p.name.as_bytes(),f.as_bytes()).unwrap()')
    modules.extend(['options','inspection'])
    start=body.index('    let (a11y_tree, a11y_diags) = inspect_a11y')
    end=body.index('    let status =',start)
    body=body[:start]+"""    let (a11y_tree, a11y_diags, overflows) =
        inspect_preview(&runner, &ids, p.span, opts.width);
    diags.extend(a11y_diags);
"""+body[end:]
    body=body[:body.index('fn read_text_runs')]+'use cli_k::inspection as kview;\n'+(here/'inspection.rs').read_text()
    body=body.replace('use exact_kernel_style::style_tree::{StyleNodeRef, StyleTree};','')
    preview.write_text(body+'\nuse cli_k::{previews as kpreview,options as koptions};\n')
    shutil.copyfile(here/'inert.rs',src/'gallery/inert.rs')
    shutil.copyfile(here/'tree.rs',abi/'tree.rs')
    (abi/'mod.rs').write_text('pub use cli_k::{inert,actions,bindings,handler};\npub mod tree;\n')
    for name in ('literal','unique','line_of'):
        text=replace(text,name,'')
    start=text.index('    let fields: Vec<&[u8]> = listed.stdout')
    end=text.index('\n}',start)
    text=text[:start]+'    Some(cli_k::gallery::cli_gallery_ignored(&listed.stdout).unwrap())'+text[end:]
    text+='\n'+(here/'gallery.rs').read_text()
    modules.extend(['gallery','generate','placement'])
    text=replace(text,'relative','')
    text+='\nuse cli_k::{placement as place,catalog as path_keys};\n'+(here/'placement.rs').read_text()
    start=text.index('    if root.starts_with(&canon)')
    end=text.index('    // And git ignores',start)
    original=text[start:end]
    ancestor=original.split('    if root.starts_with(&canon) {',1)[1].split('\n    }',1)[0]
    cache=original.split('    if !cache {',1)[1].split('\n    }',1)[0]
    text=text[:start]+'''    let repository = canon.ancestors().find(|d| d.join(".git").exists());
    match placement_code(&root,&canon,repository) {
        0=>{},
        1=>{'''+ancestor+'''
        },
        2=>{'''+cache+'''
        },
        _=>unreachable!("invalid repository depth"),
    }
'''+text[end:]
    guard='if meta.file_type().is_symlink() || !ours {'
    assert text.count(guard)==1
    text=text.replace(guard,'if !place::cli_gallery_overwrite(ours,meta.file_type().is_symlink()).unwrap() {')
    start=text.index('    for _ in 0..=cells.len() + 1 {')
    end=text.index('\n}',start)
    text=text[:start]+(here/'generate.in').read_text()+text[end:]
    start=text.index('        if let Some((_, shape)) = s.uses')
    end=text.index('            for c in cells',start)
    text=text[:start]+'''        let uses:Vec<_>=s.uses.iter().map(|u|u.0).collect();
        let ranges:Vec<_>=s.lines.iter().flat_map(|&(i,a,b)|[u32::try_from(i).unwrap(),a,b]).collect();
        let target=cli_k::generate::cli_gallery_attribution(here,e.span.line,&uses,&ranges).unwrap();
        let index=(target as u32) as usize;
        if target>>32==1 {
            let shape=&s.uses[index].1;
'''+text[end:]
    start=text.index('        match s\n            .lines')
    end=text.index('                if c.refused',start)
    text=text[:start]+'''        match target>>32 {
            2 => {
                let c = &mut cells[index];
'''+text[end:]
    text=text.replace('None => unplaced = true','_ => unplaced = true')
    gallery.write_text(text+'\n#[path="gallery_cells.rs"] mod gallery_cells;\n#[path="abi/mod.rs"] mod bridge;\n')
    bridge=work/'link.rs'
    bridge.write_text(''.join(f'#[path="abi/{m}.rs"] pub mod {m};\n' for m in modules))
    subprocess.run(['rustc','--edition=2024','--crate-name','cli_k','--crate-type','rlib',
                    '-O','link.rs','-Lnative=.',*['-lstatic='+m for m in modules],
                    '-o','libcli_k.rlib'],cwd=work,check=True)
