// Project the external artifact answers once alongside the optional fields.
pub(super) fn flags(unit: Option<&crate::units::Unit>, check: &str, j: &schedule::Job) -> (u32, Option<String>) {
    let raw = unit.map_or_else(|| artifacts::Plan::key(check,None), artifacts::check_key);
    let bits = [
        unit.is_some(),
        unit.is_some_and(|u| u.publishes.is_some()),
        unit.is_some_and(|u| !u.prebuilt.is_empty()),
        unit.is_some_and(|u| u.prepare.is_some()),
        unit.is_some_and(|u| u.builds.is_some()),
        unit.is_some_and(|u| u.build_prepare.is_some()),
        unit.is_some_and(|u| u.tool_build.is_some()),
        unit.is_some_and(|u| u.workspaces.check.is_some()),
        unit.is_some_and(|u| u.workspaces.shell_prepare.is_some()),
        unit.is_some_and(artifacts::undeclared),
        raw.is_some(), j.quiet,
        j.exclusive.iter().any(|s|s=="build-directory"),
        j.exclusive.iter().any(|s|s==EARLY_TARGET),
        unit.is_some_and(|u| u.warm),
    ];
    (bits.into_iter().enumerate().fold(0,|a,(i,v)|a|((v as u32)<<i)), raw)
}

pub(super) fn early_row(units: &Units, c: &Command, j: &schedule::Job) -> bool {
    let f = flags(unit_for(units,c),&c.command,j).0;
    super::abi::lo_replay_layout(f).unwrap() & 4 != 0
}

pub(super) fn product_phase(u: &crate::units::Unit) -> bool {
    let bits = 1 | (u.publishes.is_some() as u32)<<1 | ((!u.prebuilt.is_empty()) as u32)<<2;
    super::abi::lo_replay_layout(bits).unwrap() & 1 != 0
}

pub(super) fn artifact_key(unit: Option<&crate::units::Unit>, check: &str) -> Option<String> {
    let (bits,raw)=flags(unit,check,&schedule::Job::default());
    raw.filter(|_|super::abi::lo_replay_layout(bits).unwrap() & 2 != 0)
}
