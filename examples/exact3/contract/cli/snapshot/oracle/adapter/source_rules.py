"""Local rules for missing imports and manifest providers in the scratch copy."""
def install(here,dest,replace):
    widgets='manifest/widgets.rs'
    activities='manifest/activities.rs'
    replace(widgets,'use exact_plan::entry_identifier;', 'impl Manifest {', '''
fn entry_identifier(s:&str)->bool { cli_k::cli_snapshot_identifier(s.as_bytes()).unwrap() }
''')
    replace(widgets,'fn swift_label(', 'fn configuration(','''
fn swift_label(value:&Value)->Option<String> {
    value.as_str().filter(|s|cli_k::cli_snapshot_label(s.as_bytes()).unwrap()).map(str::to_owned)
}
''')
    replace(widgets,'                if !watch_families.is_empty() && configuration.as_ref()', '                    return Err(format!("{at}.configuration allows', '''
                let sizes:Vec<_>=configuration.iter().flat_map(|c|c.parameters.iter())
                    .map(|p|p.values.len() as u64).collect();
                if !cli_k::cli_snapshot_recommendations(!watch_families.is_empty(),&sizes).unwrap() {
''')
    replace(activities,'                .filter(|s| !s.trim()', '                .map(str::to_owned).ok_or_else', '''
                .filter(|s| cli_k::cli_snapshot_label(s.as_bytes()).unwrap())
''')
    def substitute(file,old,new):
        p=dest/file
        s=p.read_text()
        assert s.count(old)==1,(file,old)
        p.write_text(s.replace(old,new))
    substitute(activities,'exact_plan::entry_identifier(v)','cli_k::cli_snapshot_identifier(v.as_bytes()).unwrap()')
    for f in ['snapshot/activities.rs','snapshot/entry.rs']:
        substitute(f,'crate::sources::standalone_members(&file)?;', 'super::snapshot_members(&file)?;')
    with (dest/'snapshot.rs').open('a') as f:
        f.write('\n'+(here/'members.rs').read_text())
