#[allow(unused_imports)]
mod k {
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

pub(crate) fn hooks(delivery: bool, ibex: bool) -> String {
    render(|buf| k::mac_updates(delivery, ibex, buf))
}

pub(crate) fn native_views(s: &SelectedPlan, h: &mut String, swift: &mut String) {
    let part = |header| render(|buf| k::mac_native_views(header, s.archive_plan.app_modules,
        s.worker_engine, s.native_views, buf));
    h.push_str(&part(true));
    swift.push_str(&part(false));
}

pub(crate) fn reader(s: &SelectedPlan, h: &mut String, swift: &mut String) {
    let part = |header| render(|buf| k::mac_reader(header, s.webview, s.worker_engine, buf));
    h.push_str(&part(true));
    swift.push_str(&part(false));
}

pub(crate) fn calls(s: &SelectedPlan, h: &mut String, swift: &mut String) {
    let a = &s.archive_plan;
    let sources = pack(&a.mac_store_sources);
    let part = |header| render(|buf| k::mac_calls(header, s.worker_engine, a.mac_store.is_some(),
        a.ibex_carrier, s.workspace, a.app_modules, &sources, buf));
    h.push_str(&part(true));
    swift.push_str(&part(false));
}

pub(crate) fn launch(names: &[String], swift: &mut String) {
    let names = pack(names);
    swift.push_str(&render(|buf| k::mac_launch(&names, buf)));
}

pub(crate) fn validate_launch(names: &[String]) -> Result<(), String> {
    if k::mac_launch_valid(&pack(names)).unwrap() {
        Ok(())
    } else {
        Err("launch must list distinct module names matching [a-z][a-z0-9]*".into())
    }
}
