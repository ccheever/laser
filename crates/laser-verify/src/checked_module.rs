//! @ref LLP 0036.005#revised-trial — borrow the exact masked IR, witness
//! ranges and verdict together. Only the configured Lean checker (trusted)
//! can supply the mask. The caller provides a fresh private scratch file.
use crate::{
    ClauseVerdict, LeanCheckMask, WitnessDiagTable, build_module_lsrw_with_diags,
    contracts::{CertificationFailure, strict_failures},
    lean_mask::apply_lean_mask_counted,
    run_lean_check,
};
use laser_ir::{IrFunction, IrModule};
use laser_syntax::compact::{AsmVariant, SourceMap};
use std::{borrow::Cow, collections::BTreeMap, path::Path};

mod forward;
pub use forward::{ContractFrame, ReturnProof};

type Dependencies = Vec<(String, String)>;
type GraphHashes = fn(&IrModule, &[(String, String)]) -> (String, String);

/// @ref LLP 0046.023#revision — exact witness replay is mandatory
/// for *all* modules used for checked instruction selection. Unrelated
/// APIs cannot construct a checked selection from an unbound mask.
pub struct BoundModule<'a> {
    module: IrModule,
    source: Cow<'a, str>,
    dependencies: Dependencies,
    interface: String,
    variants: Vec<laser_syntax::compact::AsmVariant>,
    ir_hash: String,
    mask: LeanCheckMask,
    witness: String,
    verdict: String,
    returns: Vec<ReturnProof>,
    origins: SourceMap,
    residuals: Vec<(crate::LeanResidualDiag, Option<usize>)>,
}

impl<'a> BoundModule<'a> {
    // @ref LLP 0046.025#revision — keep the entire declaration list and
    // elaborated body together. A client cannot drop an unselected
    // declaration or attach a different list after portable replay.
    pub fn check(
        name: &str,
        source: &'a str,
        bin: &Path,
        file: &Path,
        hashes: fn(&IrModule, &str) -> (String, String),
    ) -> Result<Self, String> {
        use laser_syntax::compact::{has_native_import, lower_selection_mapped};
        if has_native_import(source) {
            return Err("expected standalone K without imports".into());
        }
        let (beam, variants, map) = lower_selection_mapped(source)?;
        let module = laser_ir::elaborate_k(name, &beam, &[], None).0;
        if module.has_errors() {
            return Err(module
                .diagnostics
                .iter()
                .map(|d| format!("{} {}", d.code, d.message))
                .collect::<Vec<_>>()
                .join("\n"));
        }
        if !module.functions.iter().any(|f| f.export_abi) {
            return Err("expected an exported entry".into());
        }
        let (ir_hash, spec_hash) = hashes(&module, &beam);
        Self::replay(
            module,
            (Cow::Borrowed(source), map, variants),
            bin,
            file,
            (ir_hash, spec_hash),
            vec![],
            None,
        )
    }

    // @ref LLP 0049.009.001#revision — read and elaborate one closure here.
    // No client-provided IR, variant lists or detached masks.
    pub fn check_graph(
        entry: &Path,
        bin: &Path,
        dir: &Path,
        hashes: GraphHashes,
    ) -> Result<Vec<BoundModule<'static>>, String> {
        let (mut program, mut alternatives) = laser_ir::load_k_selection(entry)?;
        if program.has_errors() {
            let mut errors = program
                .diagnostics
                .iter()
                .map(|d| format!("{} {}", d.code, d.message))
                .collect::<Vec<_>>();
            for m in &program.modules {
                for d in &m.diagnostics {
                    let line = program.k_sources[&m.name]
                        .row_at(d.span.start)
                        .map_or(0, |o| o.line);
                    errors.push(format!(
                        "{}.lsrk: K line {line}: {} {}",
                        m.name, d.code, d.message
                    ));
                }
            }
            return Err(errors.join("\n"));
        }
        if !program.modules.iter().any(|m| {
            Some(m.name.as_ref()) == entry.file_stem() && m.functions.iter().any(|f| f.export_abi)
        }) {
            return Err("expected an exported entry".into());
        }
        let mut interfaces = BTreeMap::<String, String>::new();
        let mut result = Vec::new();
        for (module, deps) in program.modules.iter().cloned().zip(program.direct_deps) {
            let name = module.name.clone();
            let mut map = program.k_sources.remove(&name).ok_or("missing K source")?;
            let source = Cow::Owned(std::mem::take(&mut map.source));
            let variants = alternatives
                .remove(&name)
                .ok_or("missing declaration list")?;
            let dependencies = deps
                .into_iter()
                .map(|dep| {
                    let hash = interfaces.get(&dep).ok_or("unverified dependency")?;
                    Ok::<_, String>((dep, hash.clone()))
                })
                .collect::<Result<Vec<_>, _>>()?;
            let identity = hashes(&module, &dependencies);
            let path = dir.join(format!("{name}.lsrw"));
            let verified = BoundModule::replay(
                module,
                (source, map, variants),
                bin,
                &path,
                identity,
                dependencies,
                Some(forward::Graph {
                    originals: &program.modules,
                    prior: &result,
                    hashes,
                }),
            )
            .map_err(|e| format!("{name}.lsrk: {e}"))?;
            interfaces.insert(name, verified.interface.clone());
            result.push(verified);
        }
        Ok(result)
    }

    pub fn dependencies(&self) -> &[(String, String)] {
        &self.dependencies
    }

    pub fn interface(&self) -> &str {
        &self.interface
    }

    pub fn k_line(&self, offset: u32) -> Option<usize> {
        self.origins.row_at(offset).map(|o| o.line)
    }

    pub fn return_proofs(&self) -> &[ReturnProof] {
        &self.returns
    }

    fn replay(
        mut module: IrModule,
        (source, map, variants): (Cow<'a, str>, SourceMap, Vec<AsmVariant>),
        bin: &Path,
        file: &Path,
        (ir_hash, spec_hash): (String, String),
        dependencies: Dependencies,
        graph: Option<forward::Graph<'_>>,
    ) -> Result<Self, String> {
        use crate::lean_mask::{LeanInput, bound_mask};
        let (witness, total_sites, table) =
            build_module_lsrw_with_diags(&module, &ir_hash, &spec_hash);
        std::fs::write(file, &witness).map_err(|e| e.to_string())?;
        let input = LeanInput {
            path: file.into(),
            witness,
            total_sites,
        };
        let (mask, witness, verdict) = bound_mask(&mut module, bin, input)?;
        let failures = strict_failures(&module, &mask);
        if !failures.is_empty() {
            return Err(format!(
                "Lean certification failed: {}",
                failures[0].message()
            ));
        }
        // Certification and cutpoints do not include postconditions.
        // Require every source clause, even in an unselected helper.
        let mut returns = vec![];
        for f in &module.functions {
            if f.ensures.is_empty() {
                continue;
            }
            if let Err((index, e)) = check_coverage(&table, &mask, f.id.0, f.ensures.len()) {
                let refuse = format!("{} failed ensures: {e}", f.name);
                let Some(ref project) = graph else {
                    return Err(refuse);
                };
                if !index.is_some_and(|i| {
                    table.clause_verdict(&mask, f.id.0, i) == ClauseVerdict::Unproved
                }) {
                    return Err(refuse);
                }
                let proof = project
                    .prove(
                        (&module.name, &map),
                        f.id,
                        (&ir_hash, &spec_hash),
                        &variants,
                        bin,
                        file,
                    )
                    .map_err(|err| format!("{refuse} (return replay: {err})"))?;
                returns.push(proof);
            }
        }
        // @ref LLP 0049.008#proposal — report only after applying the
        // bound mask. Synthetic gaps have no source attribution.
        let residuals = crate::reconcile_lean_residuals(&module, &table, &mask)
            .into_iter()
            .map(|r| {
                let line = map.row_at(r.span.start).map(|o| o.line);
                (r, line)
            })
            .collect();
        Ok(Self {
            residuals,
            origins: map,
            returns,
            dependencies,
            interface: spec_hash,
            source,
            variants,
            ir_hash,
            module,
            mask,
            witness,
            verdict,
        })
    }
    pub fn residuals(&self) -> &[(crate::LeanResidualDiag, Option<usize>)] {
        &self.residuals
    }
    pub fn witness(&self) -> &str {
        &self.witness
    }
    pub fn verdict(&self) -> &str {
        &self.verdict
    }

    pub fn source(&self) -> &str {
        &self.source
    }
    pub fn variants(&self) -> &[laser_syntax::compact::AsmVariant] {
        &self.variants
    }
    pub fn ir_hash(&self) -> &str {
        &self.ir_hash
    }
    pub fn module(&self) -> &IrModule {
        &self.module
    }
    pub fn mask(&self) -> &LeanCheckMask {
        &self.mask
    }
}

pub struct CheckedModule<'a> {
    module: &'a IrModule,
    table: WitnessDiagTable,
    mask: LeanCheckMask,
    failures: Vec<CertificationFailure>,
}

impl<'a> CheckedModule<'a> {
    pub fn check(
        module: &'a mut IrModule,
        bin: &Path,
        file: &Path,
        ir_hash: &str,
        spec_hash: &str,
    ) -> Result<Self, String> {
        let (witness, total, table) = build_module_lsrw_with_diags(module, ir_hash, spec_hash);
        std::fs::write(file, witness).map_err(|e| e.to_string())?;
        // @ref LLP 0041.004#artifact-identity — a target-sized owner
        // needs the exact echoed witness, even with zero approved sites.
        let mask = if module.pointer_width.is_some() {
            crate::lean_mask::replay_sized(module, bin, file, ir_hash, spec_hash)?
        } else {
            let mask = run_lean_check(bin, file, total, None)?;
            apply_lean_mask_counted(module, &mask)?;
            mask
        };
        let failures = strict_failures(module, &mask);
        Ok(Self {
            module,
            table,
            mask,
            failures,
        })
    }

    pub fn module(&self) -> &'a IrModule {
        self.module
    }
    pub fn mask(&self) -> &LeanCheckMask {
        &self.mask
    }
    pub fn failures(&self) -> &[CertificationFailure] {
        &self.failures
    }

    /// An explanation on failure. A source clause index is zero-based.
    pub fn check_results(&self, f: &IrFunction) -> Result<(), (Option<usize>, String)> {
        if !self.failures.is_empty() || !self.module.functions.iter().any(|x| std::ptr::eq(x, f)) {
            return Err((
                None,
                "expected a certified function from this module".into(),
            ));
        }
        check_coverage(&self.table, &self.mask, f.id.0, f.ensures.len())
    }
}

fn check_coverage(
    table: &WitnessDiagTable,
    mask: &LeanCheckMask,
    id: u32,
    count: usize,
) -> Result<(), (Option<usize>, String)> {
    let invalid = || {
        (
            None,
            "incomplete or inconsistent Lean result coverage".into(),
        )
    };
    let mut end = 0;
    for i in 0..count {
        let status = table.clause_verdict(mask, id, i);
        if status != ClauseVerdict::Proved {
            return Err((Some(i), format!("ensures #{} is {status:?}", i + 1)));
        }
        let range = &table.postconditions[&(id, i)];
        if range.start != end || range.is_empty() {
            return Err(invalid());
        }
        end = range.end;
    }
    let mut matches = mask.fn_masks.iter().filter(|f| f.fn_id == id);
    let row = matches.next().ok_or_else(invalid)?;
    let mut indices = row.certified_ens.clone();
    indices.sort_unstable();
    if matches.next().is_some()
        || !row.cutpoints_ok
        || indices.into_iter().map(|i| i as usize).ne(0..end)
    {
        return Err(invalid());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::LeanFnMask;

    #[test]
    fn equality_needs_both_halves_once_on_the_right_function() {
        let mut table = WitnessDiagTable::default();
        table.postconditions.insert((7, 0), 0..2);
        let row = LeanFnMask {
            fn_id: 7,
            cutpoints_ok: true,
            approved_sites: vec![],
            certified_ens: vec![1, 0],
        };
        let mut m = LeanCheckMask {
            fn_masks: vec![row.clone()],
            total_sites: 0,
            approved_sites: 0,
        };
        assert!(check_coverage(&table, &m, 7, 1).is_ok());
        assert!(check_coverage(&table, &m, 7, 2).is_err());
        assert!(check_coverage(&table, &m, 8, 1).is_err());
        m.fn_masks.push(row.clone());
        assert!(check_coverage(&table, &m, 7, 1).is_err());
        m.fn_masks.pop();
        m.fn_masks[0].cutpoints_ok = false;
        assert!(check_coverage(&table, &m, 7, 1).is_err());
        m.fn_masks[0] = row;
        for ids in [vec![0], vec![1], vec![0, 1, 2], vec![0, 0, 1], vec![]] {
            m.fn_masks[0].certified_ens = ids;
            assert!(check_coverage(&table, &m, 7, 1).is_err());
        }
        table.postconditions.insert((7, 0), 0..0);
        assert!(check_coverage(&table, &m, 7, 1).is_err());
    }
}
