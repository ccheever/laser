use super::*;
include!(concat!(env!("DIST_LIB"), "/loader_adapter.rs"));
#[cfg(test)]
use sha2::{Digest, Sha256};
#[cfg(test)]
const C_HEADER: &str = include_str!("../../../delivery/include/exact_delivery.h");

#[allow(dead_code, unused_imports)]
pub(super) mod k {
    #[link(name = "distribution", kind = "static")]
    unsafe extern "C" {}
    include!(env!("DIST_BINDINGS"));
}

fn bytes(mut write: impl FnMut(&mut [u8]) -> std::result::Result<i64, k::LaserError>) -> Vec<u8> {
    let mut dst = vec![0; 512];
    let mut n = write(&mut dst).unwrap();
    if n < 0 {
        assert!(-n > dst.len() as i64 && -n <= u32::MAX as i64);
        dst.resize((-n) as usize, 0);
        n = write(&mut dst).unwrap();
    }
    assert!(n >= 0 && n as usize <= dst.len());
    dst.truncate(n as usize);
    dst
}
pub(super) fn text(
    write: impl FnMut(&mut [u8]) -> std::result::Result<i64, k::LaserError>,
) -> String {
    String::from_utf8(bytes(write)).unwrap()
}
fn path(i: u32) -> String {
    text(|d| k::at_distribution_path(i, d))
}
fn message(phase: u32, path: &str, why: &str, target: &str, n: u64) -> String {
    text(|d| {
        k::at_distribution_error(
            phase,
            path.as_bytes(),
            why.as_bytes(),
            target.as_bytes(),
            n,
            d,
        )
    })
}
type Job = [u64; 20];
fn complete(j: &mut Job, answer: bool, error: bool) {
    let done = [j[9], j[10], j[11], j[12], answer as u64, error as u64, 0, 0];
    assert_eq!(k::at_distribution_step(j, &done).unwrap(), 0);
}

fn canonical(c: &exact_delivery::DeliveryBootstrap) -> Vec<u8> {
    let mut data = vec![];
    let mut cuts = vec![];
    for s in [
        c.domain.as_str(),
        &c.channel,
        &c.origin,
        &c.root_text,
        &c.target,
        c.embedded_bundle_id.as_deref().unwrap_or(""),
    ]
    .into_iter()
    .chain(
        c.grants
            .iter()
            .chain(&c.linked_capabilities)
            .map(String::as_str),
    ) {
        data.extend_from_slice(s.as_bytes());
        cuts.push(u32::try_from(data.len()).unwrap());
    }
    let nums = [
        c.root_version,
        c.targets_seq_floor,
        c.time_floor,
        c.runtime_abi.into(),
        c.plan_format.into(),
        c.schema_version.into(),
        c.min_schema_version.map_or(1 << 32, u64::from),
        c.embedded_bundle_id.is_some() as u64,
        c.grants.len() as u64,
    ];
    bytes(|d| k::at_distribution_canonical(&data, &cuts, &nums, d))
}

pub fn prepare(
    app_dir: &Path,
    header: &mut String,
    sources: &mut Vec<PathBuf>,
) -> Result<Option<Vec<u8>>> {
    let mut j = [0; 20];
    assert_eq!(k::at_delivery_prepare(&mut j).unwrap(), 0);
    let mut read = None;
    while j[3] != 0 {
        let file = app_dir.join(path(j[2] as u32));
        match j[2] {
            1 => complete(&mut j, file.is_file(), false),
            2 => {
                let result = fs::read(&file);
                complete(&mut j, true, result.is_err());
                read = Some((
                    file.clone(),
                    result
                        .map_err(|e| message(2, &file.to_string_lossy(), &e.to_string(), "", 0))?,
                ));
            }
            _ => unreachable!(),
        }
    }
    let Some((file, raw)) = read else {
        return Ok(None);
    };
    let size = raw.len() as u64;
    if k::at_distribution_validate(size).unwrap() == 7 {
        return Err(message(7, &file.to_string_lossy(), "", "", size).into());
    }
    let (cfg, _) = exact_delivery::DeliveryBootstrap::parse_and_validate(&raw)
        .map_err(|e| message(3, &file.to_string_lossy(), &e.to_string(), "", size))?;
    header.push_str(&text(k::at_delivery_header));
    sources.push(root().join(path(3)));
    Ok(Some(canonical(&cfg)))
}

pub(super) fn hooks(
    json: &Option<Vec<u8>>,
    origin: &Option<origin::Origin>,
    probe: Option<origin_product::Probe<'_>>,
) -> swift_hooks::DeliveryHooks {
    use swift_hooks::DeliveryHooks::*;
    match k::at_delivery_hooks(
        json.is_some(),
        origin.is_some(),
        origin.as_ref().is_some_and(|o| o.account.is_some()),
        probe.is_some(),
    )
    .unwrap()
    {
        0 => None,
        1 => View,
        2 => Origin,
        3 => Account,
        _ => unreachable!(),
    }
}

pub(super) fn stage_bundle_assets(
    bundle: &Path,
    app_dir: &Path,
    canonical: Option<&[u8]>,
    origin: Option<&origin::Origin>,
    plan: &[u8],
    ibex_carrier: bool,
) -> Result<()> {
    let exls = launch_bytes(plan);
    let mut j = [0; 20];
    assert_eq!(
        k::at_delivery_stage_bundle_assets(
            &mut j,
            canonical.is_some(),
            origin.is_some(),
            ibex_carrier,
            exls.is_some()
        )
        .unwrap(),
        0
    );
    drive(
        j,
        bundle,
        canonical,
        origin,
        &path(9),
        plan,
        Some(&app_dir.join(path(5))),
        None,
        exls.as_deref(),
    )
}
#[allow(dead_code)]
pub(super) fn write_bundle(
    bundle: &Path,
    canonical: Option<&[u8]>,
    origin: Option<&origin::Origin>,
    plan: &[u8],
    ibc_path: Option<&Path>,
    exls: Option<&[u8]>,
) -> Result<()> {
    let mut j = [0; 20];
    assert_eq!(
        k::at_delivery_write_bundle(
            &mut j,
            canonical.is_some(),
            origin.is_some(),
            ibc_path.is_some(),
            exls.is_some()
        )
        .unwrap(),
        0
    );
    drive(
        j,
        bundle,
        canonical,
        origin,
        &path(9),
        plan,
        ibc_path,
        None,
        exls,
    )
}

pub fn record(
    bundle: &Path,
    canonical: Option<&[u8]>,
    name: &str,
    plan: &[u8],
    ibc: Option<&[u8]>,
    exls: Option<&[u8]>,
) -> Result<()> {
    let mut j = [0; 20];
    assert_eq!(
        k::at_distribution_begin_record(&mut j, canonical.is_some(), ibc.is_some(), exls.is_some())
            .unwrap(),
        0
    );
    drive(j, bundle, canonical, None, name, plan, None, ibc, exls)
}

fn drive(
    mut j: Job,
    bundle: &Path,
    cfg: Option<&[u8]>,
    origin: Option<&origin::Origin>,
    name: &str,
    plan: &[u8],
    src: Option<&Path>,
    ibc: Option<&[u8]>,
    exls: Option<&[u8]>,
) -> Result<()> {
    let mut loaded = None;
    while j[3] != 0 {
        let phase = j[2] as u32;
        let file = bundle.join(path(phase));
        let mut answer = true;
        let result = match phase {
            5 => fs::read(src.unwrap()).map(|b| loaded = Some(b)),
            6 => fs::write(file, cfg.unwrap()),
            8 => {
                let origin_name = path(4);
                let (key, p, rows) = match k::at_distribution_selection(j[17]).unwrap() {
                    0 => (name, plan, None),
                    1 => (name, plan, exls),
                    2 => (
                        origin_name.as_str(),
                        origin.unwrap().envelope.as_slice(),
                        None,
                    ),
                    _ => unreachable!(),
                };
                let carrier = loaded.as_deref().or(ibc);
                let data = bytes(|d| {
                    k::at_delivery_record(
                        cfg.is_some(),
                        carrier.is_some(),
                        rows.is_some(),
                        key.as_bytes(),
                        p,
                        carrier.unwrap_or_default(),
                        rows.unwrap_or_default(),
                        d,
                    )
                });
                fs::write(file, data)
            }
            9 => fs::write(file, plan),
            10 => fs::write(file, exls.unwrap()),
            11 => {
                answer = file.exists();
                Ok(())
            }
            12 => fs::remove_file(file),
            13 => fs::copy(src.unwrap(), file).map(|_| ()),
            _ => unreachable!(),
        };
        complete(&mut j, answer, result.is_err());
        if j[4] != 0 {
            let why = result.unwrap_err().to_string();
            if phase == 5 {
                return Err(message(5, &src.unwrap().to_string_lossy(), &why, "", 0).into());
            }
            return Err(why.into());
        }
    }
    Ok(())
}

// Decode the packed strings only after K has published the complete batch.
pub(super) fn batch(
    mut call: impl FnMut(&mut [u32], &mut [u8]) -> std::result::Result<i64, k::LaserError>,
) -> Result<(Vec<String>, PathBuf)> {
    let mut cuts = [0u32; 19];
    let mut dst = vec![0u8; 512];
    let mut n = call(&mut cuts, &mut dst).unwrap();
    if n == -1 {
        return Err(message(17, "", "", "", 0).into());
    }
    if n < 0 {
        dst.resize(
            u32::try_from(-n).map_err(|_| "recipe exceeds one ABI loan")? as usize,
            0,
        );
        n = call(&mut cuts, &mut dst).unwrap();
    }
    assert_eq!(n, i64::from(cuts[cuts[0] as usize]));
    let directory = std::str::from_utf8(&dst[cuts[17] as usize..cuts[18] as usize]).unwrap();
    let mut start = 0;
    let args = cuts[1..1 + cuts[0] as usize]
        .iter()
        .map(|&end| {
            let s = String::from_utf8(dst[start..end as usize].to_owned()).unwrap();
            start = end as usize;
            s
        })
        .collect();
    Ok((args, PathBuf::from(directory)))
}
type Link =
    fn(bool, bool, bool, &[u8], &mut [u32], &mut [u8]) -> std::result::Result<i64, k::LaserError>;
pub(super) fn append(
    args: &mut Vec<String>,
    enabled: bool,
    simulator: bool,
    link: Link,
) -> Result<()> {
    let (request, _) = batch(|cuts, d| link(enabled, simulator, false, &[], cuts, d))?;
    if request.is_empty() {
        return Ok(());
    }
    let archive = build_archive(&root(), &request[0], &request[1])?;
    let path = archive.to_string_lossy();
    args.extend(batch(|cuts, d| link(enabled, simulator, true, path.as_bytes(), cuts, d))?.0);
    Ok(())
}
pub(super) fn link(args: &mut Vec<String>, delivery: bool, simulator: bool) -> Result<()> {
    append(args, delivery, simulator, k::at_delivery_arguments)
}
pub fn target_archive(target: &str) -> Result<PathBuf> {
    build_archive(&root(), target, &text(k::at_delivery_target_archive))
}
pub(super) fn build_archive(root: &Path, target: &str, unit: &str) -> Result<PathBuf> {
    let mut j = [0; 20];
    assert_eq!(k::at_distribution_begin_archive(&mut j).unwrap(), 0);
    let mut base = root.as_os_str().to_owned();
    while j[3] == 24 {
        let value = std::env::var_os(path(j[2] as u32));
        complete(&mut j, value.is_some(), false);
        if let Some(v) = value {
            base = v
        }
    }
    assert_eq!(j[3], 21);
    let (mut args, directory) = batch(|cuts, d| {
        k::at_distribution_recipe(
            j[19] as u32,
            target.as_bytes(),
            base.as_encoded_bytes(),
            unit.as_bytes(),
            cuts,
            d,
        )
    })?;
    let library = args.pop().unwrap();
    let cargo = catalogue::device_cargo(root, &directory, &mut args)?;
    let result = catalogue::run_recipe_command(root, cargo, "cargo", &args);
    complete(&mut j, true, result.is_err());
    let output = result.map_err(|e| message(19, unit, &e.to_string(), target, 0))?;
    let mut scratch = vec![0; output.len()];
    let archive = text(|d| {
        k::at_distribution_artifact(output.as_bytes(), library.as_bytes(), &mut scratch, d)
    });
    if archive.is_empty() {
        return Err(message(20, unit, "", "", 0).into());
    }
    Ok(archive.into())
}
