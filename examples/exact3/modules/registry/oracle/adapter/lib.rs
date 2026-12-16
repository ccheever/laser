#![deny(unsafe_code)]
#[cfg(test)]
use exact_module_schema::export::export_declaration_json;
use exact_module_schema::support::*;
use exact_module_schema::*;
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, path::Path};
#[allow(dead_code, unsafe_code)]
pub mod k;
#[allow(dead_code)]
mod rows;
#[cfg(test)]
mod tests;
use rows::{Loan, Take};
mod host;

// TYPES

fn unpack<T: Take>(mut s: &[u8]) -> T {
    let result = T::take(&mut s);
    assert!(s.is_empty());
    result
}
pub fn grow(buf: &mut Vec<u8>) {
    let next = buf.len().saturating_mul(2).min(u32::MAX as usize);
    assert!(next > buf.len(), "registry loan exceeds slice ABI");
    buf.resize(next, 0);
}
fn transfer(
    size: usize,
    mut call: impl FnMut(&mut [u8]) -> Result<i64, k::LaserError>,
) -> Result<Vec<u8>, String> {
    let mut dst = vec![0; size.min(u32::MAX as usize)];
    loop {
        let n = call(&mut dst).expect("registry trap");
        match n {
            -1 => grow(&mut dst),
            -2 => panic!("invalid registry loan"),
            _ => {
                let len = if n < 0 { -3 - n } else { n };
                assert!(len as usize <= dst.len());
                dst.truncate(len as usize);
                return if n < 0 {
                    Err(String::from_utf8(dst).unwrap())
                } else {
                    Ok(dst)
                };
            }
        }
    }
}
fn tier(i: u32) -> RosterTier {
    use RosterTier::*;
    [Tier1A, Tier1B, GpuCore, Tier2][i as usize]
}
fn wave(i: u32) -> RolloutWave {
    use RolloutWave::*;
    [Wave1B, Wave2, Wave3][i as usize]
}
pub fn all_roster_packages() -> Vec<RosterPackage> {
    let rows: Vec<(u32, u32, ModuleSchema)> = unpack(&transfer(65536, k::mr_roster).unwrap());
    rows.into_iter()
        .map(|(t, w, schema)| RosterPackage {
            tier: tier(t),
            wave: wave(w),
            schema,
        })
        .collect()
}
pub fn all_first_party_schemas() -> Vec<ModuleSchema> {
    unpack(&transfer(65536, k::mr_schemas).unwrap())
}
fn fields(mut s: &[u8]) -> impl Iterator<Item = String> + '_ {
    std::iter::from_fn(move || {
        if s.is_empty() {
            return None;
        }
        let len = usize::from_str_radix(std::str::from_utf8(&s[..8]).unwrap(), 16).unwrap();
        let field = String::from_utf8(s[8..8 + len].to_vec()).unwrap();
        s = &s[8 + len..];
        Some(field)
    })
}
pub fn build_full_host_support_table() -> Result<HostSupportTable, Vec<SchemaError>> {
    let bytes = transfer(131072, k::mr_support).map_err(|e| {
        let mut f = fields(e.as_bytes());
        let mut failures = Vec::new();
        while let Some(code) = f.next() {
            failures.push(SchemaError {
                code: diagnostic(&code),
                path: f.next().unwrap(),
                message: f.next().unwrap(),
                fix: f.next().unwrap(),
            });
        }
        failures
    })?;
    let mut f = fields(&bytes);
    let mut rows = Vec::new();
    while let Some(package_id) = f.next() {
        let provider = f.next().unwrap();
        let slice = f.next().unwrap();
        let target = Target::ALL[f.next().unwrap().parse::<usize>().unwrap()];
        let status = match f.next().unwrap().as_str() {
            "0" => DeclaredSupportStatus::Supported {
                binding: f.next().unwrap(),
            },
            "1" => DeclaredSupportStatus::DeclaredRefusal {
                reason: f.next().unwrap(),
            },
            _ => unreachable!(),
        };
        let min_os = (f.next().unwrap() == "1").then(|| f.next().unwrap());
        let mut predicates = Vec::new();
        while f.next().unwrap() == "1" {
            let field = f.next().unwrap();
            let n = f.next().unwrap().parse().unwrap();
            predicates.push(SupportPredicate {
                field,
                allowed_values: f.by_ref().take(n).collect(),
            });
        }
        let receipt_class = [
            ReceiptClass::Unattended,
            ReceiptClass::Attended,
            ReceiptClass::PeripheralRig,
        ][f.next().unwrap().parse::<usize>().unwrap()];
        let target_schema_digest = f.next().unwrap();
        rows.push(SupportRow {
            package_id,
            provider,
            slice,
            target,
            status,
            min_os,
            predicates,
            receipt_class,
            target_schema_digest,
        });
    }
    Ok(HostSupportTable { rows })
}

pub fn build_toolchain_manifest(v: &str, d: &str) -> Result<ToolchainPackageManifest, String> {
    let bytes = transfer(4096, |dst| k::mr_manifest(v.as_bytes(), d.as_bytes(), dst))?;
    type Entry = (String, String, u32, u32, String);
    let (toolchain_version, toolchain_digest, entries): (String, String, Vec<Entry>) =
        unpack(&bytes);
    let packages = entries
        .into_iter()
        .map(|(package_id, version, t, w, toolchain_uri)| {
            (
                package_id.clone(),
                ToolchainPackageEntry {
                    package_id,
                    version,
                    tier: tier(t),
                    wave: wave(w),
                    toolchain_uri,
                },
            )
        })
        .collect();
    Ok(ToolchainPackageManifest {
        toolchain_version,
        toolchain_digest,
        packages,
    })
}
pub fn sanitize_public_release_record(
    r: PublicReleaseRecord,
    root: &str,
    host: &str,
    user: &str,
) -> PublicReleaseRecord {
    let loan = (
        r.app_id,
        r.release_compat_id,
        r.toolchain_digest,
        r.artifact_digests,
        r.diagnostics,
    )
        .ms_bytes();
    let bytes = transfer(loan.len().saturating_mul(2), |dst| {
        k::mr_sanitize(
            &loan,
            root.as_bytes(),
            host.as_bytes(),
            user.as_bytes(),
            &mut vec![0; dst.len()],
            &mut vec![0; dst.len()],
            dst,
        )
    })
    .unwrap();
    let (app_id, release_compat_id, toolchain_digest, artifact_digests, diagnostics) =
        unpack(&bytes);
    PublicReleaseRecord {
        app_id,
        release_compat_id,
        toolchain_digest,
        artifact_digests,
        diagnostics,
    }
}
const DECLARATIONS_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/declarations");
pub fn write_declarations() -> Result<usize, Vec<String>> {
    sync(&transfer(65536, k::mr_schemas).unwrap(), true)
}
fn sync(s: &[u8], write: bool) -> Result<usize, Vec<String>> {
    let plan = transfer(65536, |dst| {
        k::mr_plan(s, &mut vec![0; dst.len()], &mut vec![0; dst.len()], dst)
    })
    .map_err(|e| vec![e])?;
    host::run(Path::new(DECLARATIONS_DIR), &plan, write as u32)
}
#[cfg(test)]
fn sync_declarations(schemas: &[ModuleSchema], write: bool) -> Result<usize, Vec<String>> {
    sync(&schemas.ms_bytes(), write)
}
#[cfg(test)]
fn check_directory(dir: &Path, expected: &BTreeMap<String, String>) -> Result<(), Vec<String>> {
    host::run(dir, &expected.ms_bytes(), 2).map(|_| ())
}

pub fn messages(errors: Vec<String>) -> String {
    let s = errors.ms_bytes();
    String::from_utf8(transfer(s.len(), |dst| k::mr_messages(&s, dst)).unwrap()).unwrap()
}
