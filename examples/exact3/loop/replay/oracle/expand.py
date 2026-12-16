"""Replace only selected definitions in the disposable crate."""
from pathlib import Path


def apply(src,replace):
    base=Path('oracle/adapter')
    catalog=Path('../units/oracle/report_data.rs').read_text()
    with (src.parent/'units.rs').open('a') as f:
        f.write('\n'+catalog.replace('fn lo_report_catalog(', 'pub(crate) fn lo_report_catalog(').replace('super::Platform','Platform').replace('super::copy_signature','copy_signature'))
    layout=src/'layout.rs'
    replace(layout,'pub(super) fn jobs_with_timings(', 'pub(super) fn compilation_job(',
            (base/'jobs.rs').read_text()+(base/'layout.rs').read_text())
    replace(layout,'pub(super) fn compilation_job(', 'pub(super) struct Dispatch',
            (base/'selection.rs').read_text())
    replace(layout,'        let mut names = std::collections::HashSet::new();','        let targets =',
            '        let mut names = Vec::new();')
    replace(layout,'                        assert!(', '                        name\n',
            '                        names.push(name.clone());')
    replace(layout,'        Self { jobs, early, targets, limits, recorded, label: STORAGE_NAME.into() }',
            '    }\n\n    /// The early target',
            '        check_directories(&names);\n        Self { jobs, early, targets, limits, recorded, label: STORAGE_NAME.into() }')
    replace(layout,'                let declared =','                        let name = row_directory',
            '''                let f=flags(unit,check,job).0;
                let choice=super::abi::lo_replay_layout(f).unwrap()>>5;
                if choice==2 {
                    return Some(artifacts::workspace_directory(unit.unwrap().workspaces.check.as_deref().unwrap()));
                }
                None.or_else(|| {
                    (choice==1).then(|| {''')
    replace(layout,'            let early = early_row(', '                job.exclusive.push(',
            '''            let f=flags(unit_for(units,command), &command.command, job).0;
            let choice=super::abi::lo_replay_layout(f).unwrap();
            let early=choice&4!=0;
            if choice&8!=0 {''')
    replace(layout,'    /// The early target directories', '\n}\n\n/// An early row',
            (base/'retained.rs').read_text())
    replay=src/'replay.rs'
    replace(replay,'pub(super) fn estimate(', 'use super::schedule::Job;', (base/'estimate.rs').read_text())
    replace(replay,'impl Projection {','    pub(super) fn shared_writers(', (base/'projection.rs').read_text())
    replace(replay,'    pub(super) fn shared_writers(', '    pub(super) fn overrun(',
            '''    pub(super) fn shared_writers(&self)->impl Iterator<Item=&schedule::Job>{
        self.writers.iter().map(|i| &self.jobs[*i as usize])
    }''')
    text=replay.read_text().replace('pub(super) struct Projection {','pub(super) struct Projection {\n    writers: Vec<u32>,')
    replay.write_text(text[:text.index('        let mut peak =')]+(base/'overrun.rs').read_text())
    timings=src/'timings.rs'
    replace(timings,'type Identity =','pub(super) fn identity', (base/'timings.rs').read_text())
    t=timings.read_text()
    timings.write_text(t[:t.index('    pub(super) fn parse_at(')]+(base/'parse.rs').read_text())
    replace(layout,'pub(super) fn row_directory(', '#[cfg(test)]\npub(super) fn jobs_for',
            (base/'targets.rs').read_text())
    replace(layout,'    crate::tree::digest([EARLY_TARGET', '\n}',
            '''    let mut bytes=[0;64];
    assert!(super::abi::lo_replay_early_target(slot as u64,&mut bytes).unwrap());
    String::from_utf8(bytes.to_vec()).unwrap()''')
    replace(timings,'    (command, unit.and_then(', '\n}', '''    let build=unit.and_then(|u|u.build_prepare.as_deref());
    let tool=unit.and_then(|u|u.tool_build.as_deref());
    let index=super::abi::lo_replay_identity(build.is_some(),tool.is_some()).unwrap();
    (command,[None,build,tool][index as usize])''')
    for name,bit in [('unit_file',2),('is_data',1),('changes_replay_input',4)]:
        start='fn '+name+'(path: &str) -> bool {'
        replace(timings,start,'\n}',start+'\n    super::abi::lo_replay_paths(path.as_bytes()).unwrap() & '+str(bit)+' != 0')
    replace(timings,'pub(crate) fn appended(', '/// The hosts whose hourly',
            (base/'conflicts.rs').read_text())
    for path in [layout,replay]:
        t=path.read_text().replace('artifacts, shared_preparation, timings, unit_for, Command, Limits, Platform,','artifacts, timings, unit_for, Command, Limits,')
        t=t.replace('artifact_key, compilation_job, jobs_with_timings, product_phase,','compilation_job, jobs_with_timings,')
        path.write_text(t.replace('.map(|((command, job), &early)|', '.map(|((command, job), _)|'))
    replace(timings,'    pub(crate) fn read(self,','    #[cfg(test)]\n    pub(crate) fn checkout',
            (base/'locations.rs').read_text())
    replace(timings,'    let mut first: BTreeMap<_, &Command>', '            failures.push(format!(',
        '''    let first=first_ids(commands.iter().map(|c|identity(c.command.as_str(),unit_for(units,c))));
    let mut failures=Vec::new();
    for (i,command) in commands.iter().enumerate() {
        let id=identity(command.command.as_str(),unit_for(units,command));
        if first[i] as usize!=i {
            let prior=&commands[first[i] as usize];''')
    replace(timings,'        } else {\n            first.insert(id, command);','    failures\n}', '        }\n    }')
    replace(timings,'    let audit = changed.iter().any(', '    let bounds = ceilings.and_then(',
            (base/'resolve_audit.rs').read_text())
    replace(timings,'    let mut missing = BTreeSet::new();','    let Some((file, [full_limit,',
            (base/'assign.rs').read_text())
    replace(timings,'    // Each host', '        let (early, [full, measured])',
            '''    let mut rows=[Vec::new(),Vec::new()];
    for ((host,_),id) in scheduled.iter().zip(readings) {
        rows[*host].push(&timings.readings[id as usize]);
    }
    for ((host,commands),rows) in hosts.iter().zip(&rows) {''')
    replace(timings,'        let writer_overrun =','        refusals.extend(',
            '        let writer_overrun=writer_error(writer_section,writers,writer_limit);')
    t=timings.read_text().replace('if edited(RECORD_PATHS) {','if answer[3]!=0 {')
    t=t.replace('= HOSTS','= audit_hosts()').replace('use std::collections::{BTreeMap, BTreeSet};','')
    timings.write_text(t+'\n'+(base/'audit.rs').read_text())
