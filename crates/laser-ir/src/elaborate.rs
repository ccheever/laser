//! Total CST/AST → Stratified ANF `TypedIR` elaborator with Hazelnut `Hole`/`ErrorWrap` recovery
//! and pre-monomorphization named-argument enforcement (`LLP 0011.000 §1.3, §3`).
//!
//! @ref LLP 0011.000#3-canonical-typedir--hazelnut-total-elaboration — total elaboration

use std::collections::{BTreeMap, BTreeSet};

use laser_syntax::{FacetItem, FileAst, FnDecl, Item, ParamMode, RecordKind, Span, TypeExpr};

use crate::ir::*;
use crate::laws::check_tier0;
use crate::module_graph::ModuleInterface;
use crate::types::*;

/// Elaborate a standalone Beam source string into a checked `IrModule`.
pub fn elaborate_source(module_name: &str, src: &str) -> IrModule {
    elaborate_source_with_imports(module_name, src, &[]).0
}

/// Elaborate a Beam module against imported `.lsri` interfaces, returning the checked `IrModule`
/// plus the set of actually referenced imported symbol names (for unused-import enforcement).
pub fn elaborate_source_with_imports(
    module_name: &str,
    src: &str,
    imports: &[(ModuleInterface, Vec<String>, Span)],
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
    elab.seed_imports(imports);
    let mut module = elab.elaborate_file(&parsed.ast);
    let used = std::mem::take(&mut elab.used_imports);
    check_tier0(&mut module);
    crate::drops::insert_explicit_drops(&mut module);
    crate::site_ids::assign_site_ids(&mut module);
    (module, used)
}

pub(crate) struct FnSigInfo {
    pub(crate) params: Vec<(String, ParamMode, Ty, bool)>,
    pub(crate) ret_ty: Ty,
    pub(crate) facets: FacetSet,
    pub(crate) requires_named_args: bool,
}

pub(crate) struct Elaborator<'a> {
    pub(crate) module_name: &'a str,
    src: &'a str,
    diags: &'a mut Vec<Diagnostic>,
    pub(crate) consts: Vec<ConstDef>,
    pub(crate) const_by_name: BTreeMap<String, (String, Ty, ConstVal, bool)>,
    pub(crate) imported_roms: Vec<ImportedRomMeta>,
    pub(crate) records: Vec<RecordDef>,
    pub(crate) record_by_name: BTreeMap<String, RecordId>,
    pub(crate) sums: Vec<SumDef>,
    pub(crate) sum_by_name: BTreeMap<String, SumId>,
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
            module_name,
            src,
            diags,
            consts: Vec::new(),
            const_by_name: BTreeMap::new(),
            imported_roms: Vec::new(),
            records: Vec::new(),
            record_by_name: BTreeMap::new(),
            sums: Vec::new(),
            sum_by_name: BTreeMap::new(),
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
        let mut next_record = 0u32;
        let mut next_sum = 0u32;
        for (iface, syms, _) in imports {
            for sym in syms {
                if iface.records.contains_key(sym) {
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
                    | Ty::SlabView(r)
                    | Ty::View { target: r, .. }
                    | Ty::Handle(r)
                    | Ty::ArenaHandle(r)
                    | Ty::RootSlot(r)
                    | Ty::Ptr32(r) => {
                        let name = iface.record_names.get(r.0 as usize);
                        let mapped =
                            name.and_then(|n| self.record_by_name.get(n))
                                .map(|&id| match ty {
                                    Ty::Arena(_) => Ty::Arena(id),
                                    Ty::Pool(_) => Ty::Pool(id),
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
                        hint: Some(
                            "Explicitly import the payload types along with the function or aggregate."
                                .into(),
                        ),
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
                        ownership: OwnershipKind::Copy,
                        id,
                        name: rec.name.clone(),
                        is_pub: false,
                        export_abi: false,
                        layout_kind: rec.layout_kind,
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
                    self.imported_fns.push(ImportedFnMeta {
                        module: iface.name.clone(),
                        name: f.name.clone(),
                        params,
                        ret_ty,
                        facets: f.facets,
                        certify: f.certify,
                        requires: f.requires.clone(),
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

    fn elaborate_file(&mut self, file: &FileAst) -> IrModule {
        // Pass 1: register record & sum names so mutually-ordered declarations resolve cleanly.
        for item in &file.items {
            match item {
                Item::Record(r) => {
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
                        ownership: OwnershipKind::Copy,
                        id,
                        name: r.name.clone(),
                        is_pub: r.is_pub,
                        export_abi,
                        layout_kind,
                        fields: Vec::new(),
                        size: 0,
                        align: 1,
                        span: r.span,
                    });
                }
                Item::Sum(s) => {
                    let id = SumId(self.sums.len() as u32);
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
        for item in &file.items {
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
                    for (tag, v) in s.variants.iter().enumerate() {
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
                    let ty = self.resolve_type(&c.ty, ParamMode::In);
                    if let Some(val) = self.eval_const_expr(&c.value, ty) {
                        self.const_by_name.insert(
                            c.name.clone(),
                            (self.module_name.to_string(), ty, val.clone(), false),
                        );
                        self.consts.push(ConstDef {
                            name: c.name.clone(),
                            is_pub: c.is_pub,
                            ty,
                            value: val,
                            span: c.span,
                        });
                    } else {
                        self.err(
                            "LSR0114",
                            c.span,
                            format!("const `{}` initializer is not a valid constant expression", c.name),
                            Some("Use scalar literals, arithmetic/bitwise ops over prior consts, or a byte-string literal `b\"...\"`.".into()),
                        );
                    }
                }
                Item::Fn(f) => {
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

        // Pass 2.5: finalize aggregate topological order, layout, and compositional ownership
        // BEFORE elaborating function bodies!
        let aggregate_order = crate::aggregates::resolve_aggregates(
            &mut self.records,
            &mut self.sums,
            self.diags,
        );

        // Pass 3: elaborate function bodies and contracts into stratified ANF TypedIR.
        let mut functions = Vec::new();
        for item in &file.items {
            if let Item::Fn(f) = item {
                functions.push(self.elaborate_fn(f));
            }
        }

        IrModule {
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

    fn resolve_facets(&mut self, attrs: &[laser_syntax::Attr], facets: &[FacetItem]) -> FacetSet {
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
                "usize" => Ty::Scalar(ScalarTy::Usize),
                "f32" => Ty::Scalar(ScalarTy::F32),
                "f64" => Ty::Scalar(ScalarTy::F64),
                "StrSlice" => Ty::Slice {
                    elem: ScalarTy::U8,
                    writable: false,
                },
                "Slice" => {
                    let elem = args
                        .first()
                        .and_then(|a| match self.resolve_type(a, ParamMode::In) {
                            Ty::Scalar(s) => Some(s),
                            _ => None,
                        })
                        .unwrap_or(ScalarTy::U8);
                    Ty::Slice {
                        elem,
                        writable: matches!(mode, ParamMode::Out | ParamMode::InOut),
                    }
                }
                "MutSlice" => {
                    let elem = args
                        .first()
                        .and_then(|a| match self.resolve_type(a, ParamMode::In) {
                            Ty::Scalar(s) => Some(s),
                            _ => None,
                        })
                        .unwrap_or(ScalarTy::U8);
                    Ty::Slice {
                        elem,
                        writable: true,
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
                        .and_then(|a| match self.resolve_type(a, ParamMode::In) {
                            Ty::Scalar(s) => Some(s),
                            _ => None,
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
                    _ => Ty::Hole,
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
                    let elem = args
                        .first()
                        .and_then(|a| match self.resolve_type(a, ParamMode::In) {
                            Ty::Scalar(s) => Some(s),
                            Ty::V128U8 | Ty::V256U8 => {
                                self.err(
                                    "LSR0102",
                                    *span,
                                    "FixedArray element type cannot be a SIMD vector (`v128`/`v256`)",
                                    Some("Use scalar elements (`u8`, `u32`, `u64`, ...) in `FixedArray[T, N]`.".into()),
                                );
                                None
                            }
                            _ => None,
                        })
                        .unwrap_or(ScalarTy::U8);
                    let len = match args.get(1) {
                        Some(TypeExpr::IntLit { val, .. }) if *val > 0 && *val <= (1 << 20) => *val,
                        Some(TypeExpr::Named { name: cname, .. }) => {
                            if let Some((_, _, ConstVal::Int(n), _)) = self.const_by_name.get(cname)
                            {
                                (*n as u32).clamp(1, 1 << 20)
                            } else {
                                self.err("LSR0102", *span, format!("FixedArray length `{cname}` must be a positive const integer"), None);
                                1
                            }
                        }
                        _ => {
                            self.err("LSR0102", *span, "FixedArray[T, N] requires positive integer length N <= 1048576", None);
                            1
                        }
                    };
                    Ty::FixedArray { elem, len }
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

    fn elaborate_fn(&mut self, f: &FnDecl) -> IrFunction {
        let fn_id = self.fn_by_name[&f.name];
        let ret_ty = self.fn_sigs[fn_id.0 as usize].ret_ty;
        let facets = self.fn_sigs[fn_id.0 as usize].facets;
        let certify = self.resolve_certify(&f.certify, f.header_span);
        let export_abi = f.attrs.iter().any(|a| a.name == "export_abi") || f.is_pub;
        let has_explicit_export_abi = f.attrs.iter().any(|a| a.name == "export_abi");
        if has_explicit_export_abi && matches!(ret_ty, Ty::V128U8 | Ty::V256U8) {
            self.err(
                "LSR0105",
                f.header_span,
                format!("`@export_abi` function `{}` cannot return a SIMD vector (`v128`/`v256`)", f.name),
                Some("Return a scalar or Copy record from `@export_abi` functions.".into()),
            );
        }

        let mut fctx = FnElab {
            elab: self,
            locals: Vec::new(),
            scopes: vec![BTreeMap::new()],
            ret_ty,
            tmp_counter: 0,
        };

        let mut param_ids = Vec::new();
        for p in &f.params {
            let ty = fctx.elab.resolve_type(&p.ty, p.mode);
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
            .map(|e| fctx.lower_contract_expr(e, false))
            .collect();
        let ensures: Vec<PureExpr> = f
            .ensures
            .iter()
            .map(|e| fctx.lower_contract_expr(e, true))
            .collect();

        let body = fctx.lower_block(&f.body);
        let locals = fctx.locals;

        IrFunction {
            id: fn_id,
            name: f.name.clone(),
            is_pub: f.is_pub,
            export_abi,
            params: param_ids,
            ret_ty,
            facets,
            certify,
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
fn needs_named_args(params: &[(String, ParamMode, Ty, bool)]) -> bool {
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
    pub(crate) locals: Vec<LocalDecl>,
    pub(crate) scopes: Vec<BTreeMap<String, LocalId>>,
    pub(crate) ret_ty: Ty,
    pub(crate) tmp_counter: u32,
}

