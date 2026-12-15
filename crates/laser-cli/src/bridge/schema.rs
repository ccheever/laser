//! @ref LLP 0034.002#replace-a-fragile-dependency — one typed API for both
//! directions. A digest identifies trusted build artifacts, never their author.
use super::{
    NativeChecks, Result,
    records::{FLAG, Wire},
    signatures::Sig,
};
use crate::jstr;
use laser_sunfish::blake3_hex;
use std::{fs, path::Path};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Buffers {
    #[default]
    Snapshot,
    Loan,
}
impl Buffers {
    pub fn parse(arg: &str) -> Result<Self> {
        match arg {
            "--buffers=snapshot" => Ok(Self::Snapshot),
            "--buffers=loan" => Ok(Self::Loan),
            _ => Err("expected --buffers=snapshot or --buffers=loan".into()),
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Snapshot => "snapshot",
            Self::Loan => "loan",
        }
    }
}

// Include the compiler and all linkable dependencies. Other files, including
// editor declarations, are outside the runtime capability.
pub(super) fn runtime(sdk: &Path) -> Result<String> {
    let mut files = vec!["ibex3c".to_owned()];
    for dir in ["", "deps"] {
        for entry in fs::read_dir(sdk.join(dir))? {
            let name = entry?
                .file_name()
                .into_string()
                .map_err(|_| "invalid SDK file name")?;
            if name.ends_with(".rlib") {
                files.push(if dir.is_empty() {
                    name
                } else {
                    format!("deps/{name}")
                });
            }
        }
    }
    files.sort();
    let mut data = Vec::new();
    for file in files {
        data.extend_from_slice(file.as_bytes());
        data.push(0);
        data.extend_from_slice(&laser_sunfish::blake3_hash(&fs::read(sdk.join(file))?));
    }
    Ok(blake3_hex(&data))
}

pub(super) fn validate_loan(id: &str) -> Result<()> {
    if option_env!("LASER_AUDITED_IBEX_DIGEST") != Some(id) {
        return Err(format!("loan profile unavailable for Ibex SDK {id}. This compiler needs a matching audited SDK.").into());
    }
    Ok(())
}

#[derive(Default)]
pub(super) struct Schema {
    symbols: Vec<String>,
    extended: bool,
    multiple_views: bool,
}

impl Wire {
    fn schema(&self, result: bool) -> String {
        match self {
            Self::U32 => jstr("u32"),
            Self::Bool => jstr("bool"),
            Self::Bytes => jstr("u8[]"),
            Self::Record(s) => {
                let passing = if result {
                    "out_ptr"
                } else if s.indirect() {
                    "const_ptr"
                } else {
                    "by_value"
                };
                let def = s.layout();
                let fields = def
                    .fields
                    .iter()
                    .map(|f| {
                        format!(
                            r#"{{"name":{},"type":"{}","offset":{}}}"#,
                            jstr(&f.name),
                            if f.ty == FLAG { "bool" } else { "u32" },
                            f.offset
                        )
                    })
                    .collect::<Vec<_>>()
                    .join(",");
                format!(
                    r#"{{"record":{},"mode":"value","native_passing":"{passing}","fields":[{fields}],"size":{},"align":{}}}"#,
                    jstr(&s.name),
                    def.size,
                    def.align
                )
            }
        }
    }
}

impl Schema {
    pub fn add(&mut self, module: &str, kind: &str, sigs: &[Sig], mode: Buffers) {
        let kernel = kind == "kernel";
        let lifetime = if kernel {
            "borrowed-call"
        } else if mode == Buffers::Loan {
            "readonly-turn"
        } else {
            "owned-copy"
        };
        for sig in sigs {
            self.multiple_views |= sig.byte_indices().nth(1).is_some();
            self.extended |= sig.ret != Wire::U32
                || sig
                    .params
                    .iter()
                    .any(|(_, t)| !matches!(t, Wire::U32 | Wire::Bytes));
            let params = sig
                .params
                .iter()
                .map(|(name, ty)| {
                    if *ty == Wire::Bytes {
                        format!(
                            r#"{{"name":{},"type":"u8[]","mode":"{lifetime}"}}"#,
                            jstr(name)
                        )
                    } else {
                        format!(r#"{{"name":{},"type":{}}}"#, jstr(name), ty.schema(false))
                    }
                })
                .collect::<Vec<_>>()
                .join(",");
            let effects = if kernel { "no_gc" } else { "may_enter_script" };
            self.symbols.push(format!(r#"{{"module":{},"symbol":{},"kind":"{kind}","params":[{params}],"result":{},"effects":"{effects}"}}"#,jstr(module),jstr(&sig.name),sig.ret.schema(true)));
        }
    }
    pub fn json(&self, mode: Buffers, checks: &NativeChecks) -> String {
        let symbols = self.symbols.join(",");
        let abi = if self.multiple_views { 3 } else if self.extended { 2 } else { 1 };
        let bits = usize::BITS;
        let mode = mode.name();
        format!(
            r#"{{"abi":{abi},"buffers":"{mode}","failure":"Fault","u32":"finite integers 0..4294967295, -0 becomes 0","layout":"ptr{bits},u32","symbols":[{symbols}]{}}}"#,
            checks.field()
        )
    }
}

fn digest(out: &Path, item: &str) -> Result<String> {
    Ok(blake3_hex(&fs::read(out.join(item))?))
}

fn manifest(out: &Path, archive: bool, runtime: &str) -> Result<String> {
    let mut files = vec!["laser-api.json", "main.ibc", "bridge.rs"];
    if archive {
        files.push("liblaser_bridge.a");
    }
    if out.join("launcher.rs").is_file() {
        files.push("launcher.rs");
    }
    let mut hashes = Vec::new();
    for name in files {
        hashes.push(format!(r#""{name}":"{}""#, digest(out, name)?));
    }
    Ok(format!(
        r#"{{"version":1,"ibex":"{runtime}","blake3":{{{}}}}}"#,
        hashes.join(",")
    ))
}

pub(super) struct Seal {
    archive: bool,
    runtime: String,
    digest: String,
}
impl Seal {
    pub fn recheck(out: &Path, expected: &str) -> Result<()> {
        let sdk =
            super::program::sdk().ok_or("set LASER_IBEX_SDK to the Ibex3 release directory")?;
        let seal = Self {
            runtime: runtime(&sdk)?,
            digest: expected.to_owned(),
            archive: true,
        };
        seal.check(out)?;
        Ok(())
    }

    pub fn create(out: &Path, archive: bool, runtime: String) -> Result<Self> {
        let data = manifest(out, archive, &runtime)?;
        let digest = blake3_hex(data.as_bytes());
        fs::write(out.join("laser-bundle.json"), data)?;
        Ok(Self {
            archive,
            runtime,
            digest,
        })
    }
    pub fn check(&self, out: &Path) -> Result<&str> {
        let material = manifest(out, self.archive, &self.runtime)?;
        if digest(out, "laser-bundle.json")? != self.digest
            || blake3_hex(material.as_bytes()) != self.digest
        {
            return Err("mixed Laser artifacts, rebuild the complete graph".into());
        }
        Ok(&self.digest)
    }
}

// Embed the expected hash in the generated adapter. Check it before the VM
// can evaluate module initializers. Raw binding generation remains unsealed.
pub(super) fn bind(out: &Path, host: &mut String, mode: Buffers, sealed: bool) -> Result<()> {
    host.push_str(&format!(
        "\nconst LOAN: bool = {};\n",
        mode == Buffers::Loan
    ));
    if sealed {
        let expected = digest(out, "main.ibc")?;
        let hash = include_str!("../../../laser-sunfish/src/blake3.rs");
        host.push_str(&format!("mod digest {{\n{hash}\n}}\n"));
        host.push_str(&format!(
            "fn matches_program(b:&[u8])->bool{{digest::blake3_hex(b)=={expected:?}}}\n"
        ));
    } else {
        host.push_str("fn matches_program(_:&[u8])->bool{true}\n");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mixed_graphs_reject_every_bound_artifact() {
        let out = std::env::temp_dir().join(format!("laser-manifest-{}", std::process::id()));
        fs::create_dir(&out).unwrap();
        let files = [
            "laser-api.json",
            "main.ibc",
            "launcher.rs",
            "bridge.rs",
            "liblaser_bridge.a",
        ];
        for file in files {
            fs::write(out.join(file), file).unwrap();
        }
        let seal = Seal::create(&out, true, "test".to_string()).unwrap();
        for file in files {
            assert!(seal.check(&out).is_ok());
            fs::write(out.join(file), "other").unwrap();
            assert!(seal.check(&out).is_err());
            fs::write(out.join(file), file).unwrap();
        }
        fs::write(out.join("laser-bundle.json"), "old").unwrap();
        assert!(seal.check(&out).is_err());
        fs::remove_dir_all(out).unwrap();
    }
}
