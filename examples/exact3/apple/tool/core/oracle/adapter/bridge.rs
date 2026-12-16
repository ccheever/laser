use std::ffi::{OsStr, OsString};
use std::os::unix::ffi::{OsStrExt, OsStringExt};
pub(super) mod k {
    include!(concat!(env!("CORE_WORK"), "/abi/core.rs"));
}
fn output(mut f: impl FnMut(&mut [u8]) -> std::result::Result<i64, k::LaserError>) -> Vec<u8> {
    let mut dst = vec![0; 512];
    let mut n = f(&mut dst).unwrap();
    if n < 0 {
        dst.resize(
            u32::try_from(-n).expect("K result exceeds byte binding") as usize,
            0,
        );
        n = f(&mut dst).unwrap();
    }
    assert!((0..=dst.len() as i64).contains(&n));
    dst.truncate(n as usize);
    dst
}
fn text(bytes: Vec<u8>) -> String {
    String::from_utf8(bytes).unwrap()
}
fn frames(mut bytes: &[u8]) -> Vec<&[u8]> {
    let mut result = vec![];
    while !bytes.is_empty() {
        let n = u32::from_le_bytes(bytes[..4].try_into().unwrap()) as usize;
        result.push(&bytes[4..4 + n]);
        bytes = &bytes[4 + n..];
    }
    result
}
fn words(bytes: Vec<u8>) -> Vec<String> {
    frames(&bytes)
        .into_iter()
        .map(|s| std::str::from_utf8(s).unwrap().to_owned())
        .collect()
}
fn concat<'a>(items: impl IntoIterator<Item = &'a str>) -> (Vec<u8>, Vec<u32>) {
    let (mut data, mut cuts) = (vec![], vec![]);
    for s in items {
        data.extend_from_slice(s.as_bytes());
        cuts.push(data.len().try_into().unwrap());
    }
    (data, cuts)
}
fn bits(fields: &[bool]) -> u32 {
    fields
        .iter()
        .enumerate()
        .fold(0, |a, (i, &b)| a | ((b as u32) << i))
}
fn own(tag: u32) -> Option<Own> {
    [
        Some(Own::Core),
        Some(Own::Seed),
        Some(Own::Tier2),
        Some(Own::DynamicCore),
        None,
    ][(tag & 7) as usize]
}
fn error(id: u32, lib: &str) -> String {
    text(output(|dst| k::at_core_error(id, lib.as_bytes(), dst)))
}
impl CoreArchivePlan {
    fn mask(&self) -> u32 {
        bits(&[
            self.development,
            self.images,
            self.worlds,
            self.tier2,
            self.gestures,
            self.tier2_stress_lab,
            self.literal_colours,
            self.debug_info,
            self.appkit_host,
            self.mac_reader,
            self.host_requires_std,
            self.ibex_carrier,
            self.app_modules,
            self.app_module_views,
            self.worker_haptics,
            self.clipboard_writer,
            self.bar_menus,
            self.date_picker,
            self.select_control,
            self.mac_store.is_some(),
        ])
    }
    pub fn uses_no_std(&self) -> bool {
        k::at_core_no_std(
            self.mask(),
            self.catalogue.as_bytes(),
            self.piece.as_bytes(),
        )
        .unwrap()
    }
}
fn admit(_: bool, c: &str, p: &str) -> Result<(&'static str, &'static str)> {
    let id = k::at_core_admit(c.as_bytes(), p.as_bytes()).unwrap();
    if id == 0 {
        return Err(Failure::finding(
            text(output(|dst| {
                k::at_core_finding(c.as_bytes(), p.as_bytes(), dst)
            })),
            &FIX,
        ));
    }
    Ok([
        ("exact-apple-session", "exact_apple_session"),
        ("exact-apple-transport", "exact_apple_transport"),
        ("exact-apple-shown", "exact_apple_shown"),
        ("exact-apple-inputs", "exact_apple_inputs"),
    ][id as usize - 1])
}
pub fn core_archive_recipe(d: &str, p: &CoreArchivePlan, l: Option<&str>) -> Result<Vec<String>> {
    admit(p.development, &p.catalogue, &p.piece)?;
    let data = output(|dst| {
        k::at_core_archive_recipe(
            d.as_bytes(),
            p.target.as_bytes(),
            p.catalogue.as_bytes(),
            p.piece.as_bytes(),
            p.mask(),
            l.is_some(),
            l.unwrap_or_default().as_bytes(),
            dst,
        )
    });
    assert!(!data.is_empty());
    Ok(words(data))
}
fn dynamic_recipe(d: &str, t: &str, c: &str, p: &str, extra: &[&str]) -> Vec<String> {
    let (names, ends) = concat(extra.iter().copied());
    words(output(|dst| {
        k::at_core_dynamic_recipe(
            d.as_bytes(),
            t.as_bytes(),
            c.as_bytes(),
            p.as_bytes(),
            &names,
            &ends,
            dst,
        )
    }))
}
pub(super) fn artifact_archive(messages: &str, library: &str) -> Option<PathBuf> {
    let b = output(|dst| k::at_core_artifact(messages.as_bytes(), library.as_bytes(), dst));
    (!b.is_empty()).then(|| OsString::from_vec(b).into())
}
