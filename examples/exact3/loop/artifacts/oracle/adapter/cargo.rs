fn parse(text: &str) -> Option<Cargo> {
    let mut n = text.len().max(16);
    loop {
        let mut rows = vec![0; n];
        let mut data = vec![0; n];
        match art_abi::lo_artifacts_parse(text.as_bytes(), &mut data, &mut rows).unwrap() {
            0 => return None,
            2 => n = evidence::grow(n),
            1 => {
                let word = |i: usize| evidence::unpack(&data, rows[i]).to_owned();
                let first = 9 + 2 * rows[2] as usize;
                let end = first + rows[0] as usize;
                return Some(Cargo {
                    env: (9..first).step_by(2).map(|i| (word(i), word(i+1))).collect(),
                    words: (first..end).map(word).collect(),
                    args: (end..end+rows[1] as usize).map(word).collect(),
                    manifest: (rows[3]!=u64::MAX).then(|| word(3)),
                    build_only: rows[4] != 0,
                    run: rows[5] != 0,
                    workspace_test: rows[6] != 0,
                })
            }
            _ => unreachable!()
        }
    }
}

fn policy(unit: &crate::units::Unit) -> u32 {
    art_abi::lo_artifacts_policy(unit.warm, unit.builds.is_some(),
        unit.builds.as_ref().is_some_and(|r| r.trim().is_empty()), !unit.exclusive.is_empty(),
        check_key(unit).is_some(), unit.prepare.is_some(), unit.workspaces.shell_prepare.is_some(),
        unit.workspaces.check.is_some(), parse(&unit.check).is_some_and(|c| c.words[1]=="build"),
        unit.build_prepare.as_ref().is_some_and(|p| Plan::key(p, None).is_none()),
        unit.workspaces.mismatched, unit.exclusive.iter().any(|r| r=="build-directory"),
        unit.prepare.as_deref().is_some_and(Guard::is_private_workspace_build)).unwrap()
}

pub(crate) fn undeclared(unit: &crate::units::Unit) -> bool {policy(unit)&1!=0}
pub(crate) fn shared_writer(unit: &crate::units::Unit) -> bool {policy(unit)&2!=0}
pub(super) fn guard_declared(unit: &crate::units::Unit) -> bool {policy(unit)&4!=0}

pub(crate) fn check_key(unit: &crate::units::Unit) -> Option<String> {
    if unit.workspaces.mismatched {return None}
    Plan::key(&unit.check,unit.workspaces.check.as_deref())
}

pub(crate) fn option_values<'a>(words: &[&'a str], flag: &str, short: &str) -> Vec<&'a str> {
    words.iter().enumerate().filter_map(|(i,w)| {
        let t=art_abi::lo_artifacts_option(w.as_bytes(),flag.as_bytes(),short.as_bytes()).unwrap();
        if t==u64::MAX {None}
        else if t==u64::MAX-1 {words.get(i+1).copied()}
        else {Some(evidence::unpack(w.as_bytes(),t))}
    }).collect()
}
