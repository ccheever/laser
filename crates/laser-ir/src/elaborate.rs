//! Total CST/AST → Stratified ANF `TypedIR` elaborator with Hazelnut `Hole`/`ErrorWrap` recovery
//! and pre-monomorphization named-argument enforcement (`LLP 0011.000 §1.3, §3`).
//!
//! @ref LLP 0011.000#3-canonical-typedir--hazelnut-total-elaboration — total elaboration

use std::collections::{BTreeMap, BTreeSet};

use laser_syntax::{FacetItem, FileAst, FnDecl, Item, ParamMode, RecordKind, Span, TypeExpr};

use crate::ir::*;
use crate::loan_ends::Groups;
use crate::module_graph::ModuleInterface;
use crate::types::*;

/// Elaborate a standalone Beam source string into a checked `IrModule`.
pub fn elaborate_source(module_name: &str, src: &str) -> IrModule {
    elaborate_for_width(module_name, src, None)
}

/// A missing selection keeps portable source independent of host width.
pub fn elaborate_for_width(module_name: &str, src: &str, width: Option<PointerWidth>) -> IrModule {
    elaborate_inner(module_name, src, &[], false, width, None, false).0
}

/// @ref LLP 0041.005#closed-calls — K has no implicit host providers.
/// Preserve the frontend choice through aliases and script entry points.
pub fn elaborate_k(
    name: &str,
    src: &str,
    imports: &[(ModuleInterface, Vec<String>, Span)],
    width: Option<PointerWidth>,
) -> (IrModule, BTreeSet<String>) {
    elaborate_inner(name, src, imports, true, width, None, false)
}

/// @ref LLP 0043.039.001#resolved-arguments — check explicit edits on
/// the generated K prefix, before converting arguments to runtime modes.
pub fn elaborate_joined_k(name: &str, k: &str, beam: &str, width: Option<PointerWidth>) -> IrModule {
    let source = format!("{k}\n{beam}");
    elaborate_inner(name, &source, &[], true, width, Some(k.len() as u32), false).0
}

/// Elaborate a Beam module against imported `.lsri` interfaces, returning the checked `IrModule`
/// plus the set of actually referenced imported symbol names (for unused-import enforcement).
pub fn elaborate_source_with_imports(
    module_name: &str,
    src: &str,
    imports: &[(ModuleInterface, Vec<String>, Span)],
) -> (IrModule, BTreeSet<String>) {
    elaborate_module(module_name, src, imports, false)
}

pub(crate) fn elaborate_module(
    module_name: &str,
    src: &str,
    imports: &[(ModuleInterface, Vec<String>, Span)],
    k_imports: bool,
) -> (IrModule, BTreeSet<String>) {
    elaborate_inner(module_name, src, imports, k_imports, None, None, k_imports)
}

fn elaborate_inner(
    module_name: &str,
    src: &str,
    imports: &[(ModuleInterface, Vec<String>, Span)],
    k_imports: bool,
    width: Option<PointerWidth>,
    joined_k_end: Option<u32>,
    native_graph: bool,
) -> (IrModule, BTreeSet<String>) {
    let parsed = laser_syntax::parse(src);
    let mut diags: Vec<Diagnostic> = parsed
        .errors
        .into_iter()
        .map(|e| Diagnostic {
            code: e.code,
            severity: Severity::Error,
            span: e.span,
            message: e.message,
            hint: e.hint,
        })
        .collect();

    let mut elab = Elaborator::new(module_name, src, &mut diags);
    elab.k_imports = k_imports;
    elab.joined_k_end = joined_k_end;
    elab.target = width;
    elab.seed_imports(imports);
    let mut module = elab.elaborate_file(&parsed.ast);
    let used = std::mem::take(&mut elab.used_imports);
    crate::shared_records::check(&mut module, imports);
    // @ref LLP 0043.027.000#checked-plan — no body rewrites between
    // recording statement groups and checking them. Later passes insert IR.
    let k_end = k_imports.then_some(joined_k_end.unwrap_or(u32::MAX));
    crate::laws::check_grouped(&mut module, &elab.loan_groups, k_end);
    crate::drops::insert_explicit_drops(&mut module);
    crate::field_reads::lower(&mut module);
    crate::site_ids::assign_site_ids(&mut module);
    // @ref LLP 0049.009.002#revision — imports must resolve inside the K graph.
    let closed = k_imports && joined_k_end.is_none() && (native_graph || imports.is_empty());
    crate::validated::check(&mut module, &parsed.ast, closed);
    (module, used)
}

#[derive(Clone)]
pub(crate) struct FnSigInfo {
    pub(crate) params: Vec<(String, ParamMode, Ty, bool)>,
    pub(crate) ret_ty: Ty,
    pub(crate) facets: FacetSet,
    pub(crate) requires_named_args: bool,
}

pub(crate) struct Elaborator<'a> {
    pub(crate) target: Option<PointerWidth>,
    pub(crate) uses_size: bool,
    pub(crate) conversions: Vec<IrFunction>,
    pub(crate) k_imports: bool,
    joined_k_end: Option<u32>,
    loan_groups: BTreeMap<FnId, Groups>,
    pub(crate) module_name: &'a str,
    pub(crate) src: &'a str,
    pub(crate) invalid_constants: BTreeMap<String, Ty>,
    pub(crate) diags: &'a mut Vec<Diagnostic>,
    pub(crate) consts: Vec<ConstDef>,
    pub(crate) const_by_name: BTreeMap<String, (String, Ty, ConstVal, bool)>,
    pub(crate) imported_roms: Vec<ImportedRomMeta>,
    pub(crate) records: Vec<RecordDef>,
    pub(crate) record_by_name: BTreeMap<String, RecordId>,
    pub(crate) sums: Vec<SumDef>,
    pub(crate) sum_by_name: BTreeMap<String, SumId>,
    pub(crate) pending_instances: BTreeSet<(String, String)>,
    pub(crate) templates: BTreeMap<String, crate::operations::Template>,
    pub(crate) fn_sigs: Vec<FnSigInfo>,
    pub(crate) fn_by_name: BTreeMap<String, FnId>,
    pub(crate) imported_fns: Vec<ImportedFnMeta>,
    pub(crate) imported_fn_by_name: BTreeMap<String, usize>,
    pub(crate) used_imports: BTreeSet<String>,
    type_aliases: BTreeMap<String, FacetSet>,
    externs: Vec<(String, FacetSet)>,
}

impl<'a> Elaborator<'a> {
    fn new(module_name: &'a str, src: &'a str, diags: &'a mut Vec<Diagnostic>) -> Self {
        Self {
            target: None,
            uses_size: false,
            conversions: Vec::new(),
            k_imports: false,
            joined_k_end: None,
            loan_groups: BTreeMap::new(),
            module_name,
            src,
            diags,
            invalid_constants: BTreeMap::new(),
            consts: Vec::new(),
            const_by_name: BTreeMap::new(),
            imported_roms: Vec::new(),
            records: Vec::new(),
            record_by_name: BTreeMap::new(),
            sums: Vec::new(),
            sum_by_name: BTreeMap::new(),
            pending_instances: BTreeSet::new(),
            templates: BTreeMap::new(),
            fn_sigs: Vec::new(),
            fn_by_name: BTreeMap::new(),
            imported_fns: Vec::new(),
            imported_fn_by_name: BTreeMap::new(),
            used_imports: BTreeSet::new(),
            type_aliases: BTreeMap::new(),
            externs: Vec::new(),
        }
    }

    fn seed_imports(&mut self, imports: &[(ModuleInterface, Vec<String>, Span)]) {
        // A type ID only names a slot in its defining module. Allocate all
        // imported slots before interpreting any payload or signature.
        let mut schemas = BTreeMap::new();
        let mut next_record = 0u32;
        let mut next_sum = 0u32;
        for (iface, syms, _) in imports {
            for sym in syms {
                if let Some(rec) = iface.records.get(sym) {
                    if iface.native_slots.is_some()
                        && rec.defining_mod == iface.name
                        && rec.name == *sym
                    {
                        schemas.insert(sym, rec);
                    }
                    self.record_by_name
                        .insert(sym.clone(), RecordId(next_record));
                    next_record += 1;
                } else if iface.sums.contains_key(sym) {
                    self.sum_by_name.insert(sym.clone(), SumId(next_sum));
                    next_sum += 1;
                }
            }
        }
        for (iface, syms, sp) in imports {
            let mut remap = |ty: Ty| {
                let (name, mapped) = match ty {
                    Ty::Sum(s) => {
                        let name = iface.sum_names.get(s.0 as usize);
                        (
                            name,
                            name.and_then(|n| self.sum_by_name.get(n))
                                .copied()
                                .map(Ty::Sum),
                        )
                    }
                    Ty::Record(r)
                    | Ty::Arena(r)
                    | Ty::Pool(r)
                    | Ty::RowEdit(r)
                    | Ty::SlabView(r)
                    | Ty::View { target: r, .. }
                    | Ty::Handle(r)
                    | Ty::ArenaHandle(r)
                    | Ty::RootSlot(r)
                    | Ty::Ptr32(r) => {
                        let name = iface.record_names.get(r.0 as usize);
                        // @ref LLP 0040.001.000#calls-with-an-explicit-shared-declaration
                        // A provider's numeric slot has no meaning here. Require
                        // the exact type from a direct import in either order.
                        let mapped = name
                            .filter(|n| match &iface.native_slots {
                                Some(slots) => slots.get(&r).zip(schemas.get(n)).is_some_and(
                                    // Check the full closure after client layout resolution.
                                    |(expected, actual)| expected.name == actual.name
                                        && expected.defining_mod == actual.defining_mod,
                                ),
                                None => true,
                            })
                            .and_then(|n| self.record_by_name.get(n))
                            .map(|&id| match ty {
                                Ty::Arena(_) => Ty::Arena(id),
                                Ty::Pool(_) => Ty::Pool(id),
                                Ty::RowEdit(_) => Ty::RowEdit(id),
                                Ty::SlabView(_) => Ty::SlabView(id),
                                Ty::View { mutable, .. } => Ty::View {
                                    target: id,
                                    mutable,
                                },
                                Ty::Handle(_) => Ty::Handle(id),
                                Ty::ArenaHandle(_) => Ty::ArenaHandle(id),
                                Ty::RootSlot(_) => Ty::RootSlot(id),
                                Ty::Ptr32(_) => Ty::Ptr32(id),
                                _ => Ty::Record(id),
                            });
                        (name, mapped)
                    }
                    _ => return ty,
                };
                if let (Some(name), Some(mapped)) = (name, mapped) {
                    self.used_imports.insert(name.clone());
                    mapped
                } else {
                    self.diags.push(Diagnostic {
                        code: "LSR0203",
                        span: *sp,
                        severity: Severity::Error,
                        message: format!(
                            "missing type `{}` required by import from `{}`",
                            name.map_or("?", String::as_str),
                            iface.name
                        ),
                        hint: Some(match (ty.k_record_dependency(), &iface.native_slots) {
                            (Some(id), Some(slots)) if slots.contains_key(&id) => {
                                let r = &slots[&id];
                                format!("Import {} directly from {}.lsrk in both modules.", r.name, r.defining_mod)
                            }
                            _ => "Explicitly import the payload types along with the function or aggregate.".into(),
                        }),
                    });
                    Ty::Hole
                }
            };
            for sym in syms {
                if let Some(c) = iface.consts.get(sym) {
                    if let ConstVal::RomBytes(ref bytes) = c.value {
                        self.imported_roms.push(ImportedRomMeta {
                            defining_mod: c.defining_mod.clone(),
                            name: c.name.clone(),
                            len: bytes.len() as u32,
                            bytes: bytes.clone(),
                        });
                    }
                    self.const_by_name.insert(
                        sym.clone(),
                        (c.defining_mod.clone(), c.ty, c.value.clone(), true),
                    );
                } else if let Some(rec) = iface.records.get(sym) {
                    let id = RecordId(self.records.len() as u32);
                    let fields = rec
                        .fields
                        .iter()
                        .map(|(name, ty)| FieldLayout::pending(name, remap(*ty)))
                        .collect();
                    self.records.push(RecordDef {
                        defining_mod: iface
                            .native_slots
                            .as_ref()
                            .map(|_| rec.defining_mod.clone()),
                        ownership: OwnershipKind::Copy,
                        id,
                        name: rec.name.clone(),
                        is_pub: false,
                        export_abi: false,
                        layout_kind: rec.layout_kind,
                        layout_request: rec.layout_request.clone(),
                        fields,
                        size: 0,
                        align: 1,
                        span: *sp,
                    });
                } else if let Some(sm) = iface.sums.get(sym) {
                    let id = SumId(self.sums.len() as u32);
                    let variants = sm
                        .variants
                        .iter()
                        .map(|(tag, vname, vf)| VariantDef {
                            tag: *tag,
                            name: vname.clone(),
                            fields: vf.iter().map(|(n, t)| (n.clone(), remap(*t))).collect(),
                        })
                        .collect();
                    self.sums.push(SumDef {
                        ownership: OwnershipKind::Copy,
                        size: 0,
                        align: 1,
                        id,
                        name: sm.name.clone(),
                        is_pub: false,
                        variants,
                        span: *sp,
                    });
                } else if let Some(f) = iface.functions.get(sym) {
                    let idx = self.imported_fns.len();
                    self.imported_fn_by_name.insert(sym.clone(), idx);
                    let params = f
                        .params
                        .iter()
                        .map(|(n, m, t, p)| (n.clone(), *m, remap(*t), *p))
                        .collect();
                    let ret_ty = remap(f.ret_ty);
                    let mut requires = f.requires.clone();
                    if iface.native_slots.is_some() && f.params.iter().map(|p| p.2)
                        .chain([f.ret_ty]).any(|t| t.k_record_dependency().is_some())
                    {
                        for req in &mut requires {
                            crate::k_program::signatures::translate(req, &mut remap);
                        }
                    }
                    self.imported_fns.push(ImportedFnMeta {
                        module: iface.name.clone(),
                        name: f.name.clone(),
                        params,
                        ret_ty,
                        facets: f.facets,
                        certify: f.certify,
                        requires,
                        ensures: f.ensures.clone(),
                    });
                }
            }
        }
    }

    pub(crate) fn type_defs(&self) -> crate::aggregates::TypeDefs<'_> {
        crate::aggregates::TypeDefs {
            records: &self.records,
            sums: &self.sums,
        }
    }

    pub(crate) fn err(&mut self, code: &'static str, span: Span, msg: impl Into<String>, hint: Option<&str>) {
        self.diags.push(Diagnostic {
            code,
            severity: Severity::Error,
            span,
            message: msg.into(),
            hint: hint.map(str::to_string),
        });
    }

    pub(crate) fn reject_unresolved(&mut self, span: Span) {
        if !self.diags.iter().any(|d| d.severity == Severity::Error) {
            self.err(
                "LSR0105",
                span,
                "unsupported K expression has no executable value",
                None,
            );
        }
    }

    fn elaborate_file(&mut self, file: &FileAst) -> IrModule {
        // @ref LLP 0041#exact3-correctness-reports — all passes must see the
        // same first declaration. Replacing only the name lookup can pair
        // an earlier function body with a later, incompatible signature.
        let mut first = BTreeMap::new();
        let mut items = Vec::with_capacity(file.items.len());
        for item in &file.items {
            let (kind, name, span) = match item {
                Item::Const(c) => ("constant", &c.name, c.span),
                Item::Fn(f) => ("function", &f.name, f.header_span),
                Item::Record(r) => ("type", &r.name, r.span),
                Item::Sum(s) => ("type", &s.name, s.span),
                _ => {
                    items.push(item);
                    continue;
                }
            };
            match first.entry((kind, name)) {
                std::collections::btree_map::Entry::Vacant(slot) => {
                    slot.insert(span);
                    items.push(item);
                }
                std::collections::btree_map::Entry::Occupied(slot) => {
                    self.err("LSR0102", span, format!("duplicate {kind} `{name}`"), None);
                    self.err("LSR0102", *slot.get(), format!("first declaration of {kind} `{name}`"), None);
                }
            }
        }

        // Pass 1: register record & sum names so mutually-ordered declarations resolve cleanly.
        for &item in &items {
            match item {
                Item::Record(r) => {
                    if self.record_by_name.contains_key(&r.name) || self.sum_by_name.contains_key(&r.name) {
                        self.err("LSR0102", r.span, format!("duplicate type {}", r.name), None);
                    }
                    let id = RecordId(self.records.len() as u32);
                    self.record_by_name.insert(r.name.clone(), id);
                    let layout_kind = match r.kind {
                        RecordKind::Record => LayoutKind::Default,
                        RecordKind::Slab => LayoutKind::SlabIbslV1,
                        RecordKind::ReprC => LayoutKind::ReprC,
                    };
                    let export_abi = r.attrs.iter().any(|a| a.name == "export_abi")
                        || r.kind == RecordKind::Slab;
                    self.records.push(RecordDef {
                        defining_mod: None,
                        ownership: OwnershipKind::Copy,
                        id,
                        name: r.name.clone(),
                        is_pub: r.is_pub,
                        export_abi,
                        layout_kind,
                        layout_request: r.attrs.iter().find(|a| a.name == "k_layout").map(|a| {
                            a.arg.as_deref().unwrap_or_default().split(',')
                                .map(str::parse).collect::<Result<Vec<u32>, _>>().unwrap_or_default()
                        }),
                        fields: Vec::new(),
                        size: 0,
                        align: 1,
                        span: r.span,
                    });
                }
                Item::Sum(s) => {
                    let id = SumId(self.sums.len() as u32);
                    if self.sum_by_name.contains_key(&s.name) || self.record_by_name.contains_key(&s.name) {
                        self.err("LSR0102", s.span, format!("duplicate type {}", s.name), None);
                    }
                    self.sum_by_name.insert(s.name.clone(), id);
                    self.sums.push(SumDef {
                        ownership: OwnershipKind::Copy,
                        size: 0,
                        align: 1,
                        id,
                        name: s.name.clone(),
                        is_pub: s.is_pub,
                        variants: Vec::new(),
                        span: s.span,
                    });
                }
                _ => {}
            }
        }

        // Pass 2: resolve record fields, sum variants, type aliases, externs, and function headers.
        for &item in &items {
            match item {
                Item::Record(r) => {
                    let id = self.record_by_name[&r.name];
                    let fields: Vec<FieldLayout> = r
                        .fields
                        .iter()
                        .map(|f| {
                            let fty = self.resolve_type(&f.ty, ParamMode::In);
                            if matches!(fty, Ty::V128U8 | Ty::V256U8) {
                                self.err(
                                    "LSR0102",
                                    f.span,
                                    format!("SIMD vector type cannot be stored in record `{}` field `{}`", r.name, f.name),
                                    Some("Keep `v128`/`v256` values as function locals.".into()),
                                );
                            }
                            FieldLayout::pending(&f.name, fty)
                        })
                        .collect();
                    self.records[id.0 as usize].fields = fields;
                }
                Item::Sum(s) => {
                    let id = self.sum_by_name[&s.name];
                    let mut variants = Vec::new();
                    // @ref LLP 0043.012#scope — payloads have no K foreign mirror.
                    if self.k_imports
                        && (s.is_pub || !s.attrs.is_empty())
                        && s.variants.iter().any(|v| !v.fields.is_empty())
                    {
                        self.err(
                            "LSR0105",
                            s.span,
                            "a K sum with payloads must be private",
                            None,
                        );
                    }
                    if s.variants.is_empty() {
                        self.err("LSR0102", s.span, "a sum needs at least one variant", None);
                    }
                    let mut names = std::collections::BTreeSet::new();
                    for (tag, v) in s.variants.iter().enumerate() {
                        if !names.insert(&v.name) {
                            self.err("LSR0102", v.span, format!("duplicate variant {}.{}", s.name, v.name), None);
                        }
                        let vfields = v
                            .fields
                            .iter()
                            .map(|f| {
                                let fty = self.resolve_type(&f.ty, ParamMode::In);
                                if matches!(fty, Ty::V128U8 | Ty::V256U8) {
                                    self.err(
                                        "LSR0102",
                                        f.span,
                                        format!("SIMD vector type cannot be stored in sum `{}` variant `{}`", s.name, v.name),
                                        Some("Keep `v128`/`v256` values as function locals.".into()),
                                    );
                                }
                                (f.name.clone(), fty)
                            })
                            .collect();
                        variants.push(VariantDef {
                            tag: tag as u32,
                            name: v.name.clone(),
                            fields: vfields,
                        });
                    }
                    self.sums[id.0 as usize].variants = variants;
                }
                Item::TypeAlias(t) => {
                    let fs = self.resolve_facets(&t.attrs, &t.facets);
                    self.type_aliases.insert(t.name.clone(), fs);
                }
                Item::Extern(e) => {
                    let mut fs = self.resolve_facets(&e.attrs, &[]);
                    if let TypeExpr::Named { name, .. } = &e.ty {
                        if let Some(afs) = self.type_aliases.get(name) {
                            fs = *afs;
                        }
                    }
                    self.externs.push((e.name.clone(), fs));
                }
                Item::Const(c) => {
                    let prior_errors = self.diags.len();
                    let ty = self.resolve_type(&c.ty, ParamMode::In);
                    if ty == Ty::Hole {
                        if self.diags.len() == prior_errors {
                            self.err("LSR0114", c.span, "constant requires a resolved type", None);
                        }
                        self.invalid_constants.insert(c.name.clone(), ty);
                        continue;
                    }
                    let val = match self.eval_const_expr(&c.value, ty) {
                        Ok(value) => value,
                        Err(failure) => {
                            self.invalid_constants.insert(c.name.clone(), ty);
                            self.err(failure.code, failure.span,
                                format!("invalid constant {}. {}", c.name, failure.reason), None);
                            continue;
                        }
                    };
                    self.const_by_name.insert(
                        c.name.clone(),
                        (self.module_name.to_string(), ty, val.clone(), false),
                    );
                    self.consts.push(ConstDef {
                        name: c.name.clone(), is_pub: c.is_pub, ty, value: val, span: c.span,
                    });
                }
                Item::Fn(f) => {
                    if self.k_imports && self.register_template(f) {
                        continue;
                    }
                    let id = FnId(self.fn_sigs.len() as u32);
                    let params: Vec<(String, ParamMode, Ty, bool)> = f
                        .params
                        .iter()
                        .map(|p| {
                            let ty = self.resolve_type(&p.ty, p.mode);
                            (p.name.clone(), p.mode, ty, p.is_project)
                        })
                        .collect();
                    let ret_ty = f
                        .ret_ty
                        .as_ref()
                        .map(|t| self.resolve_type(t, ParamMode::In))
                        .unwrap_or(Ty::Scalar(ScalarTy::Unit));
                    let facets = self.resolve_facets(&f.attrs, &f.facets);
                    let requires_named_args = needs_named_args(&params);
                    self.fn_by_name.insert(f.name.clone(), id);
                    self.fn_sigs.push(FnSigInfo {
                        params,
                        ret_ty,
                        facets,
                        requires_named_args,
                    });
                }
                _ => {}
            }
        }

        if self.k_imports {
            for i in 0..self.records.len() {
                let rec = &self.records[i];
                if rec.fields.iter().any(
                    |f| matches!(f.ty, Ty::Sum(id) if !self.sums[id.0 as usize].is_fieldless()),
                ) {
                    self.err(
                        "LSR0105",
                        rec.span,
                        "private payloads cannot be stored in records or slabs",
                        None,
                    );
                }
            }
        }

        // Pass 2.5: finalize aggregate topological order, layout, and compositional ownership
        // BEFORE elaborating function bodies!
        let aggregate_order = crate::aggregates::resolve_aggregates(
            &mut self.records,
            &mut self.sums,
            self.diags,
        );

        // @ref LLP 0046.000#revision — compare only after layout resolution.
        for &item in &items {
            let Item::Record(decl) = item else { continue };
            let mut attrs = decl.attrs.iter().filter(|a| a.name == "k_layout");
            let Some(attr) = attrs.next() else { continue };
            let Some(&id) = self.record_by_name.get(&decl.name) else {
                self.err("LSR0102", attr.span, "layout requires a registered record", None);
                continue;
            };
            let r = &self.records[id.0 as usize];
            if r.align > 8 && self.target == Some(PointerWidth::W32) {
                self.err("LSR0102", attr.span, "extended scratch alignment requires a 64-bit native target", None);
                continue;
            }
            let expected = [r.size, r.align].into_iter().chain(r.fields.iter().map(|f| f.offset))
                .map(|n| n.to_string()).collect::<Vec<_>>().join(",");
            if attrs.next().is_some() || attr.arg.as_deref() != Some(&expected)
                || !r.matches_layout_request() || (r.has_fixed_field() && !self.k_imports)
            {
                self.err("LSR0102", attr.span, format!(
                    "{} needs one fixed layout matching size, alignment and field offsets ({expected})", decl.name), None);
            }
        }
        self.check_operation_inputs(&aggregate_order);

        // Pass 3: elaborate function bodies and contracts into stratified ANF TypedIR.
        let mut functions = Vec::new();
        for &item in &items {
            if let Item::Fn(f) = item
                && self.fn_by_name.contains_key(&f.name)
            {
                functions.push(self.elaborate_fn(f, None, self.fn_by_name[&f.name]));
            }
        }

        let expanded = !self.templates.is_empty();
        if expanded {
            self.finish_instances(&mut functions);
        }
        crate::sizes::order_functions(
            &mut functions,
            &mut self.conversions,
            &mut self.loan_groups,
            expanded,
        );
        IrModule {
            closed_calls: self.k_imports,
            pointer_width: self.target.filter(|_| self.uses_size),
            name: self.module_name.to_string(),
            source: self.src.to_string(),
            consts: std::mem::take(&mut self.consts),
            imported_roms: std::mem::take(&mut self.imported_roms),
            records: std::mem::take(&mut self.records),
            sums: std::mem::take(&mut self.sums),
            aggregate_order,
            functions,
            imported_fns: std::mem::take(&mut self.imported_fns),
            externs: std::mem::take(&mut self.externs),
            diagnostics: std::mem::take(self.diags),
        }
    }

    pub(crate) fn resolve_facets(&mut self, attrs: &[laser_syntax::Attr], facets: &[FacetItem]) -> FacetSet {
        let mut set = FacetSet::default();
        for a in attrs {
            match a.name.as_str() {
                "must_tail" => set.must_tail = true,
                "cc" if a.arg.as_deref() == Some("preserve_none") => set.preserve_none = true,
                _ => {}
            }
        }
        for fc in facets {
            match fc.name.as_str() {
                "fuel" => set.fuel = true,
                "no_gc" => set.no_gc = true,
                "may_gc" => set.may_gc = true,
                "raw" => set.raw = true,
                "fail" => {
                    if let Some(arg) = &fc.arg {
                        if let Ty::Sum(sid) = self.resolve_type(arg, ParamMode::In) {
                            set.fail_sum = Some(sid);
                        }
                    }
                }
                _ => {}
            }
        }
        set
    }

    fn resolve_certify(&mut self, certify: &[String], span: Span) -> CertifySet {
        let mut c = CertifySet::default();
        for s in certify {
            match s.as_str() {
                "no_alloc" => c.no_alloc = true,
                "bounds_eliminated" => c.bounds_eliminated = true,
                "no_trap" => c.no_trap = true,
                other => {
                    self.err(
                        "LSR0120",
                        span,
                        format!("unknown or unsupported `certify:` obligation `{other}`"),
                        Some("Supported `certify:` obligations are: `no_alloc`, `bounds_eliminated`, `no_trap`."),
                    );
                }
            }
        }
        c
    }

    pub(crate) fn resolve_type(&mut self, te: &TypeExpr, mode: ParamMode) -> Ty {
        self.resolve_binding_type(te, mode, false)
    }

    pub(crate) fn resolve_binding_type(
        &mut self,
        te: &TypeExpr,
        mode: ParamMode,
        local: bool,
    ) -> Ty {
        if let TypeExpr::Named { args, span, .. } = te {
            if self.target.is_some() && args.iter().any(|arg| matches!(arg, TypeExpr::Named { name, .. } if name == "usize")) {
                self.err("LSR0105", *span, "usize container elements are unsupported", None);
                return Ty::Hole;
            }
        }
        match te {
            TypeExpr::Refined { base, .. } => self.resolve_type(base, mode),
            TypeExpr::IntLit { .. } | TypeExpr::Error(_) => Ty::Hole,
            TypeExpr::Named { name, args, span } => match name.as_str() {
                "unit" | "void" => Ty::Scalar(ScalarTy::Unit),
                "bool" => Ty::Scalar(ScalarTy::Bool),
                "u8" => Ty::Scalar(ScalarTy::U8),
                "i32" => Ty::Scalar(ScalarTy::I32),
                "u32" => Ty::Scalar(ScalarTy::U32),
                "i64" => Ty::Scalar(ScalarTy::I64),
                "u64" => Ty::Scalar(ScalarTy::U64),
                // @ref LLP 0041.003#width-mismatch — a target cannot
                // silently store a narrower value than Pilot verified.
                "usize" => {
                    if let Some(width) = self.target.filter(|_| args.is_empty()) {
                        self.uses_size = true;
                        return Ty::Scalar(ScalarTy::Usize(width));
                    }
                    // The signature and body passes both resolve parameters.
                    let message = "usize has no portable width in Laser";
                    if !self.diags.iter().any(|d| d.span == *span && d.message == message) {
                        self.err("LSR0105", *span, message,
                            Some("Choose u32 or u64, or select --target=native64, native32 or wasm32 on a standalone module."));
                    }
                    Ty::Hole
                }
                "f32" => Ty::Scalar(ScalarTy::F32),
                "f64" => Ty::Scalar(ScalarTy::F64),
                "StrSlice" => Ty::Slice {
                    elem: ScalarTy::U8,
                    writable: false,
                },
                "Slice" | "MutSlice" => {
                    // @ref LLP 0034.003#row-controls — substituting bytes
                    // changes both the layout and the unit of the length.
                    let elem = match args.as_slice() {
                        [] => ScalarTy::U8,
                        [arg] => match self.resolve_type(arg, ParamMode::In) {
                            Ty::Scalar(s) if s != ScalarTy::Unit => s,
                            // @ref LLP 0040.002#editable-records — never default a row to bytes.
                            Ty::Record(id) if mode == ParamMode::InOut => {
                                return Ty::RowEdit(id);
                            }
                            // @ref LLP 0040.002.000#trial-contract — only ordinary K
                            // row inputs share the existing natural-stride reader.
                            Ty::Record(id)
                                if self.k_imports && name == "Slice" && mode == ParamMode::In =>
                            {
                                if self.records[id.0 as usize].layout_kind == LayoutKind::SlabIbslV1
                                {
                                    self.err(
                                        "LSR0102",
                                        *span,
                                        "Slice requires an ordinary row",
                                        Some("Use SlabView for a slab declaration."),
                                    );
                                    return Ty::Hole;
                                }
                                return Ty::SlabView(id);
                            }
                            Ty::Record(_) => {
                                self.err("LSR0102", *span, "a record element type needs edit rows: Slice[Row] or a read-only SlabView[Row]",
                                    Some("Use SlabView[Row] for reads or edit rows: Slice[Row] for updates.".into()));
                                return Ty::Hole;
                            }
                            _ => {
                                self.err("LSR0102", *span, "slice requires a scalar element type", None);
                                return Ty::Hole;
                            }
                        },
                        _ => {
                            self.err("LSR0102", *span, "slice takes one element type", None);
                            return Ty::Hole;
                        }
                    };
                    Ty::Slice {
                        elem,
                        writable: name == "MutSlice" || matches!(mode, ParamMode::Out | ParamMode::InOut),
                    }
                }
                "SlabView" => match args.first().map(|a| self.resolve_type(a, ParamMode::In)) {
                    Some(Ty::Record(rid)) => Ty::SlabView(rid),
                    _ => Ty::Hole,
                },
                "View" => match args.first().map(|a| self.resolve_type(a, ParamMode::In)) {
                    Some(Ty::Record(rid)) => Ty::View {
                        target: rid,
                        mutable: false,
                    },
                    _ => Ty::Hole,
                },
                "MutView" => match args.first().map(|a| self.resolve_type(a, ParamMode::In)) {
                    Some(Ty::Record(rid)) => Ty::View {
                        target: rid,
                        mutable: true,
                    },
                    _ => Ty::Hole,
                },
                "FrameBuffer" => {
                    let elem = args
                        .first()
                        .map(|a| match self.resolve_type(a, ParamMode::In) {
                            Ty::Scalar(s) if s != ScalarTy::Unit => s,
                            _ => {
                                self.err("LSR0102", *span, "FrameBuffer requires a scalar element type", None);
                                ScalarTy::U64
                            }
                        })
                        .unwrap_or(ScalarTy::U64);
                    Ty::FrameBuffer(elem)
                }
                "Handle" => match args.first().map(|a| self.resolve_type(a, ParamMode::In)) {
                    Some(Ty::Record(rid)) => Ty::Handle(rid),
                    _ => {
                        self.err(
                            "LSR0102",
                            *span,
                            "`Handle[T]` currently requires a `record` element type `T`",
                            Some("Wrap scalar elements in a `record` (e.g. `record Entry { val: u32 }`).".into()),
                        );
                        Ty::Hole
                    }
                },
                "Pool" => match args.first().map(|a| self.resolve_type(a, ParamMode::In)) {
                    Some(Ty::Record(rid)) => Ty::Pool(rid),
                    _ => {
                        self.err(
                            "LSR0102",
                            *span,
                            "`Pool[T]` currently requires a `record` element type `T`",
                            Some("Wrap scalar elements in a `record` (e.g. `record Entry { val: u32 }`).".into()),
                        );
                        Ty::Hole
                    }
                },
                "Arena" => match args.first().map(|a| self.resolve_type(a, ParamMode::In)) {
                    Some(Ty::Record(rid)) => Ty::Arena(rid),
                    Some(Ty::Scalar(s)) => Ty::ArenaScalar(s),
                    Some(Ty::Handle(rid)) => Ty::ArenaHandle(rid),
                    _ => {
                        self.err("LSR0102", *span, "Arena requires a record, scalar or handle element type", None);
                        Ty::Hole
                    }
                },
                "Ptr32" => match args.first().map(|a| self.resolve_type(a, ParamMode::In)) {
                    Some(Ty::Record(rid)) => Ty::Ptr32(rid),
                    _ => Ty::Hole,
                },
                "RootSlot" => match args.first().map(|a| self.resolve_type(a, ParamMode::In)) {
                    Some(Ty::Record(rid)) => Ty::RootSlot(rid),
                    _ => Ty::Hole,
                },
                "Own" => Ty::OwnByteBuf,
                "HostArenaLease" => Ty::HostArenaLease,
                "SharedBytes" => Ty::SharedBytes,
                "AllocCap" => Ty::AllocCap,
                "IbexRealm" => Ty::IbexRealm,
                "Cage" => Ty::Cage,
                "v128" | "u8x16" => Ty::V128U8,
                "v256" | "u8x32" => Ty::V256U8,
                "FixedArray" => {
                    // A fixed array promises the requested inline layout. Never silently
                    // clamp a named constant or replace a record with bytes.
                    let elem = match args.first().map(|a| self.resolve_type(a, ParamMode::In)) {
                        Some(t @ Ty::Scalar(_)) if args.len() == 2 => t,
                        Some(t @ Ty::Record(_)) if local && self.k_imports && args.len() == 2 => t,
                        _ => {
                            self.err("LSR0102", *span, "FixedArray requires a scalar element type and a length", None);
                            Ty::Scalar(ScalarTy::U8)
                        }
                    };
                    let n = match args.get(1) {
                        Some(TypeExpr::IntLit { val, .. }) => Some(*val),
                        Some(TypeExpr::Named { name, args, .. }) if args.is_empty() => {
                            match self.const_by_name.get(name) {
                                Some((_, _, ConstVal::Int(n), _)) => u32::try_from(*n).ok(),
                                _ => None,
                            }
                        }
                        _ => None,
                    };
                    let len = n.filter(|n| (1..=1 << 20).contains(n)).unwrap_or_else(|| {
                        self.err("LSR0102", *span, "FixedArray[T, N] requires positive integer length N <= 1048576", None);
                        1
                    });
                    match elem {
                        Ty::Scalar(elem) => Ty::FixedArray { elem, len },
                        Ty::Record(row) => Ty::FixedRows { row, len },
                        _ => Ty::Hole,
                    }
                }
                "ViewBundle" => Ty::ViewBundle,
                other => {
                    if let Some(&rid) = self.record_by_name.get(other) {
                        self.used_imports.insert(other.to_string());
                        Ty::Record(rid)
                    } else if let Some(&sid) = self.sum_by_name.get(other) {
                        self.used_imports.insert(other.to_string());
                        Ty::Sum(sid)
                    } else {
                        self.err("LSR0101", *span, format!("unknown type `{other}`"), None);
                        Ty::Hole
                    }
                }
            },
        }
    }

    // @ref LLP 0035.001#closed-outcomes — generated callers consume
    // public names and pass a copy. There is no mutable tag copy-back.
    fn check_outcome_boundary(&mut self, ty: Ty, mode: ParamMode, span: Span) {
        if let Ty::Record(r) = ty {
            let mut pending = vec![r];
            let mut seen = std::collections::HashSet::new();
            while let Some(id) = pending.pop() {
                if !seen.insert(id) { continue; }
                for field in &self.records[id.0 as usize].fields {
                    match field.ty {
                        Ty::Record(child) => pending.push(child),
                        Ty::Sum(s) if self.sums[s.0 as usize].is_fieldless() => {
                            self.err("LSR0105", span, "nested outcome has no checked foreign mirror", None);
                            return;
                        }
                        _ => {}
                    }
                }
            }
        }
        if let Ty::Sum(id) = ty {
            let s = &self.sums[id.0 as usize];
            if self.k_imports && !s.is_fieldless() {
                self.err(
                    "LSR0105",
                    span,
                    "a private payload cannot cross a public or ABI boundary",
                    None,
                );
            } else if s.is_fieldless() && (!s.is_pub || mode != ParamMode::In) {
                self.err("LSR0105", span,
                    format!("exported outcome `{}` must be a public sum passed by value", s.name),
                    Some("Declare a pub sum and return the updated outcome instead of editing it.".into()));
            }
        }
    }

    pub(crate) fn elaborate_fn(
        &mut self,
        f: &FnDecl,
        operation: Option<crate::operations::Binding>,
        fn_id: FnId,
    ) -> IrFunction {
        let before = self.diags.len();
        let ret_ty = self.fn_sigs[fn_id.0 as usize].ret_ty;
        let facets = self.fn_sigs[fn_id.0 as usize].facets;
        let certify = self.resolve_certify(&f.certify, f.header_span);
        let export_abi = f.attrs.iter().any(|a| a.name == "export_abi") || f.is_pub;
        let has_explicit_export_abi = f.attrs.iter().any(|a| a.name == "export_abi");
        if export_abi {
            self.check_outcome_boundary(ret_ty, ParamMode::In, f.header_span);
        }
        if has_explicit_export_abi && matches!(ret_ty, Ty::V128U8 | Ty::V256U8) {
            self.err(
                "LSR0105",
                f.header_span,
                format!("`@export_abi` function `{}` cannot return a SIMD vector (`v128`/`v256`)", f.name),
                Some("Return a scalar or Copy record from `@export_abi` functions.".into()),
            );
        }

        let mut fctx = FnElab {
            joined_k_caller: self.joined_k_end.is_some_and(|end| f.header_span.start < end),
            elab: self,
            groups: Groups::default(),
            operation,
            locals: Vec::new(),
            scopes: vec![BTreeMap::new()],
            ret_ty,
            tmp_counter: 0,
            in_contract: false,
            quantified: Vec::new(),
        };

        let mut param_ids = Vec::new();
        for p in &f.params {
            let ty = fctx.elab.resolve_type(&p.ty, p.mode);
            if export_abi {
                fctx.elab.check_outcome_boundary(ty, p.mode, p.span);
            }
            if has_explicit_export_abi && matches!(ty, Ty::V128U8 | Ty::V256U8) {
                fctx.elab.err(
                    "LSR0105",
                    p.span,
                    format!("`@export_abi` function `{}` parameter `{}` cannot have SIMD vector type", f.name, p.name),
                    Some("Pass byte slices (`Slice[u8]`) across `@export_abi` boundaries.".into()),
                );
            }
            let lid = fctx.alloc_local(
                p.name.clone(),
                ty,
                matches!(p.mode, ParamMode::Out | ParamMode::InOut),
                true,
                p.is_project,
                p.mode,
                p.span,
            );
            param_ids.push(lid);
        }

        let requires: Vec<PureExpr> = f
            .requires
            .iter()
            .map(|e| fctx.lower_predicate(e, false))
            .collect();
        let ensures: Vec<PureExpr> = f
            .ensures
            .iter()
            .map(|e| fctx.lower_predicate(e, true))
            .collect();

        let body = fctx.lower_block(&f.body);
        // @ref LLP 0034.010.000#limits-of-this-experiment — success
        // must initialize the result, even inside a nested match.
        if ret_ty != Ty::Scalar(ScalarTy::Unit) && !crate::laws_audit::block_always_terminates(&body) {
            fctx.elab.err("LSR0105", f.header_span, "value function can fall through without returning a result", None);
        }
        if let Some(binding) = &fctx.operation
            && !binding.called
            && !fctx.elab.diags[before..].iter().any(|d| d.severity == Severity::Error)
        {
            fctx.elab.err("LSR0105", f.header_span, format!("invoke operation `{}` in the body", binding.name), None);
        }
        if !fctx.groups.is_empty() {
            fctx.elab.loan_groups.insert(fn_id, fctx.groups);
        }
        let locals = fctx.locals;

        IrFunction {
            id: fn_id,
            operation: fctx.operation.map(|op| Box::new(op.origin)),
            name: f.name.clone(),
            is_pub: f.is_pub,
            export_abi,
            params: param_ids,
            ret_ty,
            facets,
            certify,
            validated: Vec::new(),
            view_method: f.attrs.iter().any(|a| a.name == "view_method"),
            requires,
            ensures,
            locals,
            body,
            header_span: f.header_span,
            span: f.span,
        }
    }
}

/// Pre-monomorphization Beam Axis-Y check (`LLP 0011.000 §1.3`):
/// mandatory named args when `>= 4` params OR any adjacent pair shares the same declared type.
pub(crate) fn needs_named_args(params: &[(String, ParamMode, Ty, bool)]) -> bool {
    if params.len() >= 4 {
        return true;
    }
    for w in params.windows(2) {
        if w[0].2 == w[1].2 && w[0].2 != Ty::Hole {
            return true;
        }
    }
    false
}

pub(crate) struct FnElab<'a, 'b> {
    pub(crate) elab: &'a mut Elaborator<'b>,
    pub(crate) groups: Groups,
    pub(crate) operation: Option<crate::operations::Binding>,
    pub(crate) locals: Vec<LocalDecl>,
    // A compatibility unit binding shadows outer values without an IR local.
    pub(crate) scopes: Vec<BTreeMap<String, Option<LocalId>>>,
    pub(crate) ret_ty: Ty,
    pub(crate) tmp_counter: u32,
    pub(crate) in_contract: bool,
    pub(crate) joined_k_caller: bool,
    pub(crate) quantified: Vec<String>,
}

