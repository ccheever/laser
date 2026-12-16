"""Replace only the bodies under test in a disposable lower package."""
from pathlib import Path
import re, os
here=Path(__file__).resolve().parent

def patch(path,example):
    source=path.read_text()
    for replacement in re.split(r'\n\n(?=(?:pub[^ ]* )?fn )',(here/example).read_text().strip()):
        name=re.search(r'fn (\w+)\(',replacement)[1]
        pattern=r'^(?:pub[^ ]* )?fn '+name+r'\(.*?^}'
        source,hits=re.subn(pattern,lambda _:replacement,source,flags=re.M|re.S)
        assert hits==1,(name,hits)
    path.write_text(source)

def install(lower,work):
    src=lower/'src'
    patch(src/'theme/packages.rs','packages.rs')
    package=src/'theme/packages.rs'
    original=package.read_text()
    a=original.index('    let own: Vec<String>')
    b=original.index('    for (k, source)',a)
    original=original[:a]+'''    let pack=|dst:&mut Vec<u8>,kind:u8,s:&str|{
        dst.push(kind);
        dst.extend(u32::try_from(s.len()).unwrap().to_le_bytes());
        dst.extend(s.as_bytes());
    };
    let mut app=Vec::new();
    for t in &merged.tokens {pack(&mut app,4,&t.name.value);}
    for t in &merged.icons {pack(&mut app,5,&t.name.value);}
'''+original[b:]
    a=original.index('        if k as u32 >=')
    b=original.index('    }\n    (Some(merged)',a)
    original=original[:a].replace('        let ns = namespace(package);','')+(here/'merge.inc').read_text()+original[b:]
    original=original.replace('BASE.contains(&word)','crate::ffi::cl_theme_packages_base(word.as_bytes()).unwrap()')
    from . import references
    package.write_text(references.apply(original))
    patch(src/'theme/scan.rs','scan.rs')
    scan=src/'theme/scan.rs'
    original=scan.read_text()+'\n'+(here/'literals.inc').read_text()
    a=original.index("fn expressions<'t>")
    b=original.index('/// Whether `word` is a dotted',a)
    original=original[:a]+(here/'expressions.inc').read_text()+original[b:]
    old='''        let mut seen = std::collections::HashSet::new();
        literals.retain(|(text, _, strict)| seen.insert((text.clone(), *strict)));'''
    assert original.count(old)==2
    original=original.replace(old, '        let literals=design_unique(literals);')
    a=original.index('        let declared: Vec<&str> = design',original.index('pub(crate) fn bind(&self'))
    b=original.index('        said\n',a)
    original=original[:a]+(here/'select.inc').read_text()+original[b:]
    assert original.count('Node::walk(')==3
    original=original.replace('Node::walk(nodes)', 'design_walk(nodes,true)').replace(
        'Node::walk(&root.view)','design_walk(&root.view,false)').replace(
        'Node::walk(std::slice::from_ref(node))','design_walk(std::slice::from_ref(node),false)')
    original=original.replace('crate::class::rows(', 'design_class(')
    a=original.index('                let aliases = words(&text)')
    b=original.index('                uses_left.words.extend(aliases)',a)
    original=original[:a]+"""                let aliases=super::design_packet::role_rows(0,&words(&text).collect::<Vec<_>>())
                    .into_iter().map(|(_,name)|name);
"""+original[b:]
    a=original.index('                roles: uses_left')
    b=original.index('                ..uses_left',a)
    original=original[:a]+"""                roles: super::design_packet::role_rows(1,&uses_left.words.iter().map(String::as_str).collect::<Vec<_>>())
                    .into_iter().map(|(_,name)|name).collect(),
"""+original[b:]
    original=original.replace('use super::role_named;', '')
    a=original.index('fn has_class_family(')
    a=original.rindex('///',0,a)
    b=original.index('/// Whether lowering',a)
    original=original[:a]+original[b:]
    a=original.index('                    let within = match a.iter().any')
    b=original.index("                    // An element's own rows",a)
    original=original[:a]+'''                    let (snapshot,extend)=design_fonts(file,a,!children.is_empty(),declared);
                    let within=if extend {
                        let mut frames=within.as_deref().cloned().unwrap_or_default();
                        frames.push(snapshot.as_ref().unwrap().clone());
                        Some(std::sync::Arc::new(frames))
                    } else {within};
'''+original[b:]
    original=original.replace('                    let mut fonts = None;', '')
    for _ in range(2):
        a=original.index('                        let fonts = match super::rows::font_row')
        b=original.index('                        };',a)+len('                        };')
        original=original[:a]+'''                        let Some(fonts)=design_row_font(&r.name,&snapshot) else {continue;};'''+original[b:]
    with (src/'theme/rows.rs').open('a') as f:
        f.write((here/'row_loan.inc').read_text()+(here/'declared.inc').read_text())
    lend_frames_and_profiles(lower,work)
    with (src/'theme/rows.rs').open('a') as f:
        f.write((here/'scope.inc').read_text())
    assert original.count('super::rows::typed(')==5
    original=original.replace('super::rows::typed(', 'super::rows::design_typed(')
    original+=(here/'scan_fonts.inc').read_text()
    scan.write_text(original+'\n'+(here.parent/'forest.rs').read_text()+(here/'forest.inc').read_text())
    patch(src/'theme/retained.rs','retained.rs')
    (src/'theme/design_doc.rs').write_text((here.parent/'document.rs').read_text()+(here/'document.inc').read_text())
    with (src/'theme.rs').open('a') as f: f.write('\nmod design_doc;\n')
    patch(src/'theme.rs','theme.rs')
    theme=src/'theme.rs'
    original=theme.read_text()
    a=original.index('    cx.measures = folding')
    b=original.index('    let inherited = folding',a)
    original=original[:a]+(here/'lint.inc').read_text()+original[b:]
    a=original.index('    match v {',original.index("fn leaves<'e>"))
    b=original.index('/// Whether every string',a)
    theme.write_text(original[:a]+(here/'leaves.inc').read_text()+original[b:])
    patch(src/'theme/bind.rs','bind.rs')
    scheme=src/'theme/scheme.rs'
    original=scheme.read_text().split('    // A token fixed,')[0]
    scheme.write_text(original.replace('use std::collections::{HashMap, HashSet};','')+(here/'scheme.inc').read_text())
    import shutil
    shutil.copyfile(here/'projection.rs',src/'theme/design_packet.rs')
    with (src/'theme.rs').open('a') as f: f.write('\nmod design_packet;\n')
    from . import binder
    binder.install(src)
    from . import origins
    origins.install(src)
    shutil.copyfile(here/'scale.rs',src/'theme/design_scale.rs')
    with theme.open('a') as f:
        f.write('\nmod design_scale;\n')
    for path in (theme,src/'theme/bind.rs'):
        text=path.read_text()
        for op in ('declare','expanded','place','values'):
            text=text.replace('crate::scale::'+op+'(', 'crate::theme::design_scale::'+op+'(')
        if path.name=='bind.rs':
            a=text.index('        let refused = std::iter::once(&value)')
            b=text.index('        if let Some((id, message)) = refused',a)
            text=text[:a]+'''        let tuple=std::iter::once(&value).chain(&slices).cloned().collect::<Vec<_>>();
        let refused=super::design_scale::refusal(t.kind,&name,&tuple);
'''+text[b:]
        path.write_text(text)
    link(src,work,True)

def link(src,work,observe=False):
    bindings=(work/'abi/design.rs').read_text()
    def trace(match):
        assert 'laser_'+match[1]+'(' in match[2]
        # A zero kept count asks the fold caller to retry forever on
        # an invalid design. Use its terminal no-retry answer instead.
        skipped='u64::from(u32::MAX)' if match[1]=='cl_theme_fold' else 'Default::default()'
        # Binding slot zero is the actual successful result in the adapter.
        # Replace it with a different slot even after K filled the captures.
        if match[1]=='cl_theme_commit_scan': skipped='1'
        return match[0][:-len(match[2])]+f"""
    static SKIP: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if *SKIP.get_or_init(|| std::env::var("DESIGN_SKIP").as_deref()==Ok("{match[1]}")) {{
        let marker=std::env::var_os("DESIGN_BYPASS_MARKER").unwrap();
        std::fs::write(marker,b"{match[1]}").unwrap();
        return Ok({skipped});
    }}
{match[2]}
    static REPLACE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if *REPLACE.get_or_init(|| std::env::var("DESIGN_REPLACE").as_deref()==Ok("{match[1]}")) {{
        let marker=std::env::var_os("DESIGN_BYPASS_MARKER").unwrap();
        std::fs::write(marker,b"{match[1]}").unwrap();
        return Ok({skipped});
    }}
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {{
        if let Some(dir)=std::env::var_os("DESIGN_TRACE") {{
            let info = format!("{{}}\\n{{}}", std::env::current_exe().unwrap().display(), std::thread::current().name().unwrap_or(""));
            std::fs::write(std::path::Path::new(&dir).join("{match[1]}"), info).unwrap();
        }}
    }});
"""
    if observe: bindings=re.sub(r'pub fn (cl_\w+)\([^\n]*\{([\s\S]*?LaserError::from_status\(st\)\?;)',trace,bindings)
    import subprocess
    (work/'observed.rs').write_text(bindings)
    subprocess.run(['rustc','--crate-type=rlib','--crate-name','design_ffi','--edition=2021','-O',
                    'observed.rs','-L','.','-lstatic=design','-o','libdesign_ffi.rlib'],cwd=work,check=True)
    with (src/'lib.rs').open('a') as f:
        f.write('\nuse design_ffi::ffi;\n')
    os.environ.update(DESIGN_LIB=str(work),RUSTC_WRAPPER=str(here/'wrapper.py'),
        CARGO_ENCODED_RUSTDOCFLAGS='\x1f'.join(['-L',f'dependency={work}','--extern',f'design_ffi={work}/libdesign_ffi.rlib']))

def lend_frames_and_profiles(lower,work):
    # The checked Scope keeps its frames private. Expose only a read
    # iterator on a fresh copy of this one file in the disposable tree.
    loan=lower.parent/'types/src/lib.rs'
    assert loan.is_symlink() and loan.is_relative_to(work/'overlay')
    original_types=loan.read_text()
    loan.unlink()
    loan.write_text(original_types+(here/'frame_loan.inc').read_text())
    profiles=lower.parents[1]/'kernel/style/src/style/profiled.rs'
    assert profiles.is_symlink() and profiles.is_relative_to(work/'overlay')
    data=profiles.read_text()
    profiles.unlink()
    profiles.write_text(data+(here/'profile_loan.inc').read_text())
