"""Move publication into the shared map without touching the reference or tests."""
from pathlib import Path

adapter=Path(__file__).resolve().parent

def section(s,start,end,body):
    a=s.index(start)
    b=s.index(end,a)
    return s[:a]+body+s[b:]

def install(files,tree):
    shared=adapter.parents[2]/'shared/adapter/file_map.rs'
    link=tree/'web/src/tx_file_map.rs'
    if link.is_symlink() and link.resolve()!=shared.resolve():link.unlink()
    if not link.exists():link.symlink_to(shared)
    assert link.resolve()==shared.resolve()
    files['tx_patch']+='\n'+(adapter/'files.rs').read_text()

    # The public entry still accepts the original map for its Rust callers.
    # The split has already converted its map and passes the flat loan.
    wake=files['tx_wake']
    a=wake.index('pub(crate) fn maybe_defer_boot(')
    b=wake.index('{',a)+1
    sig=wake[a:b].replace('maybe_defer_boot(', 'maybe_defer_boot_flat(').replace(
        'files: &mut BTreeMap<String, Vec<u8>>','flat: &mut Vec<u8>')
    files['tx_wake']=wake[:b]+'''
    crate::tx_patch::with_tx_files(files,|flat|maybe_defer_boot_flat(
        plan,defer_nav,doc,patched,integrity,flat))
}

'''+sig+wake[b:]

    region=files['region_tx']
    region=section(region,'    let defer_nav = tx_docs.iter().all(', '    let mut names=Vec::new();','''
    crate::tx_patch::with_tx_files(files,|tx_files|{
    let mut paths=Vec::new();
    let mut ends=Vec::new();
    for doc in tx_docs{
        paths.extend_from_slice(doc.file.as_bytes());
        ends.push(u32::try_from(paths.len()).unwrap());
    }
    let defer_nav=match transaction_k::web_transaction_files_nav(tx_files,&paths,&ends).unwrap(){
        0=>false,1=>true,code=>panic!("invalid file list {code}")
    };
''')
    region=section(region,'    let nav_path = if let Some(nav_src)', '    let mut entries = BTreeMap::new();',
                   (adapter/'modules.rs').read_text())
    region=section(region,'        let html_bytes = files.get(&doc.file)', '        let doc_has_keep',
                   '        let html_owned=crate::tx_patch::file_read(tx_files,&doc.file)?;\n        let html=html_owned.as_str();\n')
    region=region.replace('maybe_defer_boot(plan, defer_nav, doc, &patched, &integrity, files)',
                          'maybe_defer_boot_flat(plan, defer_nav, doc, &patched, &integrity, tx_files)')
    region=section(region,'        let final_html = if !integrity.is_empty()', '        outcome.scripted.push',
                   (adapter/'publish.rs').read_text())
    region=region.replace('    Ok(outcome)\n}', '    Ok(outcome)\n    })\n}')
    files['region_tx']=region
