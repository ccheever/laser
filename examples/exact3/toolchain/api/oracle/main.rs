use api::{cohort::*, release_matrix::*, *};
use serde_json::Value as V;
mod driver;
fn s(v: &V) -> &str {
    v.as_str().unwrap()
}
fn b(v: &V) -> bool {
    v.as_bool().unwrap_or_default()
}
fn ser<T: serde::Serialize>(x: T) -> String {
    serde_json::to_string(&x).unwrap()
}
fn refusal(e: Refusal) -> String {
    ser((e.code, &e.reason, &e.remedy, e.to_string()))
}
fn answer(line: &str) -> Option<String> {
    let v: V = serde_json::from_str(line).ok()?;
    let arg = &v["value"];
    let target = &v["target"];
    let host = &v["host"];
    let op = s(&v["op"]);
    let result = match op {
        "ota" => {
            let rows: Vec<CohortReceipt> = serde_json::from_value(v["rows"].clone()).unwrap();
            let candidates: Vec<_> = arg.as_array().unwrap().iter().map(s).collect();
            plan_per_cohort_ota(&rows, &candidates)
                .map(ser)
                .unwrap_or_else(ser)
        }
        "resolve" => {
            let rows: Vec<CatalogReleasePin> = serde_json::from_value(v["rows"].clone()).unwrap();
            resolve_cohort_release(&rows, s(arg), b(&v["allow"]))
                .map(ser)
                .unwrap_or_else(ser)
        }
        "update" => {
            let files: Vec<_> = v["sources"]
                .as_array()
                .unwrap()
                .iter()
                .map(|p| (s(&p[0]), s(&p[1])))
                .collect();
            plan_exact_update(s(&v["from"]), s(&v["to"]), s(arg), &files)
                .map(ser)
                .unwrap_or_else(|e| e)
        }
        "inventory" => ser(STABILITY_INVENTORY),
        "policy" => ser(BETA_OS_SUPPORT_POLICY),
        "privacy" => {
            generate_privacy_manifest(&arg.as_array().unwrap().iter().map(s).collect::<Vec<_>>())
        }
        "profile" => DistributionProfile::parse(s(arg))
            .map(|p| ser((p.as_str(), p.permits_native_code_ota())))
            .unwrap_or_else(refusal),
        "platform" | "ios" => {
            let env = HostEnvironment {
                has_xcode: b(&v["xcode"]),
                has_android_sdk: b(&v["sdk"]),
                has_remote_ios_host: b(&v["remote"]),
                game_module: b(&v["game"]),
            };
            Target::parse(s(host))
                .and_then(|h| {
                    if op == "ios" {
                        plan_ios_build_mode(h, b(&v["release"]), b(&v["stampable"]), env)
                    } else {
                        plan_host_target(h, serde_json::from_value(target.clone()).unwrap(), env)
                    }
                })
                .map(ser)
                .unwrap_or_else(refusal)
        }
        "tag-at" => {
            let tags = [
                ArtifactTarget::IosArm64,
                ArtifactTarget::IosSimArm64,
                ArtifactTarget::AndroidArm64,
                ArtifactTarget::Any,
            ];
            Target::ALL
                .into_iter()
                .map(ArtifactTarget::Host)
                .chain(tags)
                .nth(arg.as_u64()? as usize)?
                .tag()
                .to_string()
        }
        "profile-at" => DistributionProfile::ALL
            .get(arg.as_u64()? as usize)?
            .as_str()
            .to_string(),
        "status-at" => [
            CatalogReleaseStatus::Active,
            CatalogReleaseStatus::Withdrawn,
        ]
        .get(arg.as_u64()? as usize)?
        .as_str()
        .to_string(),
        "sdk_version" => android_sdk::TARGET_SDK.to_string(),
        "native" => TARGET.into(),
        "target" => Target::parse(s(arg))
            .map(|x| x.tag().into())
            .unwrap_or_else(refusal),
        "artifact" => ArtifactTarget::parse(s(arg))
            .map(|x| x.tag().into())
            .unwrap_or_else(refusal),
        "component" => ser(Component::from_part_name(s(arg))),
        "pack" => Component::from_part_name(s(arg))
            .unwrap()
            .validate_pack_target(s(target))
            .map(|t| t.tag().into())
            .unwrap_or_else(refusal),
        "accepts" => Component::from_part_name(s(arg))
            .unwrap()
            .accepts_host_target(s(target), s(host))
            .map(|_| "ok".to_string())
            .unwrap_or_else(refusal),
        "refuse" => {
            let e = if v["code"] == "other" { Refusal::new("other",s(arg)) } else if v["remedy"].is_null() {
                Refusal::new("example", s(arg))
            } else {
                Refusal::with_remedy("example", s(arg), s(&v["remedy"]))
            };
            refusal(e)
        }
        "root" => {
            let child = std::env::current_exe().unwrap();
            let mut cmd = std::process::Command::new(child);
            use std::os::unix::ffi::OsStringExt;
            cmd.env_remove("ANDROID_HOME")
                .env_remove("ANDROID_SDK_ROOT");
            let mut raw = false;
            for (name, key) in [
                ("HOME", "home"),
                ("ANDROID_HOME", "ANDROID_HOME"),
                ("ANDROID_SDK_ROOT", "ANDROID_SDK_ROOT"),
            ] {
                if let Some(value) = v[key].as_str() {
                    cmd.env(name, value);
                } else if v[key].is_array() {
                    raw = true;
                    let units: Vec<u8> = serde_json::from_value(v[key].clone()).unwrap();
                    cmd.env(name, std::ffi::OsString::from_vec(units));
                }
            }
            let child = cmd
                .arg(if raw { "units" } else { "root" })
                .output()
                .unwrap();
            assert!(child.status.success());
            String::from_utf8(child.stdout).unwrap()
        }
        "jar" => {
            let sdk = std::path::Path::new("sdk");
            if sdk.exists() {
                std::fs::remove_dir_all(sdk).unwrap();
            }
            for item in arg.as_array().unwrap() {
                let path = sdk.join("platforms").join(s(&item[0]));
                std::fs::create_dir_all(&path).unwrap();
                if b(&item[1]) {
                    std::fs::write(path.join("android.jar"), "").unwrap();
                }
            }
            android_sdk::resolve_platform_jar(sdk, b(&v["allow"]))
                .map(|p| p.to_str().unwrap().to_string())
                .unwrap_or_else(|e| e)
        }
        "wire" => {
            if v["type"] == "Packed" {
                return Some(ser(Packed {
                    hash: s(&arg["hash"]).into(),
                    raw_bytes: arg["raw_bytes"].as_u64()?,
                    archive_bytes: arg["archive_bytes"].as_u64()?,
                    files: serde_json::from_value(arg["files"].clone()).ok()?,
                }));
            }
            if v["type"] == "Installed" {
                return Some(ser(Installed {
                    directory: s(&arg["directory"]).into(),
                    fetched_bytes: arg["fetched_bytes"].as_u64()?,
                }));
            }
            macro_rules! wire{($($ty:ident),*)=>{match s(&v["type"]){$(stringify!($ty)=>ser(serde_json::from_value::<$ty>(arg.clone()).ok()?),)*_=>return None}}}
            wire!(
                File,
                Part,
                Manifest,
                ReleaseHead,
                ReleaseReceipt,
                Component,
                CohortReceipt,
                CohortBuildPlan,
                CohortRefusal,
                CatalogPartPin,
                CatalogReleasePin,
                CatalogReleaseStatus,
                CodemodEdit,
                ManualStep,
                UpdatePlan,
                HostEnvironment,
                DistributionProfile,
                ReleasePlatform,
                HostBuildMode,
                StabilityStatus
            )
        }
        _ => panic!("{line}"),
    };
    Some(result)
}
mod shared;
fn main() {
    if std::env::args().nth(1).as_deref() == Some("shared") { return shared::vectors() }
    if std::env::args().nth(1).as_deref() == Some("units") {
        use std::os::unix::ffi::OsStrExt;
        print!(
            "{}",
            ser(android_sdk::root().map(|p| p.as_os_str().as_bytes().to_vec()))
        );
        return;
    }
    if std::env::args().nth(1).as_deref() == Some("root") {
        print!("{}", ser(android_sdk::root()));
        return;
    }
    driver::run(answer)
}
