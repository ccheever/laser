//! Total CST/AST → Stratified ANF `TypedIR` elaborator with Hazelnut `Hole`/`ErrorWrap` recovery
//! and pre-monomorphization named-argument enforcement (`LLP 0011.000 §1.3, §3`).
//!
//! @ref LLP 0011.000#3-canonical-typedir--hazelnut-total-elaboration — total elaboration

use std::collections::{BTreeMap, BTreeSet};

use laser_syntax::{
    AssignOp, BinOp, Block, CallArg, ElseBranch, Expr, FacetItem, FileAst, FnDecl, Item,
    ParamMode, Pattern, RecordKind, Span, Stmt, TypeExpr,
};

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
        for (iface, syms, sp) in imports {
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
                    self.record_by_name.insert(sym.clone(), id);
                    let (fields, size, align) =
                        solve_record_layout(&rec.fields, &self.records, rec.layout_kind);
                    self.records.push(RecordDef {
                        id,
                        name: rec.name.clone(),
                        is_pub: false,
                        export_abi: false,
                        layout_kind: rec.layout_kind,
                        fields,
                        size,
                        align,
                        span: *sp,
                    });
                } else if let Some(sm) = iface.sums.get(sym) {
                    let id = SumId(self.sums.len() as u32);
                    self.sum_by_name.insert(sym.clone(), id);
                    let variants = sm
                        .variants
                        .iter()
                        .map(|(tag, vname, vf)| VariantDef {
                            tag: *tag,
                            name: vname.clone(),
                            fields: vf.clone(),
                        })
                        .collect();
                    self.sums.push(SumDef {
                        id,
                        name: sm.name.clone(),
                        is_pub: false,
                        variants,
                        span: *sp,
                    });
                } else if let Some(f) = iface.functions.get(sym) {
                    let remap_ty = |ty: Ty, rmap: &BTreeMap<String, RecordId>, smap: &BTreeMap<String, SumId>| -> Ty {
                        match ty {
                            Ty::Record(rid) => iface
                                .record_names
                                .get(rid.0 as usize)
                                .and_then(|n| rmap.get(n).copied())
                                .map(Ty::Record)
                                .unwrap_or(ty),
                            Ty::Sum(sid) => iface
                                .sum_names
                                .get(sid.0 as usize)
                                .and_then(|n| smap.get(n).copied())
                                .map(Ty::Sum)
                                .unwrap_or(ty),
                            Ty::SlabView(rid) => iface
                                .record_names
                                .get(rid.0 as usize)
                                .and_then(|n| rmap.get(n).copied())
                                .map(Ty::SlabView)
                                .unwrap_or(ty),
                            Ty::Handle(rid) => iface
                                .record_names
                                .get(rid.0 as usize)
                                .and_then(|n| rmap.get(n).copied())
                                .map(Ty::Handle)
                                .unwrap_or(ty),
                            Ty::Arena(rid) => iface
                                .record_names
                                .get(rid.0 as usize)
                                .and_then(|n| rmap.get(n).copied())
                                .map(Ty::Arena)
                                .unwrap_or(ty),
                            Ty::Pool(rid) => iface
                                .record_names
                                .get(rid.0 as usize)
                                .and_then(|n| rmap.get(n).copied())
                                .map(Ty::Pool)
                                .unwrap_or(ty),
                            other => other,
                        }
                    };
                    let idx = self.imported_fns.len();
                    self.imported_fn_by_name.insert(sym.clone(), idx);
                    let params = f
                        .params
                        .iter()
                        .map(|(n, m, t, p)| {
                            (n.clone(), *m, remap_ty(*t, &self.record_by_name, &self.sum_by_name), *p)
                        })
                        .collect();
                    let ret_ty = remap_ty(f.ret_ty, &self.record_by_name, &self.sum_by_name);
                    self.imported_fns.push(ImportedFnMeta {
                        module: iface.name.clone(),
                        name: f.name.clone(),
                        params,
                        ret_ty,
                        facets: f.facets,
                        certify: f.certify,
                    });
                }
            }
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

        // Pass 2: resolve record layouts, sum variants, type aliases, externs, and function headers.
        for item in &file.items {
            match item {
                Item::Record(r) => {
                    let id = self.record_by_name[&r.name];
                    let fields_ty: Vec<(String, Ty)> = r
                        .fields
                        .iter()
                        .map(|f| (f.name.clone(), self.resolve_type(&f.ty, ParamMode::In)))
                        .collect();
                    let kind = self.records[id.0 as usize].layout_kind;
                    let (fields, size, align) = solve_record_layout(&fields_ty, &self.records, kind);
                    let rec = &mut self.records[id.0 as usize];
                    rec.fields = fields;
                    rec.size = size;
                    rec.align = align;
                }
                Item::Sum(s) => {
                    let id = self.sum_by_name[&s.name];
                    let mut variants = Vec::new();
                    for (tag, v) in s.variants.iter().enumerate() {
                        let vfields = v
                            .fields
                            .iter()
                            .map(|f| (f.name.clone(), self.resolve_type(&f.ty, ParamMode::In)))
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

    fn resolve_certify(certify: &[String]) -> CertifySet {
        let mut c = CertifySet::default();
        for s in certify {
            match s.as_str() {
                "no_alloc" => c.no_alloc = true,
                "bounds_eliminated" => c.bounds_eliminated = true,
                "no_trap" => c.no_trap = true,
                "no_indirect" => c.no_indirect = true,
                "bit_exact" => c.bit_exact = true,
                _ => {}
            }
        }
        c
    }

    fn resolve_type(&mut self, te: &TypeExpr, mode: ParamMode) -> Ty {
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
                    _ => Ty::Hole,
                },
                "Pool" => match args.first().map(|a| self.resolve_type(a, ParamMode::In)) {
                    Some(Ty::Record(rid)) => Ty::Pool(rid),
                    _ => Ty::Hole,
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
                "FixedArray" => {
                    let elem = args
                        .first()
                        .and_then(|a| match self.resolve_type(a, ParamMode::In) {
                            Ty::Scalar(s) => Some(s),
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
        let certify = Self::resolve_certify(&f.certify);
        let export_abi = f.attrs.iter().any(|a| a.name == "export_abi") || f.is_pub;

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
    tmp_counter: u32,
}

impl<'a, 'b> FnElab<'a, 'b> {
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn alloc_local(
        &mut self,
        name: String,
        ty: Ty,
        is_mut: bool,
        is_param: bool,
        is_project: bool,
        mode: ParamMode,
        span: Span,
    ) -> LocalId {
        let id = LocalId(self.locals.len() as u32);
        self.locals.push(LocalDecl {
            id,
            name: name.clone(),
            ty,
            is_mut,
            is_param,
            is_project,
            mode,
            span,
        });
        if let Some(top) = self.scopes.last_mut() {
            top.insert(name, id);
        }
        id
    }

    pub(crate) fn fresh_tmp(&mut self, ty: Ty, span: Span) -> LocalId {
        let name = format!("__t{}", self.tmp_counter);
        self.tmp_counter += 1;
        let id = LocalId(self.locals.len() as u32);
        self.locals.push(LocalDecl {
            id,
            name,
            ty,
            is_mut: false,
            is_param: false,
            is_project: false,
            mode: ParamMode::In,
            span,
        });
        id
    }

    pub(crate) fn lookup(&self, name: &str) -> Option<LocalId> {
        for scope in self.scopes.iter().rev() {
            if let Some(&id) = scope.get(name) {
                return Some(id);
            }
        }
        None
    }

    fn lower_block(&mut self, block: &Block) -> Vec<IrStmt> {
        self.scopes.push(BTreeMap::new());
        let mut out = Vec::new();
        for stmt in &block.stmts {
            self.lower_stmt(stmt, &mut out);
        }
        self.scopes.pop();
        out
    }

    fn lower_stmt(&mut self, stmt: &Stmt, out: &mut Vec<IrStmt>) {
        match stmt {
            Stmt::Binding {
                is_mut,
                name,
                ty,
                value,
                span,
            } => {
                let expected = ty.as_ref().map(|t| self.elab.resolve_type(t, ParamMode::In));
                // Special case: value-returning `with v = expr { ...; give val }`!
                if let Expr::With {
                    binding,
                    expr,
                    body,
                    span: wspan,
                } = value
                {
                    let dst_ty = expected.unwrap_or(Ty::Scalar(ScalarTy::U32));
                    let dst = self.alloc_local(
                        name.clone(),
                        dst_ty,
                        *is_mut,
                        false,
                        false,
                        ParamMode::In,
                        *span,
                    );
                    self.lower_with_block(binding, expr, body, Some(dst), *wspan, out);
                    return;
                }
                // Direct `var a: Arena[T] = arena_new(budget)` / `var p: Pool[T] = pool_new(cap)`
                // constructs directly into the named local (avoiding a double-ownership temp!).
                if let Expr::Call { callee, args, span: cspan } = value {
                    if let Expr::Ident(cname, _) = callee.as_ref() {
                        if cname == "arena_new" {
                            let budget = args
                                .first()
                                .map(|a| self.lower_expr_to_pure(&a.value, Some(Ty::Scalar(ScalarTy::U32)), out))
                                .unwrap_or(PureExpr::Int(0, Ty::Scalar(ScalarTy::U32), *cspan));
                            let final_ty = expected.unwrap_or(Ty::ArenaScalar(ScalarTy::U32));
                            let elem = match final_ty {
                                Ty::Arena(rid) => Ty::Record(rid),
                                Ty::ArenaScalar(sc) => Ty::Scalar(sc),
                                Ty::ArenaHandle(rid) => Ty::Handle(rid),
                                _ => Ty::Scalar(ScalarTy::U32),
                            };
                            let dst = self.alloc_local(
                                name.clone(),
                                final_ty,
                                *is_mut,
                                false,
                                false,
                                ParamMode::In,
                                *span,
                            );
                            out.push(IrStmt::ArenaNew {
                                dst,
                                elem,
                                budget_bytes: budget,
                                span: *span,
                            });
                            return;
                        }
                        if cname == "pool_new" {
                            let cap = args
                                .first()
                                .map(|a| self.lower_expr_to_pure(&a.value, Some(Ty::Scalar(ScalarTy::U32)), out))
                                .unwrap_or(PureExpr::Int(64, Ty::Scalar(ScalarTy::U32), *cspan));
                            let final_ty = expected.unwrap_or(Ty::Hole);
                            let rid = match final_ty {
                                Ty::Pool(r) => r,
                                _ => RecordId(0),
                            };
                            let dst = self.alloc_local(
                                name.clone(),
                                final_ty,
                                *is_mut,
                                false,
                                false,
                                ParamMode::In,
                                *span,
                            );
                            out.push(IrStmt::PoolNew {
                                dst,
                                elem: rid,
                                cap,
                                span: *span,
                            });
                            return;
                        }
                    }
                }
                let pexpr = self.lower_expr_to_pure(value, expected, out);
                let final_ty = expected.unwrap_or_else(|| pexpr.ty());
                let checked = self.check_type(pexpr, final_ty);
                let dst = self.alloc_local(
                    name.clone(),
                    final_ty,
                    *is_mut,
                    false,
                    false,
                    ParamMode::In,
                    *span,
                );
                out.push(IrStmt::Let {
                    dst,
                    value: checked,
                    span: *span,
                });
            }
            Stmt::Assign {
                target,
                op,
                value,
                span,
            } => {
                match target {
                    Expr::Ident(name, tsp) => {
                        let Some(lid) = self.lookup(name) else {
                            self.elab.err("LSR0102", *tsp, format!("unknown variable `{name}`"), None);
                            return;
                        };
                        let decl = self.locals[lid.0 as usize].clone();
                        if !decl.is_mut {
                            self.elab.err(
                                "LSR0103",
                                *span,
                                format!("cannot assign to immutable `let` binding `{name}`"),
                                Some("Declare with `var` if mutation is intended."),
                            );
                        }
                        let rhs = self.lower_expr_to_pure(value, Some(decl.ty), out);
                        let val = self.apply_assign_op(
                            PureExpr::Local(lid, decl.ty, *tsp),
                            *op,
                            rhs,
                            decl.ty,
                            *span,
                        );
                        out.push(IrStmt::Assign {
                            dst: lid,
                            value: val,
                            span: *span,
                        });
                    }
                    Expr::Field { base, field, .. } => {
                        if let Expr::Ident(bname, bsp) = base.as_ref() {
                            if let Some(bid) = self.lookup(bname) {
                                let bty = self.locals[bid.0 as usize].ty;
                                let rid_opt = match bty {
                                    Ty::Record(r) => Some(r),
                                    Ty::View { target, mutable: true } => Some(target),
                                    Ty::View { mutable: false, .. } => {
                                        self.elab.err("LSR0103", *span, "cannot mutate through read-only `View`", None);
                                        None
                                    }
                                    _ => None,
                                };
                                if let Some(rid) = rid_opt {
                                    if let Some((fidx, fty)) = self.find_field(rid, field) {
                                        let rhs = self.lower_expr_to_pure(value, Some(fty), out);
                                        let cur = PureExpr::FieldGet {
                                            base: Box::new(PureExpr::Local(bid, bty, *bsp)),
                                            record: rid,
                                            field_idx: fidx,
                                            ty: fty,
                                            span: *span,
                                        };
                                        let val = self.apply_assign_op(cur, *op, rhs, fty, *span);
                                        out.push(IrStmt::FieldAssign {
                                            base: bid,
                                            record: rid,
                                            field_idx: fidx,
                                            value: val,
                                            span: *span,
                                        });
                                        return;
                                    }
                                }
                            }
                        }
                        self.elab.err("LSR0104", *span, "invalid assignment target", None);
                    }
                    _ => self.elab.err("LSR0104", *span, "invalid assignment target", None),
                }
            }
            Stmt::Expr { expr, .. } => {
                let _ = self.lower_expr_to_pure(expr, None, out);
            }
            Stmt::If {
                cond,
                then_block,
                else_branch,
                span,
            } => {
                let c = self.lower_expr_to_pure(cond, Some(Ty::Scalar(ScalarTy::Bool)), out);
                let then_body = self.lower_block(then_block);
                let else_body = match else_branch {
                    None => Vec::new(),
                    Some(ElseBranch::Block(b)) => self.lower_block(b),
                    Some(ElseBranch::ElseIf(elif)) => {
                        let mut eb = Vec::new();
                        self.lower_stmt(elif, &mut eb);
                        eb
                    }
                };
                out.push(IrStmt::If {
                    cond: c,
                    then_body,
                    else_body,
                    span: *span,
                });
            }
            Stmt::For {
                var,
                start,
                end,
                invariants,
                body,
                span,
            } => {
                let s = self.lower_expr_to_pure(start, Some(Ty::Scalar(ScalarTy::U32)), out);
                let e = self.lower_expr_to_pure(end, Some(Ty::Scalar(ScalarTy::U32)), out);
                self.scopes.push(BTreeMap::new());
                let iv = self.alloc_local(
                    var.clone(),
                    Ty::Scalar(ScalarTy::U32),
                    false,
                    false,
                    false,
                    ParamMode::In,
                    *span,
                );
                let invs = invariants
                    .iter()
                    .map(|ie| self.lower_contract_expr(ie, false))
                    .collect();
                let mut lbody = Vec::new();
                for bs in &body.stmts {
                    self.lower_stmt(bs, &mut lbody);
                }
                self.scopes.pop();
                out.push(IrStmt::ForCounted {
                    iv,
                    start: s,
                    end: e,
                    invariants: invs,
                    body: lbody,
                    span: *span,
                });
            }
            Stmt::While {
                cond,
                invariants,
                decreases,
                body,
                span,
            } => {
                let c = self.lower_expr_to_pure(cond, Some(Ty::Scalar(ScalarTy::Bool)), out);
                let invs = invariants
                    .iter()
                    .map(|ie| self.lower_contract_expr(ie, false))
                    .collect();
                let dec = decreases.as_ref().map(|d| self.lower_contract_expr(d, false));
                let lbody = self.lower_block(body);
                out.push(IrStmt::While {
                    cond: c,
                    invariants: invs,
                    decreases: dec,
                    body: lbody,
                    span: *span,
                });
            }
            Stmt::With {
                binding,
                expr,
                body,
                span,
            } => {
                self.lower_with_block(binding, expr, body, None, *span, out);
            }
            Stmt::Match {
                scrutinee,
                arms,
                span,
            } => {
                let sc = self.lower_expr_to_pure(scrutinee, None, out);
                if sc.ty().is_int() {
                    // Integer/byte `match` -> `IrStmt::SwitchInt` (`LLP 0015.000 §2`), rejecting
                    // duplicate case values across literals, `|` alts, and named `const` aliases!
                    let mut seen_vals = BTreeSet::<i128>::new();
                    let mut int_arms = Vec::new();
                    let mut default_body: Option<Vec<IrStmt>> = None;
                    for arm in arms {
                        if matches!(arm.pattern, Pattern::Wildcard(_)) {
                            if default_body.is_some() {
                                self.elab.err(
                                    "LSR0115",
                                    arm.span,
                                    "duplicate `_` wildcard arm in integer `match`",
                                    None,
                                );
                            }
                            default_body = Some(self.lower_block(&arm.body));
                        } else {
                            let mut vals = Vec::new();
                            self.collect_int_pat_values(&arm.pattern, &mut vals);
                            for &v in &vals {
                                if !seen_vals.insert(v) {
                                    self.elab.err(
                                        "LSR0115",
                                        arm.span,
                                        format!("duplicate integer `match` case value `{v}`"),
                                        Some("Each integer case value must appear at most once.".into()),
                                    );
                                }
                            }
                            let abody = self.lower_block(&arm.body);
                            int_arms.push(IrIntArm {
                                values: vals,
                                body: abody,
                                span: arm.span,
                            });
                        }
                    }
                    if default_body.is_none() {
                        self.elab.err(
                            "LSR0116",
                            *span,
                            "integer `match` must include an exhaustive `_ => { ... }` arm",
                            None,
                        );
                    }
                    out.push(IrStmt::SwitchInt {
                        scrutinee: sc,
                        arms: int_arms,
                        default: default_body.unwrap_or_default(),
                        span: *span,
                    });
                    return;
                }
                let sid = match sc.ty() {
                    Ty::Sum(s) => s,
                    _ => SumId(0),
                };
                let mut ir_arms = Vec::new();
                for arm in arms {
                    self.scopes.push(BTreeMap::new());
                    let (vidx, bindings) = self.lower_pattern(&arm.pattern, sid);
                    let mut abody = Vec::new();
                    for bs in &arm.body.stmts {
                        self.lower_stmt(bs, &mut abody);
                    }
                    self.scopes.pop();
                    ir_arms.push(IrMatchArm {
                        variant: vidx,
                        bindings,
                        body: abody,
                        span: arm.span,
                    });
                }
                out.push(IrStmt::Match {
                    scrutinee: sc,
                    sum: sid,
                    arms: ir_arms,
                    span: *span,
                });
            }
            Stmt::Return { value, span } => {
                let v = value
                    .as_ref()
                    .map(|e| {
                        let pe = self.lower_expr_to_pure(e, Some(self.ret_ty), out);
                        self.check_type(pe, self.ret_ty)
                    });
                out.push(IrStmt::Return { value: v, span: *span });
            }
            Stmt::Give { value, span } => {
                let v = self.lower_expr_to_pure(value, None, out);
                out.push(IrStmt::Give { value: v, span: *span });
            }
            Stmt::Fail { value, span } => {
                let v = self.lower_expr_to_pure(value, None, out);
                out.push(IrStmt::Fail { value: v, span: *span });
            }
            Stmt::Tailcall { callee, args, span } => {
                let callee_id = self.elab.fn_by_name.get(callee).copied();
                let mut lowered_args = Vec::new();
                if let Some(cid) = callee_id {
                    self.check_named_arg_rule(callee, cid, args, *span);
                    let sig_params = self.elab.fn_sigs[cid.0 as usize].params.clone();
                    for (i, a) in args.iter().enumerate() {
                        let exp = sig_params.get(i).map(|p| p.2);
                        let mode = a.mode.or_else(|| sig_params.get(i).map(|p| p.1)).unwrap_or(ParamMode::In);
                        let pe = self.lower_expr_to_pure(&a.value, exp, out);
                        lowered_args.push((mode, pe));
                    }
                } else {
                    for a in args {
                        let pe = self.lower_expr_to_pure(&a.value, None, out);
                        lowered_args.push((a.mode.unwrap_or(ParamMode::In), pe));
                    }
                }
                out.push(IrStmt::Tailcall {
                    callee_name: callee.clone(),
                    callee_id,
                    args: lowered_args,
                    span: *span,
                });
            }
            Stmt::Break(sp) => out.push(IrStmt::Break(*sp)),
            Stmt::Continue(sp) => out.push(IrStmt::Continue(*sp)),
            Stmt::Error(_) => {}
        }
    }

    fn lower_with_block(
        &mut self,
        binding: &str,
        expr: &Expr,
        body: &Block,
        out_dst: Option<LocalId>,
        span: Span,
        out: &mut Vec<IrStmt>,
    ) {
        // Unwrap optional `try` around projection call (`with node = try node_view(inout pool, h)`).
        let (is_try, inner) = match expr {
            Expr::Try { expr: e, .. } => (true, e.as_ref()),
            other => (false, other),
        };
        let mut root_id = LocalId(0);
        let mut mutable = true;
        let mut view_ty = Ty::Hole;
        let mut init_call = None;

        if let Expr::Call { callee, args, span: csp } = inner {
            match callee.as_ref() {
                Expr::Field { base, field, .. } if field == "writable" => {
                    if let Expr::Ident(rname, _) = base.as_ref() {
                        if let Some(rid) = self.lookup(rname) {
                            root_id = rid;
                            if let Ty::FrameBuffer(elem) = self.locals[rid.0 as usize].ty {
                                view_ty = Ty::Slice { elem, writable: true };
                            }
                        }
                    }
                }
                Expr::Ident(fname, _) => {
                    if let Some(&cid) = self.elab.fn_by_name.get(fname) {
                        let sig_ret = self.elab.fn_sigs[cid.0 as usize].ret_ty;
                        let sig_params = self.elab.fn_sigs[cid.0 as usize].params.clone();
                        view_ty = sig_ret;
                        mutable = matches!(sig_ret, Ty::View { mutable: true, .. } | Ty::Slice { writable: true, .. });
                        let mut cargs = Vec::new();
                        for (i, a) in args.iter().enumerate() {
                            let exp = sig_params.get(i).map(|p| p.2);
                            let pe = self.lower_expr_to_pure(&a.value, exp, out);
                            if sig_params.get(i).is_some_and(|p| p.3) {
                                if let PureExpr::Local(lid, _, _) = pe {
                                    root_id = lid;
                                }
                            }
                            cargs.push((a.mode.unwrap_or(ParamMode::In), pe));
                        }
                        self.scopes.push(BTreeMap::new());
                        let bid = self.alloc_local(
                            binding.to_string(),
                            view_ty,
                            mutable,
                            false,
                            false,
                            if mutable { ParamMode::InOut } else { ParamMode::In },
                            span,
                        );
                        init_call = Some(Box::new(IrStmt::Call {
                            dst: Some(bid),
                            callee: cid,
                            args: cargs,
                            is_try,
                            on_err_drops: Vec::new(),
                            span: *csp,
                        }));
                        let mut wbody = Vec::new();
                        for bs in &body.stmts {
                            self.lower_stmt(bs, &mut wbody);
                        }
                        self.scopes.pop();
                        out.push(IrStmt::WithLock {
                            root: root_id,
                            mutable,
                            binding: bid,
                            init_call,
                            out_dst,
                            body: wbody,
                            span,
                        });
                        return;
                    }
                }
                _ => {}
            }
        }

        self.scopes.push(BTreeMap::new());
        let bid = self.alloc_local(
            binding.to_string(),
            view_ty,
            mutable,
            false,
            false,
            if mutable { ParamMode::InOut } else { ParamMode::In },
            span,
        );
        let mut wbody = Vec::new();
        for bs in &body.stmts {
            self.lower_stmt(bs, &mut wbody);
        }
        self.scopes.pop();
        out.push(IrStmt::WithLock {
            root: root_id,
            mutable,
            binding: bid,
            init_call,
            out_dst,
            body: wbody,
            span,
        });
    }

    fn lower_pattern(&mut self, pat: &Pattern, sid: SumId) -> (Option<u32>, Vec<LocalId>) {
        match pat {
            Pattern::Wildcard(_) => (None, Vec::new()),
            Pattern::Variant {
                variant, bindings, span, ..
            } => {
                let mut vidx = None;
                let mut ftypes = Vec::new();
                if let Some(sdef) = self.elab.sums.get(sid.0 as usize) {
                    if let Some(vdef) = sdef.variants.iter().find(|v| v.name == *variant) {
                        vidx = Some(vdef.tag);
                        ftypes = vdef.fields.iter().map(|(_, t)| *t).collect();
                    }
                }
                let mut lids = Vec::new();
                for (i, b) in bindings.iter().enumerate() {
                    let bty = ftypes.get(i).copied().unwrap_or(Ty::Hole);
                    let lid = self.alloc_local(
                        b.clone(),
                        bty,
                        false,
                        false,
                        false,
                        ParamMode::In,
                        *span,
                    );
                    lids.push(lid);
                }
                (vidx, lids)
            }
            _ => (None, Vec::new()),
        }
    }

    fn apply_assign_op(
        &self,
        lhs: PureExpr,
        op: AssignOp,
        rhs: PureExpr,
        ty: Ty,
        span: Span,
    ) -> PureExpr {
        let bin = match op {
            AssignOp::Eq => return rhs,
            AssignOp::PlusEq => BinOp::Add,
            AssignOp::MinusEq => BinOp::Sub,
            AssignOp::PlusPctEq => BinOp::WrapAdd,
            AssignOp::MinusPctEq => BinOp::WrapSub,
        };
        PureExpr::Binary {
            op: bin,
            lhs: Box::new(lhs),
            rhs: Box::new(rhs),
            ty,
            unchecked: false,
            span,
        }
    }

    fn check_type(&mut self, expr: PureExpr, expected: Ty) -> PureExpr {
        let actual = expr.ty();
        if expected.consistent_with(actual) {
            return expr;
        }
        let sp = expr.span();
        self.elab.err(
            "LSR0105",
            sp,
            format!("type mismatch: expected `{expected:?}`, found `{actual:?}`"),
            None,
        );
        PureExpr::ErrorWrap {
            inner: Box::new(expr),
            expected,
            actual,
            span: sp,
        }
    }

    pub(crate) fn check_named_arg_rule(&mut self, callee: &str, cid: FnId, args: &[CallArg], span: Span) {
        if !self.elab.fn_sigs[cid.0 as usize].requires_named_args {
            return;
        }
        let param_names: Vec<String> = self.elab.fn_sigs[cid.0 as usize]
            .params
            .iter()
            .map(|p| p.0.clone())
            .collect();
        for (i, a) in args.iter().enumerate() {
            let expected_name = param_names.get(i).map(String::as_str);
            match (&a.label, expected_name) {
                (None, Some(en)) => {
                    self.elab.err(
                        "LSR0108",
                        a.span,
                        format!(
                            "call to `{callee}` requires named arguments (>=4 params or adjacent same-type params; missing `{en}:`)"
                        ),
                        Some("Use `param: value` or punned `param:` shorthand."),
                    );
                }
                (Some(got), Some(en)) if got != en => {
                    self.elab.err(
                        "LSR0109",
                        a.span,
                        format!("named argument `{got}:` does not match parameter `{en}` of `{callee}` (possible swapped arguments!)"),
                        None,
                    );
                }
                _ => {}
            }
        }
        let _ = span;
    }

    pub(crate) fn find_field(&self, rid: RecordId, name: &str) -> Option<(u32, Ty)> {
        self.elab.records[rid.0 as usize]
            .fields
            .iter()
            .enumerate()
            .find(|(_, f)| f.name == name)
            .map(|(i, f)| (i as u32, f.ty))
    }

}
