//! @ref LLP 0035.002#opt-in-bitcode-archives — standalone experiment.
//! Native objects and bitcode have different consumers. Never admit these
//! archives to Sunfish or publish them separately from their bindings.
use std::ffi::OsStr;
use std::fs;
use std::path::Path;
use std::process::Command;

pub(crate) fn requested(args: &[String]) -> bool {
    args.iter()
        .any(|s| s.starts_with("--thin-lto") || s.starts_with("--inline-export"))
}

fn identify(program: &str, arg: &str) -> Result<String, String> {
    let out = Command::new(program)
        .arg(arg)
        .output()
        .map_err(|e| format!("ThinLTO needs {program} on PATH: {e}"))?;
    let text = String::from_utf8_lossy(&out.stdout);
    let label = text.lines().map(str::trim).find(|line| {
        if arg == "--version" {
            line.contains("version")
        } else {
            !line.is_empty()
        }
    });
    match label {
        Some(s) if out.status.success() && !s.chars().any(char::is_control) => Ok(s.into()),
        _ => Err(format!(
            "cannot identify {program} for ThinLTO. Use a compatible LLVM toolchain or omit --thin-lto"
        )),
    }
}

pub(crate) struct Bundle<'a> {
    pub(crate) parent: &'a Path,
    dir: &'a Path,
    archive: &'a OsStr,
    compiler: String,
    archiver: String,
    target: String,
}

const TRUST: &str = "Lean checks portable IR only. Native compilation and the consumer's LTO linker remain trusted.";

impl<'a> Bundle<'a> {
    pub(crate) fn new(dir: &'a Path, archive: &'a Path) -> Result<Self, String> {
        let parent = dir
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        if dir.file_name().is_none() || archive.parent() != Some(dir) {
            return Err("--thin-lto needs --static-lib DIR/libNAME.a inside --emit-abi DIR".into());
        }
        let archive = archive.file_name().ok_or("missing archive name")?;
        if dir.try_exists().map_err(|e| e.to_string())?
            && (!dir.is_dir()
                || dir.is_symlink()
                || fs::read_dir(dir)
                    .map_err(|e| e.to_string())?
                    .next()
                    .is_some())
        {
            return Err("--thin-lto needs a new or empty --emit-abi directory. Existing outputs were not changed".into());
        }
        Ok(Self {
            parent,
            dir,
            archive,
            compiler: identify("clang", "--version")?,
            target: identify("clang", "-print-effective-triple")?,
            archiver: identify("llvm-ar", "--version")?,
        })
    }

    pub(crate) fn provenance(&self) -> String {
        format!(
            "ThinLTO archive. {TRUST}\n// {} / {} / {} / {}",
            self.compiler,
            self.target,
            self.archiver,
            laser_emit_c::cc_driver::thin_flags()
        )
    }

    pub(crate) fn json(&self) -> String {
        use crate::jstr;
        format!(
            ",\"object_format\":\"llvm-thinlto\",\"archive\":{},\"clang\":{},\"llvm_ar\":{},\"target\":{},\"flags\":{},\"trust\":{}",
            jstr(&self.archive.to_string_lossy()),
            jstr(&self.compiler),
            jstr(&self.archiver),
            jstr(&self.target),
            jstr(&laser_emit_c::cc_driver::thin_flags()),
            jstr(TRUST)
        )
    }

    pub(crate) fn publish(&self, stage: &Path, module: &str, object: &Path) -> Result<(), String> {
        // The final rename is the only publication step. The witness, temporary
        // object and binding-check metadata stay outside the output directory.
        let io = |e: std::io::Error| format!("publishing ThinLTO bundle: {e}");
        let bundle = stage.join("bundle");
        fs::create_dir(&bundle).map_err(io)?;
        let archive = bundle.join(self.archive);
        let ar = |mode: &str, arg: &OsStr| -> Result<Vec<u8>, String> {
            let out = Command::new("llvm-ar")
                .arg(mode)
                .arg(&archive)
                .arg(arg)
                .output()
                .map_err(io)?;
            if !out.status.success() {
                return Err(format!(
                    "llvm-ar {mode} failed. Use compatible clang and llvm-ar or omit --thin-lto. {}",
                    String::from_utf8_lossy(&out.stderr)
                ));
            }
            Ok(out.stdout)
        };
        ar("rcsD", object.as_os_str())?;
        if ar("p", object.file_name().ok_or("missing object name")?)?
            != fs::read(object).map_err(io)?
        {
            return Err("llvm-ar did not preserve the ThinLTO object".into());
        }
        for file in [
            "laser_rt.h".to_string(),
            format!("{module}.c"),
            format!("{module}.h"),
            format!("{module}.rs"),
        ] {
            fs::rename(stage.join(&file), bundle.join(file)).map_err(io)?;
        }
        fs::rename(bundle, self.dir).map_err(io)
    }
}
