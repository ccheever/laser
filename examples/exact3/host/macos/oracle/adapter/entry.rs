#[allow(unused_imports)]
pub(crate) mod k {
    include!("mac.rs");
}

pub(crate) fn executable(name: &str) -> String {
    let mut result = vec![0; name.len().max(8)];
    let size = k::mac_executable(name.as_bytes(), &mut result).expect("mac_executable trapped");
    let n = usize::try_from(size).unwrap();
    assert!(n <= result.len());
    result.truncate(n);
    String::from_utf8(result).unwrap()
}

use crate::select::SelectedPlan;

fn render(f: impl Fn(&mut [u8]) -> Result<u64, k::LaserError>) -> String {
    let n = usize::try_from(f(&mut []).unwrap()).unwrap();
    let mut data = vec![0; n];
    assert_eq!(f(&mut data).unwrap(), n as u64);
    String::from_utf8(data).unwrap()
}

fn pack(names: &[String]) -> Vec<u8> {
    let mut data = Vec::new();
    for name in names {
        data.extend(u32::try_from(name.len()).unwrap().to_le_bytes());
        data.extend(name.as_bytes());
    }
    data
}

pub(crate) fn validate_launch(names: &[String]) -> Result<(), String> {
    if k::mac_launch_valid(&pack(names)).unwrap() {
        Ok(())
    } else {
        Err("launch must list distinct module names matching [a-z][a-z0-9]*".into())
    }
}

include!("flags.rs");

pub fn emit_links(s: &SelectedPlan) -> (String, String) {
    emit_with_updates(s, false, s.archive_plan.ibex_carrier)
}

pub(crate) fn emit_with_updates(s: &SelectedPlan, delivery: bool, ibex: bool) -> (String, String) {
    let bits = flags(s);
    let names = pack(&s.launch);
    let sources = pack(&s.archive_plan.mac_store_sources);
    let part = |header| render(|buf| k::mac_links(header, &bits, &s.worker_font_weights,
        &names, &sources, delivery, ibex, buf));
    (part(true), part(false))
}
