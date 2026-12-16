"""Stage a fresh Cargo workspace and replace only the named production bodies."""
from pathlib import Path
import hashlib, os, shutil, subprocess, sys
here=Path(__file__).resolve().parent
work=Path.cwd()
source=Path(os.environ['RUST_TREE'])/'contract/cli/src'
dest=work/'tree/contract/cli/src'

def replace(file, start, end, block):
    p=dest/file
    text=p.read_text()
    i=text.index(start)
    j=text.index(end,i) if end else len(text)
    p.write_text(text[:i]+block+'\n'+text[j:])

def install(modules):
    lines=[]
    args=['rustc','--edition=2024','--crate-name','cli_k','--crate-type','rlib','-O',
          'link.rs','-L','native=.','-o','libcli_k.rlib']
    for m in modules:
        lines.extend([f'#[path="abi/{m}.rs"] mod {m};',f'pub use {m}::ffi::{{'+
                      ','.join(exports(m))+'};'])
        args+=['-l','static='+m]
    (work/'link.rs').write_text('\n'.join(lines)+'\n')
    subprocess.run(args,check=True)
    from probes import probes
    probes(work,modules,args,(work/'link.rs').read_text())
    digest=hashlib.sha256((work/'libcli_k.rlib').read_bytes()).hexdigest()
    for p in [source/'snapshot.rs',*(source/'snapshot').glob('*.rs')]:
        target=dest/p.relative_to(source)
        assert target.read_bytes()==p.read_bytes()
    replace('snapshot.rs','/// Whether the snapshot driver admits a style','fn refusal(',
            (here/'admission.rs').read_text()+'\n// '+digest+'\n')
    replace('snapshot.rs','use std::{collections::HashSet, sync::OnceLock};','fn column(', 'use std::collections::HashSet;\n#[cfg(test)]')
    if 'gradient' in modules:
        replace('snapshot/values.rs','fn increasing(', 'fn gradient(',
                (here/'gradient.rs').read_text()+'''
fn increasing(g:&Gradient)->bool {
    let (units,bits)=snapshot_stops(g);
    cli_k::cli_snapshot_increasing(&units,&bits).unwrap()
}
''')
    if 'images' in modules:
        replace('snapshot.rs','pub(crate) fn local_image(', 'fn referenced_styles(',
                (here/'image.rs').read_text()+"""
pub(crate) fn local_image(e: &Expr) -> bool {
    let mut events=Vec::new();
    image_events(e,&mut events);
    cli_k::cli_snapshot_local_image(&events).unwrap()
}
""")
    if 'styles' in modules:
        replace('snapshot.rs','fn referenced_styles(',None,
                (here/'styles.rs').read_text()+(here/'resolve.rs').read_text())
        replace('snapshot.rs','styles: &HashSet<String>',') -> Result<(), Vec<CompileError>> {','styles: &[u8]')
        replace('snapshot.rs','    for s in file.styles.iter().filter(', '        attrs(&format!("style',"""
    for (s,flag) in file.styles.iter().zip(styles) {
        if *flag==0 {continue;}
""")
        replace('snapshot/entry.rs','    file.styles.retain(', '    // No handler',"""
    let mut flags=styles.into_iter();
    file.styles.retain(|_|flags.next().unwrap()!=0);
""")
    if 'source_rules' in modules:
        from source_rules import install as rules
        rules(here,dest,replace)
    if 'inline' in modules:
        replace('snapshot/inline.rs','use exact_kernel_style::{Display, NodeType, PropId};','use exact_plan::', 'use exact_kernel_style::{Display, PropId};')
        replace('snapshot/inline.rs','    for (width, height) in ', '        let fail =',"""
    let mut index=0;
    loop {
        let size=cli_k::cli_snapshot_proposal(index).unwrap();
        if size==0 {break;}
        index+=1;
        let width=f64::from(size>>16)/2.;
        let height=f64::from(size&65535)/2.;
""")
        replace('snapshot/inline.rs','        let (mut text,', '            return Err(fail(format!(',
                (here/'inline.rs').read_text())
    if 'refresh' in modules:
        replace('snapshot/refresh.rs','        match data.answer(', '    }\n    Ok(())',
                (here/'refresh.rs').read_text())
    if 'order' in modules:
        replace('snapshot/refresh.rs','            let mut remaining:', '            if reordered {',
                (here/'order.rs').read_text())
    if 'paragraph' in modules:
        replace('snapshot/paragraphs.rs','    errors.sort_by_key','    if errors.is_empty()',
                (here/'issues.rs').read_text())
        replace('snapshot/paragraphs.rs','fn live(', 'fn inline(',
                (here/'paragraph.rs').read_text()+"""
fn live(e:&Expr)->bool {
    let mut tape=Vec::new();
    snapshot_formats(e,&mut tape);
    cli_k::cli_snapshot_live(&tape).unwrap()
}
""")
    if 'placements' in modules:
        replace('snapshot/activities.rs','pub(super) fn placements(', 'fn state_type(',
                (here/'placements.rs').read_text()+(here/'install_slots.rs').read_text())
    if 'activity_schema' in modules:
        transport=(here.parents[2]/'agent/oracle/adapter/transport.rs').read_text()
        plan=transport[transport.index('use exact_plan::Plan;'):transport.index('pub fn pack(')]
        replace('snapshot/activities.rs','/// JSON Schema 2020-12','// serde_json and Foundation',
                'mod snapshot_transport {\n'+plan+'}\n'+(here/'schema.rs').read_text())
        replace('snapshot/activities.rs','use sha2::{Digest, Sha256};','use std::','')
    if 'payload' in modules:
        replace('snapshot/activities.rs','// serde_json and Foundation','fn typescript(',
                (here/'value.rs').read_text()+(here/'payload.rs').read_text())
    if 'declarations' in modules:
        replace('snapshot/activities.rs','fn typescript(', 'pub(super) fn write(',
                (here/'declarations.rs').read_text())
        replace('snapshot/activities.rs','        let ts = format!(', '        registry.push(', '''
        let ts=snapshot_typescript(&entry.plan,kind,&digest);
        std::fs::write(dir.join(format!("{kind}.d.ts")),ts).map_err(|e|e.to_string())?;
''')
    if 'named' in modules:
        replace('snapshot/entry.rs','    let mut reached =','    let routes =',"""
    let (text,ends,tags)=snapshot_names(&file,&root.name);
    let mut kept=vec![0;file.components.len()];
    let mut scratch=vec![0;ends.len()+2*(ends.len()-1-file.components.len())];
    assert!(cli_k::cli_snapshot_named_components(&text,&ends,&tags,&mut scratch,&mut kept).unwrap());
    let mut flags=kept.into_iter();
    file.components.retain(|_|flags.next().unwrap()!=0);
""")
        with (dest/'snapshot/entry.rs').open('a') as f:
            f.write((here/'entry.rs').read_text())
    if 'tree' in modules:
        visit=(here/'tree.rs').read_text()
        replace('snapshot/paragraphs.rs','fn count(', 'fn children(',visit+"""
fn count(nodes: &[Node]) -> usize {
    let mut events=Vec::new();
    snapshot_events(nodes,&mut events);
    let counts=cli_k::cli_snapshot_tree(&events).unwrap();
    assert!(counts<65536);
    (counts&255) as usize
}
""")
        replace('snapshot/values.rs','fn links(',None,visit+"""
fn links(nodes: &[Node]) -> usize {
    let mut events=Vec::new();
    snapshot_events(nodes,&mut events);
    let counts=cli_k::cli_snapshot_tree(&events).unwrap();
    assert!(counts<65536);
    (counts>>8) as usize
}
""")
    for p in (source/'snapshot').glob('*tests.rs'):
        assert p.read_bytes()==(dest/'snapshot'/p.name).read_bytes()

def exports(module):
    import re
    return re.findall(r'@export_abi\npub fn (cli_\w+)\(', (work/(module+'.lsrk')).read_text())

if __name__=='__main__':
    install(sys.argv[1:])
