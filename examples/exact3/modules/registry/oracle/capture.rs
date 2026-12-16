#![allow(dead_code, unused_imports)]
use exact_module_registry::*;
use exact_module_schema::closure::*;
use exact_module_schema::*;
use std::collections::{BTreeMap, BTreeSet};
mod rows;
use rows::Loan;

fn emit(op: &str, args: &[&[u8]], result: Result<Vec<u8>, String>) {
    fn hex(b: &[u8]) -> String {
        b.iter().map(|v| format!("{v:02x}")).collect()
    }
    let (code, bytes) = match result {
        Ok(b) => (b.len() as i64, b),
        Err(e) => (-3 - e.len() as i64, e.into_bytes()),
    };
    println!(
        "{}",
        serde_json::json!([
            op,
            args.iter().map(|s| hex(s)).collect::<Vec<_>>(),
            code,
            hex(&bytes)
        ])
    );
}

fn record(r: &PublicReleaseRecord) -> Vec<u8> {
    (
        &r.app_id,
        &r.release_compat_id,
        &r.toolchain_digest,
        &r.artifact_digests,
        &r.diagnostics,
    )
        .ms_bytes()
}
fn sanitize(r: PublicReleaseRecord, root: &str, host: &str, user: &str) -> PublicReleaseRecord {
    let bytes = record(&r);
    let clean = sanitize_public_release_record(r, root, host, user);
    emit(
        "sanitize",
        &[&bytes, root.as_bytes(), host.as_bytes(), user.as_bytes()],
        Ok(record(&clean)),
    );
    clean
}
fn manifest(v: &str, d: &str) -> Result<ToolchainPackageManifest, String> {
    let m = build_toolchain_manifest(v, d);
    emit(
        "manifest",
        &[v.as_bytes(), d.as_bytes()],
        m.as_ref()
            .map(|m| {
                let entries: Vec<_> = m
                    .packages
                    .values()
                    .map(|p| {
                        (
                            &p.package_id,
                            &p.version,
                            p.tier as u32,
                            p.wave as u32,
                            &p.toolchain_uri,
                        )
                    })
                    .collect();
                (&m.toolchain_version, &m.toolchain_digest, entries).ms_bytes()
            })
            .map_err(Clone::clone),
    );
    m
}

fn declaration(schema: &ModuleSchema) {
    let name = export::package_short_name(&schema.package_id);
    let result = name
        .ok_or_else(|| format!("invalid package id {:?}", schema.package_id))
        .and_then(|id| {
            export::export_declaration_json(schema)
                .map(|text| (format!("{id}.json"), text).ms_bytes())
        });
    emit("prepare", &[&schema.ms_bytes()], result);
}

fn support() {
    use support::DeclaredSupportStatus::*;
    let mut bytes = Vec::new();
    let mut field = |text: &str| {
        bytes.extend_from_slice(format!("{:08x}", text.len()).as_bytes());
        bytes.extend_from_slice(text.as_bytes());
    };
    for row in build_full_host_support_table().unwrap().rows {
        field(&row.package_id);
        field(&row.provider);
        field(&row.slice);
        field(&(row.target as u32).to_string());
        match row.status {
            Supported { binding } => {
                field("0");
                field(&binding)
            }
            DeclaredRefusal { reason } => {
                field("1");
                field(&reason)
            }
        }
        if let Some(os) = row.min_os {
            field("1");
            field(&os)
        } else {
            field("0")
        }
        for pred in row.predicates {
            field("1");
            field(&pred.field);
            field(&pred.allowed_values.len().to_string());
            for value in pred.allowed_values {
                field(&value)
            }
        }
        field("0");
        field(&(row.receipt_class as u32).to_string());
        field(&row.target_schema_digest);
    }
    emit("support", &[], Ok(bytes));
}

include!("fixtures.inc");

fn main() {
    codecs();
    let roster: Vec<_> = all_roster_packages()
        .into_iter()
        .map(|p| (p.tier as u32, p.wave as u32, p.schema))
        .collect();
    emit("roster", &[], Ok(roster.ms_bytes()));
    let schemas = all_first_party_schemas();
    emit("schemas", &[], Ok(schemas.ms_bytes()));
    for s in &schemas {
        declaration(s);
    }
    for id in ["", "@exact/", "@exact/extra/path", "other\n\"\u{1f}"] {
        let mut s = schemas[0].clone();
        s.package_id = id.into();
        declaration(&s);
    }
    let mut invalid = schemas[0].clone();
    invalid.slices.clear();
    declaration(&invalid);
    support();
    harvested_manifest();
    drift_result();
    drift_fields();
    use RolloutWave::*;
    use RosterTier::*;
    for (i, t) in [Tier1A, Tier1B, GpuCore, Tier2].into_iter().enumerate() {
        emit("tier", &[&[i as u8]], Ok(serde_json::to_vec(&t).unwrap()));
    }
    for (i, t) in [Wave1B, Wave2, Wave3].into_iter().enumerate() {
        emit("wave", &[&[i as u8]], Ok(serde_json::to_vec(&t).unwrap()));
    }
    for (v, d) in [
        ("", "x".repeat(64)),
        ("\u{a0}\t\u{3000}", "c".repeat(64)),
        ("1", "c".repeat(63)),
        ("1", "c".repeat(65)),
        ("  v\n", "é".repeat(32)),
        ("v", "/".repeat(64)),
    ] {
        let _ = manifest(v, &d);
    }
    let mut state = 0x764a359bu32;
    let tokens = [
        "",
        "a",
        "b",
        "aa",
        "ab",
        "workspace",
        "host",
        "user",
        "<",
        "\0",
        "π",
        "🌱",
        "\n",
    ];
    let mut pick = || {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        tokens[(state as usize) % tokens.len()]
    };
    for i in 0..64 {
        let mut r = PublicReleaseRecord {
            app_id: "a".into(),
            release_compat_id: "ab".into(),
            toolchain_digest: "host".into(),
            artifact_digests: BTreeMap::from([("a".into(), "b".into())]),
            diagnostics: vec![],
        };
        if i != 0 {
            r.diagnostics = vec![
                String::new(),
                "aaaaa abba\nπ 🌱".into(),
                (0..20).map(|_| pick()).collect(),
            ];
        }
        let (a, b, c) = match i {
            1 => ("a", "workspace", "host"),
            2 => ("aa", "b", "π"),
            3 => ("", "", ""),
            _ => (pick(), pick(), pick()),
        };
        sanitize(r, a, b, c);
    }
}

include!("codec.inc");
fn codecs() {
    let mut inputs = samples();
    for (kind, raw) in [
        (0, r#""Tier1A""#),
        (1, r#"{"wave3":true}"#),
        (2, r#"["a","v","tier2","wave2","u",0]"#),
        (2, r#"["a","v","tier2",false,"u"]"#),
        (
            2,
            r#"{"package_id":"x","package_id":"y","version":"v","tier":"tier2","wave":"wave2","toolchain_uri":"u"}"#,
        ),
        (
            3,
            r#"["a","v",{"x":null,"x":["a","v","tier2","wave2","u"]}]"#,
        ),
        (4, r#"["a","b","c",[],[]]"#),
        (4, r#"["a","b","c",{},[false]]"#),
        (4, r#"["a","b","c",{"x":42},[]]"#),
        (4, r#"{}"#),
    ] {
        inputs.push((kind, raw.as_bytes().to_vec()));
    }
    inputs.push((4, vec![255]));
    inputs.push((
        3,
        serde_json::to_vec(&build_toolchain_manifest("0.3.0", &"c".repeat(64)).unwrap()).unwrap(),
    ));
    for (kind, s) in inputs {
        let tag = [kind as u8];
        if let Some((wire, canonical)) = codec_oracle(kind, &s) {
            emit("decode", &[&tag, &s], Ok(wire.clone()));
            emit("encode", &[&tag, &wire], Ok(canonical));
        } else {
            let hex: String = s.iter().map(|b| format!("{b:02x}")).collect();
            println!(
                "{}",
                serde_json::json!(["decode", [format!("{kind:02x}"), hex], -2, ""])
            );
        }
    }
}
