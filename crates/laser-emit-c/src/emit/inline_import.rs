//! @ref LLP 0046.022#second-review — emit from the provider's own
//! masked IR. Module-local function and record IDs never cross emitters.
use super::*;
use crate::inline_records::{CallTarget, check_record, collect};

pub struct ImportedRecord<'a> {
    provider: &'a IrModule,
    entry: &'a IrFunction,
    callers: BTreeMap<String, (&'a IrModule, usize)>,
    bodies: Vec<FnId>,
}

pub(crate) struct CopyData {
    pub(crate) roms: BTreeSet<(String, String, u32)>,
    pub(crate) literal_budget: usize,
}

pub struct CopyCost {
    pub checks_emitted: u32,
    pub checks_elided: u32,
    pub bytes: usize,
    pub rom_bytes: usize,
}

fn sites(m: &IrModule, name: &str) -> Result<usize, String> {
    let mut count = 0;
    for f in &m.functions {
        collect(&f.body, false, &mut |target, _| {
            match target {
                CallTarget::Imported(n) if n == name => count += 1,
                CallTarget::Tail(n) if n == name || n.strip_prefix("__modcall_") == Some(name) => {
                    return None;
                }
                _ => {}
            }
            Some(())
        })
        .ok_or("cannot analyze tail calls for imported inlining")?;
    }
    Ok(count)
}

fn compatible(row: &RecordDef, local: &RecordDef, provider: &str) -> bool {
    local.defining_mod.as_deref() == Some(provider)
        && row.defining_mod.is_none()
        && row.is_pub
        && row.name == local.name
        && row.size == local.size
        && row.align == local.align
        && row.ownership == local.ownership
        && row.layout_kind == local.layout_kind
        && row.fields.len() == local.fields.len()
        && row.fields.iter().zip(&local.fields).all(|(a, b)| {
            a.name == b.name
                && a.ty == b.ty
                && a.offset == b.offset
                && a.size == b.size
                && a.align == b.align
        })
}

impl<'a> ImportedRecord<'a> {
    pub fn select(program: &'a ProgramIr, name: &str) -> Result<Self, String> {
        if program.has_errors() || program.k_sources.len() != program.modules.len() {
            return Err("expected a checked native K program".into());
        }
        let origin = program
            .modules
            .iter()
            .flat_map(|m| &m.imported_fns)
            .find(|imp| imp.name == name)
            .ok_or_else(|| format!("no imported function {name}"))?;
        let provider = program
            .modules
            .iter()
            .find(|m| m.name == origin.module)
            .ok_or("missing native K provider")?;
        let entry = provider
            .functions
            .iter()
            .find(|f| f.export_abi && f.is_pub && f.name == name)
            .ok_or_else(|| format!("no public provider of {name}"))?;
        provider.validate_record_slots()?;
        let result = check_record(provider, entry)?;
        let row = provider.record(result);
        let mut callers = BTreeMap::new();
        let mut total = 0;
        for m in &program.modules {
            let mut imports = m.imported_fns.iter().filter(|imp| imp.name == name);
            let Some(imp) = imports.next() else { continue };
            m.validate_record_slots()?;
            if imports.next().is_some()
                || imp.module != provider.name
                || m.name == provider.name
                || !matches!(imp.ret_ty, Ty::Record(id) if compatible(row, m.record(id), &provider.name))
                || c_ty(entry.ret_ty, provider) != c_ty(imp.ret_ty, m)
                || imp.params.len() != entry.params.len()
                || imp
                    .params
                    .iter()
                    .zip(&entry.params)
                    .any(|((_, mode, ty, project), id)| {
                        let param = &entry.locals[id.0 as usize];
                        let same = if param.ty == entry.ret_ty {
                            *ty == imp.ret_ty
                        } else {
                            matches!(param.ty, Ty::Scalar(_) | Ty::Slice { .. }) && *ty == param.ty
                        };
                        !same || *mode != param.mode || *project != param.is_project
                    })
            {
                return Err(format!("incompatible import of {name} in {}", m.name));
            }
            let count = sites(m, name)?;
            if count != 0 {
                total += count;
                callers.insert(m.name.clone(), (m, count));
            }
        }
        if !(1..=8).contains(&total) {
            return Err(format!(
                "expected one to eight imported calls of {name}, found {total}"
            ));
        }
        let mut plan = Self {
            provider,
            entry,
            callers,
            bodies: vec![],
        };
        plan.visit(entry.id, &mut BTreeSet::new(), &mut 512)?;
        Ok(plan)
    }

    fn visit(
        &mut self,
        id: FnId,
        active: &mut BTreeSet<FnId>,
        budget: &mut usize,
    ) -> Result<(), String> {
        if self.bodies.contains(&id) {
            return Ok(());
        }
        if !active.insert(id) {
            return Err("recursive imported inline request".into());
        }
        let f = self.provider.func(id);
        if self.bodies.len() + active.len() > 16 || f.locals.len() > *budget {
            return Err("imported inline closure exceeds 16 functions or 512 locals".into());
        }
        *budget -= f.locals.len();
        let allowed =
            |ty| ty == self.entry.ret_ty || matches!(ty, Ty::Scalar(_) | Ty::Slice { .. });
        if ((f.is_pub || f.export_abi) && id != self.entry.id)
            || !f.requires.is_empty()
            || !f.ensures.is_empty()
            || f.facets.must_tail
            || !allowed(f.ret_ty)
            || !f.locals.iter().all(|l| allowed(l.ty))
        {
            return Err(format!(
                "{} needs private scalar or slice helpers and the one shared result",
                f.name
            ));
        }
        let mut children = BTreeSet::new();
        collect(&f.body, false, &mut |target, _| match target {
            CallTarget::Imported(_) | CallTarget::Tail(_) => None,
            CallTarget::Local(child) => {
                children.insert(child);
                Some(())
            }
        })
        .ok_or("imported inline body contains a tail call or another import")?;
        for child in children {
            self.visit(child, active, budget)?;
        }
        active.remove(&id);
        self.bodies.push(id);
        Ok(())
    }

    pub fn provider(&self) -> &str {
        &self.provider.name
    }

    pub fn modules(&self) -> BTreeSet<String> {
        self.callers.keys().cloned().collect()
    }

    pub fn call_counts(&self) -> impl Iterator<Item = (&str, usize)> {
        self.callers
            .iter()
            .map(|(name, (_, n))| (name.as_str(), *n))
    }

    pub fn emit(
        &self,
        module: &str,
        prefix: &str,
        force: bool,
    ) -> Result<(EmittedBundle, CopyCost), String> {
        let &(caller, _) = self.callers.get(module).ok_or("not an importing module")?;
        if !is_valid_symbol_prefix(prefix) {
            return Err("invalid symbol prefix".into());
        }
        // The runtime, generated local variables and type macros never
        // use these stems. Pick a different first letter from every
        // ordinary function and ROM, even with a one-character prefix.
        let private = if prefix.starts_with('K') {
            "ZkCopied_"
        } else {
            "KkCopied_"
        };
        if caller.records.iter().any(|r| r.name.starts_with(private))
            || caller.sums.iter().any(|s| s.name.starts_with(private))
        {
            return Err("type name conflicts with private inlining prefix".into());
        }
        let options = |pfx: &str| EmitOptions {
            force_all_checks: force,
            symbol_prefix: pfx.into(),
            external_rt_h: true,
            ..Default::default()
        };
        let mut copy = CEmitter::new(self.provider, options(private));
        let data_limit = (64 << 10) / self.callers.len();
        copy.copied_data = Some(CopyData {
            roms: BTreeSet::new(),
            literal_budget: data_limit,
        });
        copy.inline_records.insert(self.entry.id);
        // Postorder. A callee is defined before every use. Keeping
        // export_abi intact preserves checks conditional on that flag.
        let byte_limit = (1 << 20) / self.callers.len();
        for &id in &self.bodies {
            copy.emit_fn_def(self.provider.func(id));
            if copy.c.len() > byte_limit {
                return Err("imported inline fragments exceed 1 MiB".into());
            }
        }
        copy.check_bindings()?;
        let mut text = String::from(
            "#if !defined(__clang__) && !defined(__GNUC__)\n#error Imported inlining needs always_inline support\n#endif\n",
        );
        crate::ffi::guard_width(&mut text, self.provider);
        let data = copy.copied_data.take().unwrap();
        let mut rom_bytes = data_limit - data.literal_budget;
        for (owner, name, len) in data.roms {
            if owner != self.provider.name {
                return Err("foreign ROM in imported inline body".into());
            }
            let Some(ConstDef {
                value: ConstVal::RomBytes(bytes),
                is_pub: false,
                ..
            }) = self.provider.consts.iter().find(|c| c.name == name)
            else {
                return Err(format!("expected a private byte constant {name}"));
            };
            rom_bytes += bytes.len().max(1);
            if bytes.len() != len as usize || rom_bytes > data_limit {
                return Err("inconsistent or oversized ROM in imported inline body".into());
            }
            let symbol = format!("{}_{name}", crate::ffi::module_tag("rom", &owner));
            if self
                .bodies
                .iter()
                .any(|&id| self.provider.func(id).name == symbol)
            {
                return Err("copied ROM name conflicts with a copied function".into());
            }
            write!(
                text,
                "static const uint8_t {private}{symbol}[{}] = {{",
                bytes.len().max(1)
            )
            .unwrap();
            if bytes.is_empty() {
                text.push('0');
            } else {
                for b in bytes {
                    write!(text, "{b}u,").unwrap();
                }
            }
            text.push_str("};\n");
        }
        if text.len() + copy.c.len() > byte_limit {
            return Err("imported inline fragments exceed 1 MiB".into());
        }
        text.push_str(&copy.c);
        let mut unit = CEmitter::new(caller, options(prefix));
        unit.uses_numeric = copy.uses_numeric;
        unit.uses_sqrt = copy.uses_sqrt;
        unit.uses_remainder = copy.uses_remainder;
        unit.uses_portable_scalar = copy.uses_portable_scalar;
        let mut bindings = BTreeMap::new();
        for imp in &caller.imported_fns {
            let pfx = if imp.module == self.provider.name && imp.name == self.entry.name {
                private
            } else {
                prefix
            };
            if bindings
                .insert(imp.name.as_str(), ImportAbi::Native(pfx))
                .is_some()
            {
                return Err(format!("ambiguous imported function {}", imp.name));
            }
        }
        unit.bindings = Some(bindings);
        unit.emit_unit(Some((&self.entry.name, &text)));
        unit.check_bindings()?;
        Ok((
            unit.bundle(&[]),
            CopyCost {
                checks_emitted: copy.checks_emitted,
                checks_elided: copy.checks_elided,
                bytes: text.len(),
                rom_bytes,
            },
        ))
    }
}
