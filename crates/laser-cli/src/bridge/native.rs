//! @ref LLP 0034.002#certified-k-in-programs — closed module certification
//! for scripts. Native K projects check every reachable implementation.
use super::{Result, program::Scratch};
use crate::jstr;
use laser_ir::IrModule;
use laser_sunfish::SunfishCache;

#[derive(Default)]
pub(super) struct NativeChecks {
    visible: Vec<String>,
    // @ref LLP 0034.002#mixed-imports-in-k-callers — report successful
    // replay without publishing hidden provider signatures to scripts.
    pub(super) replayed_dependencies: usize,
}

impl NativeChecks {
    pub(super) fn prepare(&mut self, name: &str, m: &IrModule, guard_sums: bool) -> Result<()> {
        if m.functions.iter().all(|f| f.certify.is_empty()) {
            return Ok(());
        }
        if guard_sums {
            return Err(format!("{name}: --guard-sums is outside certified native code").into());
        }
        let bin = laser_verify::find_lean_check_bin()
            .ok_or_else(|| format!("{name}: native certification requires laser-lean-check"))?;
        let scratch = Scratch::new(&std::env::temp_dir())?;
        // Verify the exact entry-selected IR, keeping elision flags off the
        // copy that goes to the forced-check launcher emitter.
        let mask = SunfishCache::check_closed_module(&mut m.clone(), &bin, scratch.path())
            .map_err(|e| format!("{name}: {e}"))?;
        self.record(name, m, &mask);
        Ok(())
    }

    pub(super) fn record(&mut self, name: &str, m: &IrModule, mask: &laser_verify::LeanCheckMask) {
        // Don't publish private signatures, or infer claims on a wrapper
        // merely because it calls a certified helper.
        let exports = m
            .functions
            .iter()
            .filter(|f| f.export_abi && !f.certify.is_empty())
            .map(|f| {
                let c = f.certify;
                let claims = [
                    ("no_alloc", c.no_alloc),
                    ("no_trap", c.no_trap),
                    ("bounds_eliminated", c.bounds_eliminated),
                ]
                .into_iter()
                .filter(|(_, requested)| *requested)
                .map(|(key, _)| jstr(key))
                .collect::<Vec<_>>()
                .join(",");
                format!(
                    r#"{{"symbol":{},"obligations_proved":[{claims}]}}"#,
                    jstr(&f.name)
                )
            })
            .collect::<Vec<_>>()
            .join(",");
        self.visible.push(format!(
            r#"{{"module":{},"scope":"native_body_under_requires","runtime_checks":"retained","lean_approved_sites":{},"lean_total_sites":{},"exports":[{exports}]}}"#,
            jstr(name), mask.approved_sites, mask.total_sites
        ));
    }

    pub(super) fn field(&self) -> String {
        let mut fields = String::new();
        if !self.visible.is_empty() {
            fields = format!(r#","native_certification":[{}]"#, self.visible.join(","));
        }
        if self.replayed_dependencies != 0 {
            fields.push_str(&format!(
                r#","native_dependencies_replayed":{}"#,
                self.replayed_dependencies
            ));
        }
        fields
    }
}

// @ref LLP 0034.004#native-k-modules — launcher-specific code lives in
// its own translation unit. Public definitions keep their graph identities.
pub(super) struct Project {
    pub program: laser_ir::ProgramIr,
    pub sig: super::signatures::Sig,
    header: String,
    bin: std::path::PathBuf,
}

const PREFIX: &str = "laser_kernel_";

impl Project {
    pub(super) fn load(path: &std::path::Path, entry: &str) -> Result<Self> {
        let program = laser_ir::load_k_program(path)?;
        if let Some(d) = program.diagnostics.first() {
            return Err(format!("[{}] {}", d.code, d.message).into());
        }
        for m in &program.modules {
            super::check::diagnose(m, &program.k_sources[&m.name])
                .map_err(|e| super::check::in_file(&format!("{}.lsrk", m.name), e))?;
        }
        let root = program
            .modules
            .iter()
            .find(|m| Some(m.name.as_ref()) == path.file_stem())
            .ok_or("missing K entry module")?;
        let sig = super::signatures::project_entry(root, entry)?;
        let header = laser_emit_c::emit_c_header_with_prefix(root, PREFIX);
        let bin = laser_verify::find_lean_check_bin()
            .ok_or("native K projects require laser-lean-check")?;
        Ok(Self {
            program,
            sig,
            header,
            bin,
        })
    }

    fn report<'a>(&self, mask: impl Fn(usize) -> &'a laser_verify::LeanCheckMask) -> NativeChecks {
        let mut checks = NativeChecks::default();
        for (i, m) in self.program.modules.iter().enumerate() {
            if m.functions.iter().any(|f| !f.certify.is_empty()) {
                checks.record(&format!("{}.lsrk", m.name), m, mask(i));
            }
        }
        checks
    }

    pub(super) fn check(mut self) -> Result<NativeChecks> {
        let cache = SunfishCache::open_default()?;
        self.program.resolve_contract_calls();
        let masks = cache.check_program_lean(&mut self.program, &self.bin)?;
        Ok(self.report(|i| &masks[i]))
    }

    pub(super) fn compile(
        mut self,
        out: &std::path::Path,
        release: bool,
        launcher: &str,
        batch_workers: Option<usize>,
    ) -> Result<NativeChecks> {
        let cache = SunfishCache::open_default()?;
        let opt = if release { "-O3" } else { "-O0" };
        let policy = laser_sunfish::BuildPolicy {
            force_all_checks: true,
            ..Default::default()
        };
        let mut source = self
            .header
            .replace("#include \"laser_rt.h\"", laser_emit_c::LASER_RT_H);
        source.push_str(launcher);
        let stub = out.join("launcher.o");
        // @ref LLP 0034.004#launcher-scheduling — the private launcher
        // depends only on the checked entry signature and header. Join it
        // on every path, give graph errors priority and link only on success.
        let compile_stub = || laser_emit_c::compile_c_to_object(&source, &stub, opt, false);
        let objects = std::thread::scope(|scope| {
            let worker = std::thread::Builder::new().spawn_scoped(scope, compile_stub);
            let modules = cache.build_program_lean_with_replay(
                &mut self.program,
                opt,
                false,
                &self.bin,
                PREFIX,
                policy,
                batch_workers,
            );
            let launcher_result = match worker {
                Ok(handle) => handle.join().unwrap_or_else(|_| Err("launcher worker panicked".into())),
                Err(_) => compile_stub(),
            };
            let verified = modules?;
            launcher_result?;
            Ok::<_, String>(verified)
        })?;
        let checks = self.report(|i| &objects[i].1);
        let mut cmd = std::process::Command::new("clang");
        cmd.arg(stub);
        for (a, _) in &objects {
            cmd.arg(&a.obj_path);
        }
        cmd.args(["-lm", "-o"]).arg(out.join("program"));
        super::program::tool(&mut cmd, "K project linker")?;
        Ok(checks)
    }
}
