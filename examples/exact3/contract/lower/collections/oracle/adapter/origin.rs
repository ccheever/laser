use crate::{err, expr, LowerError, Lowerer};
use cl_ffi as k;
use contract_syntax::{Attr, CollectionDecl, Expr, File, Node, Span};
use contract_types::{Scope, StatusRef, Ty};
use exact_plan::{
    asm::Asm,
    collection::{CollectionPlan, Declaration, Operation, Paging, ServedPart, WriteSite},
    ActionsId, Code, FetchesId, FieldsId, Opcode, Plan, RegionsId, SlotsId, TypesId, Value,
};
mod actions;
use actions::spans;
#[cfg(test)]
mod abi_edges;
#[cfg(test)]
mod work;
#[cfg(test)]
mod work_abi;
const NONE: u32 = u32::MAX;

fn write_instruction(body: &mut Asm, command: u32) -> bool {
    let mut dst = [0; 3];
    let effect =
        k::cl_col_assemble(command, exact_plan::Stdlib::ToString as u32, &mut dst).unwrap();
    let n = effect as u32 as usize;
    assert!((1..=dst.len()).contains(&n));
    body.collection_append(&dst[..n]);
    effect >> 32 != 0
}

pub(super) fn trace(what: &str) {
    if let Some(path) = std::env::var_os("CL_COLLECTION_TRACE") {
        use std::io::Write;
        let mut f = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .unwrap();
        f.write_all(format!("{what}\n").as_bytes()).unwrap();
    }
}

pub(super) type FinalizeAccount<'a> = dyn FnMut(&mut Plan) -> Result<(), LowerError> + 'a;

pub(super) struct Origin<'a> {
    pub(super) state: OriginState,
    pub(super) finalize_account: Option<&'a mut FinalizeAccount<'a>>,
}

pub(super) struct OriginState {
    decl: CollectionDecl,
    paging: Option<Paging>,
    // Only K writes the sealed file lease and the job receipt.
    receipt: [u32; 24],
    generation: u32,
    builder: u32,
    callback: u32,
    table: Vec<u32>,
    reads: Vec<u32>,
    read_index: Vec<u32>,
    slots: Vec<u32>,
    statuses: Vec<u32>,
    types: Option<(TypesId, FieldsId, Option<TypesId>)>,
    entities: Vec<String>,
    window: [u32; 6],
    drafts: Vec<u32>,
    draft_index: Vec<u32>,
    sites: Vec<WriteSite>,
    counts: [u64; 9],
    #[cfg(test)]
    work: work::Work,
    #[cfg(test)]
    rescan_seed: bool,
}

impl Origin<'_> {
    pub(super) fn new(file: &File) -> Result<Option<Self>, LowerError> {
        let selected = crate::collection::selected(file)?;
        trace("select");
        Ok(selected.map(|d| {
            let reads = spans(file.names.collection_reads());
            let read_index = vec![0; reads.len() / 2 + 1];
            Self {
                finalize_account: None,
                state: OriginState {
                    decl: d.clone(),
                    paging: None,
                    table: actions::writes(file.names.collection_writes()),
                    receipt: [0; 24],
                    generation: 0,
                    builder: crate::collection::collection_generation(),
                    callback: NONE,
                    reads,
                    read_index,
                    slots: vec![],
                    statuses: vec![],
                    types: None,
                    entities: vec![],
                    window: [0; 6],
                    drafts: vec![0],
                    draft_index: vec![0; 10],
                    sites: vec![],
                    counts: [0; 9],
                    #[cfg(test)]
                    work: work::Work::default(),
                    #[cfg(test)]
                    rescan_seed: false,
                },
            }
        }))
    }
    pub(super) fn lend(&mut self) -> &mut OriginState {
        // This origin owns at most one finalizer, for its private builder.
        self.state.callback = self
            .finalize_account
            .as_ref()
            .map_or(NONE, |_| self.state.builder);
        &mut self.state
    }

    pub(super) fn encode(
        &mut self,
        mut plan: Plan,
    ) -> Result<(CollectionPlan, Vec<u8>), LowerError> {
        let state = &mut self.state;
        let serial = (u64::from(state.generation) << 32) | u64::from(state.builder);
        let operation = k::cl_col_job_finish(
            &mut state.receipt,
            state.generation,
            state.builder,
            serial,
            false,
            NONE,
        )
        .unwrap();
        match operation as u32 {
            1 => {}
            4 => {
                assert_eq!((operation >> 32) as u32, state.callback);
                let result = self.finalize_account.take().unwrap()(&mut plan);
                let completion = u32::from(result.is_err());
                let done = k::cl_col_job_finish(
                    &mut state.receipt,
                    state.generation,
                    state.builder,
                    serial,
                    false,
                    completion,
                )
                .unwrap();
                if done as u32 == 2 {
                    assert_eq!((done >> 32) as u32, completion);
                    return Err(result.unwrap_err());
                }
                assert_eq!(done as u32, 1);
                result.unwrap();
            }
            _ => panic!("unexpected completion {operation}"),
        }
        self.state.encode(plan)
    }
}

impl OriginState {
    pub(super) fn serves(&self, source: &str) -> bool {
        k::cl_origin_serves(
            self.decl
                .served
                .as_ref()
                .map_or(&[], |s| s.source.as_bytes()),
            source.as_bytes(),
        )
        .unwrap()
    }
    pub(super) fn set_paging(&mut self, paging: Paging) {
        assert!(k::cl_origin_set_paging(&mut self.window, 0).unwrap());
        self.paging = Some(paging)
    }
    pub(super) fn set_action(&mut self, action: ActionsId) {
        assert!(k::cl_origin_set_action(&mut self.window, action.0).unwrap())
    }
    fn lookup(&self, at: Span) -> u32 {
        k::cl_origin_has_write(&self.table, &spans(&[at])).unwrap()
    }
    pub(super) fn has_write(&self, at: Span) -> bool {
        self.lookup(at) != NONE
    }
    fn subject(&self, list: &Expr, code: &mut [u8]) -> bool {
        match k::cl_col_job_read(
            &self.receipt,
            self.generation,
            self.builder,
            &self.reads,
            &self.read_index,
            &spans(&[list.span()]),
            code,
        )
        .unwrap()
        {
            0 => false,
            1 => true,
            _ => unreachable!(),
        }
    }
    pub(super) fn list_pitch(&mut self, attrs: &[Attr], children: &[Node]) {
        let [Node::Each { list, .. }] = children else {
            return;
        };
        let estimate =
            crate::collection::collection_attribute(attrs, "estimated-item-height", true).map(
                |attr| {
                    let value = crate::collection::numeric_literal(&attr.value);
                    let bits = value.unwrap_or_default().to_bits();
                    [u32::from(value.is_some()), bits as u32, (bits >> 32) as u32]
                },
            );
        let selected = self.subject(list, &mut [0; 5]);
        let rows = estimate.as_ref().map_or(&[][..], |v| v.as_slice());
        assert!(k::cl_origin_list_pitch(&mut self.window, selected, rows).unwrap())
    }
    pub(super) fn set_region(&mut self, list: &Expr, region: RegionsId) {
        let selected = self.subject(list, &mut [0; 5]);
        assert!(
            k::cl_origin_set_region(&mut self.window, selected, region.0, &mut self.counts)
                .unwrap()
        )
    }
    fn binding(&self, index: u32) -> Option<(SlotsId, SlotsId)> {
        let mut pair = [NONE; 2];
        k::cl_col_binding(&self.slots, &self.statuses, index, &mut pair)
            .unwrap()
            .then(|| (SlotsId(pair[0]), SlotsId(pair[1])))
    }
    fn encode(&mut self, plan: Plan) -> Result<(CollectionPlan, Vec<u8>), LowerError> {
        let d = &self.decl;
        if !k::cl_col_window(&self.window).unwrap() {
            return err("lower-collection-window","place one direct collection repeat under a virtualized list with literal estimated-item-height",d.span);
        }
        let (shape, key, _) = self.types.unwrap();
        let served = d
            .served
            .as_ref()
            .map(|_| served_part(&plan, shape, d))
            .transpose()?;
        let schema = plan.type_(shape).fields;
        let names = symbols(
            schema
                .iter()
                .map(|id| Some(plan.str(plan.field(id).name)))
                .chain([Some(d.order.as_str())]),
        );
        let order = FieldsId(k::cl_col_order_field(&names, schema.start, key.0).unwrap());
        let mut out = [0; 8];
        assert_eq!(
            k::cl_col_job_header(
                &mut self.receipt,
                self.generation,
                self.builder,
                &self.window,
                key.0,
                order.0,
                served.is_some(),
                d.order_served,
                d.descending,
                &mut out,
                &mut self.counts
            )
            .unwrap(),
            1
        );
        let bits = u64::from(self.window[2]) | (u64::from(self.window[3]) << 32);
        let sites = std::mem::take(&mut self.sites);
        let mut decl = Declaration {
            name: d.name.clone(),
            shape,
            key,
            authority: out[0],
            order: out[3..3 + out[2] as usize].to_vec(),
            region: RegionsId(self.window[0]),
            pitch: f64::from_bits(bits),
            pending: SlotsId(self.statuses[0]),
            current: SlotsId(self.statuses[1]),
            failure: SlotsId(self.statuses[2]),
            sites: Default::default(),
            entities: std::mem::take(&mut self.entities),
            served,
        };
        #[cfg(test)]
        {
            let [declaration, schema_fields, bounded_sites, argument_fields, status_slots, status_reads, window, sites, encodes] =
                self.counts.map(|v| u32::try_from(v).unwrap());
            self.work = work::Work {
                declaration,
                schema_fields,
                bounded_sites,
                argument_fields,
                status_slots,
                status_reads,
                window,
                sites,
                encodes,
            };
        }
        trace("encode");
        let data = plan.encode();
        let (meta, source, ends, writes) =
            collection_loan(&decl, out[1], self.paging.as_ref(), &sites);
        let mut body = vec![0; data.len()];
        let mut scratch = vec![0; 1024];
        let mut map = vec![0; 12 + 8 * sites.len()];
        let mut bytes = vec![0; data.len() + source.len() + writes.len() * 4 + 512];
        let mut receipt = [0; 12];
        decl.sites = sites.into();
        fn grow<T: Default + Copy>(dst: &mut Vec<T>, n: usize) {
            assert!(n > dst.len());
            dst.resize(n, T::default());
        }
        loop {
            let status = k::cl_col_job_save(
                &meta,
                &source,
                &ends,
                &writes,
                &data,
                &mut body,
                &mut scratch,
                &mut map,
                &mut receipt,
                &mut bytes,
            )
            .unwrap();
            let n = usize::try_from(receipt[0]).unwrap();
            match status {
                1 => {
                    bytes.truncate(n);
                    let opened = CollectionPlan::collection_install(
                        plan,
                        decl,
                        self.paging.take(),
                        &receipt,
                    );
                    return Ok((opened, bytes));
                }
                2 => {
                    bytes.truncate(n);
                    return Err(LowerError {
                        id: "lower-collection-plan",
                        message: String::from_utf8(bytes).unwrap(),
                        span: d.span,
                    });
                }
                3 => grow(&mut body, n),
                4 => grow(&mut scratch, n),
                5 => grow(&mut map, n),
                6 => grow(&mut bytes, n),
                _ => panic!("invalid collection projection"),
            }
        }
    }
}

// A batch of borrowed names crosses the ABI as one byte pool. Only K
// assigns IDs. The absent marker distinguishes an unnamed argument
// from the valid empty name.
pub(super) fn symbols<'a>(names: impl IntoIterator<Item = Option<&'a str>>) -> Vec<u32> {
    let mut text = String::new();
    let ends: Vec<_> = names
        .into_iter()
        .map(|name| {
            let Some(name) = name else { return NONE };
            text.push_str(name);
            let end = u32::try_from(text.len()).expect("projection exceeds u32");
            assert_ne!(end, NONE);
            end
        })
        .collect();
    let mut ids = vec![0; ends.len()];
    assert_eq!(
        k::cl_col_symbols(text.as_bytes(), &ends, &mut ids).unwrap(),
        0
    );
    ids
}

fn served_part(plan: &Plan, shape: TypesId, d: &CollectionDecl) -> Result<ServedPart, LowerError> {
    let from = d.served.as_ref().unwrap();
    let name = &from.source;
    let list = plan.str(plan.type_(shape).name);
    let names = symbols(
        plan.fetches
            .iter()
            .map(|r| Some(plan.str(plan.sources[r.source.0 as usize].name)))
            .chain([Some(name.as_str())]),
    );
    let mut text = String::new();
    let rows: Vec<_> = plan
        .fetches
        .iter()
        .zip(&names)
        .flat_map(|(r, &symbol)| {
            let s = &plan.sources[r.source.0 as usize];
            let ty = plan.type_(s.ty);
            let start = text.len();
            text.push_str(plan.str(r.pointer));
            [
                symbol,
                u32::from(plan.str(r.body) == "graphql"),
                s.params.len,
                ty.kind as u32,
                ty.elem.map_or(NONE, |e| e.0),
                u32::try_from(start).expect("projection exceeds u32"),
                u32::try_from(text.len()).expect("projection exceeds u32"),
            ]
        })
        .collect();
    let result = k::cl_col_served(
        *names.last().unwrap(),
        shape.0,
        u32::try_from(from.arguments.len()).expect("projection exceeds u32"),
        &rows,
        text.as_bytes(),
    )
    .unwrap();
    match result as u32 {
        0 => {}
        1 => {
            return err(
                "lower-collection-argument",
                format!(
                    "`{name}` serves the whole collection: call it with no arguments, `{name}()`"
                ),
                from.arguments[0].span(),
            )
        }
        2 => {
            return err(
                "lower-collection-source",
                format!("declare `source {name}() as shape {list}[]` with its `url`"),
                from.span,
            )
        }
        3 => {
            return err(
                "lower-collection-pointer",
                format!(
                "serve `{name}` from a named GraphQL root member, as in `pointer \"/data/items\"`"
            ),
                from.span,
            )
        }
        4 => {
            return err(
                "lower-collection-argument",
                format!(
                    "declare `source {name}()` with no parameters: it serves the whole collection"
                ),
                from.span,
            )
        }
        5 => {
            return err(
                "lower-collection-source",
                format!(
                "declare `source {name}() as shape {list}[]`: its reply is the collection's rows"
            ),
                from.span,
            )
        }
        _ => unreachable!(),
    }
    let schema = plan.type_(shape).fields;
    let names = symbols(
        schema
            .iter()
            .map(|id| Some(plan.str(plan.field(id).name)))
            .chain(d.field_paths.iter().map(|p| Some(p.field.as_str())))
            .chain([d.second_key.as_ref().map(|(name, _)| name.as_str())]),
    );
    let (fields, extra) = names.split_at(schema.len as usize);
    let paths: Vec<_> = d
        .field_paths
        .iter()
        .zip(extra)
        .flat_map(|(p, &id)| {
            [
                id,
                u32::try_from(p.pointer.len()).expect("projection exceeds u32"),
            ]
        })
        .collect();
    let second = *extra.last().unwrap();
    let mut map = vec![0; 2 * fields.len() + 1];
    let status = k::cl_col_mapping(fields, &paths, second, &mut map).unwrap();
    if status != 0 {
        let path = &d.field_paths[((status - 1) / 2) as usize];
        if status % 2 == 1 {
            return err(
                "lower-collection-field-path",
                format!("`{}` is not a field of shape `{list}`", path.field),
                path.field_span,
            );
        }
        return err(
            "lower-collection-field-path",
            "start a field pointer with `/`",
            path.pointer_span,
        );
    }
    let mut field_pointers = vec![];
    if !paths.is_empty() {
        let mut pool = String::new();
        let mut meta = vec![];
        for (i, id) in schema.iter().enumerate() {
            let f = plan.field(id);
            let path = d.field_paths.get(map[1 + i] as usize);
            let begin = pool.len();
            pool.push_str(path.map_or_else(|| plan.str(f.name), |p| &p.pointer));
            meta.extend([
                u32::try_from(begin).expect("projection exceeds u32"),
                u32::try_from(pool.len()).expect("projection exceeds u32"),
                u32::from(path.is_some()),
                {
                    let t = plan.type_(f.ty);
                    k::cl_col_row_field(
                        t.kind as u32,
                        t.elem.map_or(NONE, |id| plan.type_(id).kind as u32),
                        true,
                    )
                    .unwrap()
                        & 255
                },
            ]);
            field_pointers.push(path.map_or_else(String::new, |p| p.pointer.clone()));
        }
        let n = fields.len();
        let invalid = k::cl_col_paths(
            pool.as_bytes(),
            &meta,
            &mut vec![0; pool.len() + n],
            &mut vec![0; n + 1],
            &mut vec![0; 2 * n],
        )
        .unwrap();
        if invalid != 0 {
            let field = plan.str(plan.field(FieldsId(schema.start + invalid - 1)).name);
            let at = d
                .field_paths
                .get(map[n + invalid as usize] as usize)
                .map_or(d.span, |p| p.pointer_span);
            return err(
                "lower-collection-field-path",
                format!(
                    "give `{field}` a non-overlapping RFC 6901 pointer with at most 127 tokens"
                ),
                at,
            );
        }
    }
    Ok(ServedPart {
        source: FetchesId((result >> 32) as u32),
        second_key: (map[0] != NONE).then(|| FieldsId(schema.start + map[0])),
        field_pointers,
    })
}

fn failure_type() -> Ty {
    Ty::Option(Box::new(Ty::Record("Failure".into())))
}

impl Lowerer<'_> {
    pub(super) fn declare_origin(&mut self) -> Result<(), LowerError> {
        let Some(o) = self.origin.take() else {
            return Ok(());
        };
        #[cfg(test)]
        {
            let w = o.work;
            o.counts = [
                w.declaration,
                w.schema_fields,
                w.bounded_sites,
                w.argument_fields,
                w.status_slots,
                w.status_reads,
                w.window,
                w.sites,
                w.encodes,
            ]
            .map(u64::from);
        }
        let shape = self.ty_id(&Ty::Record(o.decl.shape.clone()))?;
        let (events, at) = actions::project(self.root);
        let results: Vec<_> = self
            .collection_file
            .names
            .collection_writes()
            .map(|(_, w)| w.result.as_ref().map(|r| r.0.as_str()))
            .collect();
        let subjects = symbols(results.iter().copied());
        o.generation = self.collection_generation;
        o.slots.resize(3 + 2 * subjects.len(), 0);
        let result = k::cl_col_job_prepare(
            o.generation,
            o.builder,
            o.decl.partition.as_ref().map_or(NONE, |_| 0),
            o.callback,
            &o.reads,
            &o.table,
            &subjects,
            &events,
            &spans(&at),
            &mut o.receipt,
            &mut o.window,
            &mut o.read_index,
            &mut vec![0; events.len() * 3],
            &mut o.slots,
            &mut o.drafts,
            &mut o.draft_index,
            &mut o.counts,
        )
        .unwrap();
        trace("bound");
        if result == 2 {
            return err(
                "lower-collection-write-limit",
                "an action can write at most eight points in one turn; split the turn",
                at[o.slots[0] as usize],
            );
        }
        assert_eq!(result, 1);
        let p = self.b.plan();
        let fields = p.type_(shape).fields;
        let mut names = symbols(
            fields
                .iter()
                .map(|id| Some(p.str(p.field(id).name)))
                .chain([Some(o.decl.key.as_str())]),
        );
        let key_name = names.pop().unwrap();
        let ty = &self.types.shapes.map[&o.decl.shape];
        let (facts, loan) = crate::collection::collection_shape(
            self.collection_generation,
            &o.decl.shape,
            ty,
            None,
        )
        .unwrap();
        let entities: Vec<_> = facts
            .chunks_exact(3)
            .map(|row| {
                let held = k::cl_col_held(row[1], o.decl.served.is_some()).unwrap();
                assert_ne!(held, NONE);
                if held & 512 != 0 {
                    row[2]
                } else {
                    NONE
                }
            })
            .collect();
        let n = names.len();
        let mut schema = vec![0; 2 + 2 * n];
        assert_eq!(
            k::cl_col_schema(
                &names,
                &entities,
                key_name,
                o.slots[1] != 0,
                &mut schema,
                &mut o.counts
            )
            .unwrap(),
            0
        );
        o.entities = schema[2..2 + n]
            .iter()
            .map(|&i| {
                if i == NONE {
                    String::new()
                } else {
                    loan.text[i as usize].to_owned()
                }
            })
            .collect();
        let draft_fields: Vec<_> = schema[2 + n..2 + n + schema[1] as usize]
            .iter()
            .map(|&i| {
                let f = p.field(FieldsId(fields.start + i));
                (p.str(f.name).to_owned(), f.ty)
            })
            .collect();
        let draft = (o.slots[1] != 0).then(|| {
            self.b.record(
                "#collection-add",
                &draft_fields
                    .iter()
                    .map(|(s, t)| (s.as_str(), *t))
                    .collect::<Vec<_>>(),
            )
        });
        o.types = Some((shape, FieldsId(fields.start + schema[0]), draft));
        let boolean = self.ty_id(&Ty::Bool)?;
        let failure = self.ty_id(&failure_type())?;
        let inits = [
            (boolean, self.b.constant(&Value::Bool(true))),
            (boolean, self.b.constant(&Value::Bool(false))),
            (failure, self.b.constant(&Value::Option(None))),
        ];
        for i in 0..3 + 2 * o.slots[2] as usize {
            let subject = if i < 3 {
                o.decl.name.as_str()
            } else {
                let ordinal = u32::try_from((i - 3) / 2).unwrap();
                let named = k::cl_col_job_named(
                    &o.receipt,
                    o.generation,
                    o.builder,
                    ordinal,
                    &subjects,
                    &o.slots,
                )
                .unwrap();
                let write = (named >> 32) as usize;
                assert_eq!(subjects[write], named as u32);
                results[write].unwrap()
            };
            let mut name = vec![0; subject.len() + 32];
            let encoded = k::cl_col_slot(
                subject.as_bytes(),
                u32::try_from(i).expect("projection exceeds u32"),
                &mut name,
                &mut o.counts,
            )
            .unwrap();
            let (ty, init) = inits[(encoded >> 32) as usize];
            o.statuses.push(
                self.b
                    .slot(
                        std::str::from_utf8(&name[..encoded as u32 as usize]).unwrap(),
                        ty,
                        init,
                    )
                    .0,
            );
        }
        self.origin = Some(o);
        Ok(())
    }

    pub(super) fn origin_subject(
        &mut self,
        list: &Expr,
        scope: &Scope,
        locals: u16,
    ) -> Result<(Code, Ty), LowerError> {
        let mut code = [0; 5];
        if let Some(o) = self.origin.as_ref().filter(|o| o.subject(list, &mut code)) {
            assert_eq!(code[0], Opcode::List as u8);
            let n = u32::from_le_bytes(code[1..].try_into().unwrap());
            let ty = Ty::List(Box::new(Ty::Record(o.decl.shape.clone())));
            let (code, ty, _) = self.collection_admit(&[5, 0, n, 0, 0], &[], locals, ty);
            return Ok((code, ty));
        }
        self.collection_code(list, scope, locals)
            .map(|(code, ty, _)| (code, ty))
    }

    pub(super) fn origin_status(
        &mut self,
        asm: &mut Asm,
        name: &str,
        args: &[Expr],
        scope: &Scope,
    ) -> Option<Ty> {
        let o = self.origin.as_mut()?;
        let [Expr::Ident(target, at)] = args else {
            return None;
        };
        let slots = match scope.status_ref(target, *at, &self.types.shapes)? {
            StatusRef::Collection(_) => o.statuses.get(..3)?.to_vec(),
            StatusRef::Write(at) => {
                let (p, f) = o.binding(o.lookup(at))?;
                vec![p.0, f.0]
            }
            _ => return None,
        };
        let mut code = [0; 8];
        let size = k::cl_origin_status(name.as_bytes(), &slots, &mut code, &mut o.counts).unwrap();
        if size == 0 {
            return None;
        }
        assert!(matches!(size, 5 | 7));
        asm.collection_append(&code[..size as usize]);
        Some(if code[7] == 1 {
            failure_type()
        } else {
            Ty::Bool
        })
    }

    pub(super) fn origin_write(
        &mut self,
        asm: &mut Asm,
        args: &[Expr],
        at: Span,
        scope: &Scope,
        mut locals: u16,
        bind_id: bool,
    ) -> Result<(), LowerError> {
        let o = self.origin.as_mut().unwrap();
        let w = o.lookup(at);
        let op = o.table[6 * w as usize + 4];
        let binding = o.binding(w);
        let (shape, key, draft) = o.types.unwrap();
        let constructor = match &args[0] {
            Expr::Call(_, fields, _) => Some(fields.as_slice()),
            _ => None,
        };
        let request = k::cl_col_input(op, constructor.is_some()).unwrap();
        let argument = if request as u32 == 3 {
            self.collection_code(&args[0], scope, locals)?.0
        } else {
            let input = match request as u32 {
                1 => constructor.unwrap(),
                2 => args,
                4 => {
                    return err(
                        "lower-collection-argument",
                        "give the collection write a row constructor",
                        args[0].span(),
                    )
                }
                _ => unreachable!(),
            };
            let schema = self.b.plan().type_(shape).fields;
            let fields = self.types.shapes.map[&o.decl.shape].clone();
            let n = fields.len();
            let ids = symbols(fields.iter().map(|(name, _)| Some(name.as_str())).chain(
                input.iter().map(|e| match e {
                    Expr::NamedArg(name, ..) => Some(name.as_str()),
                    _ => None,
                }),
            ));
            let names = &ids[n..];
            let mut dst = vec![0; 3 + 4 * n];
            #[cfg(test)]
            let rescan = o.rescan_seed && op == 2;
            #[cfg(not(test))]
            let rescan = false;
            let result = if rescan {
                assert_eq!(
                    k::cl_col_rescan(
                        u32::try_from(n).expect("projection exceeds u32"),
                        names,
                        &mut dst,
                        &mut o.counts
                    )
                    .unwrap(),
                    0
                );
                k::cl_col_pack(
                    op,
                    u32::try_from(n).expect("projection exceeds u32"),
                    key.0 - schema.start,
                    &mut dst,
                    &mut o.counts,
                )
            } else {
                k::cl_col_arguments(
                    op,
                    u32::try_from(n).expect("projection exceeds u32"),
                    key.0 - schema.start,
                    names,
                    &mut dst,
                    &mut o.counts,
                )
            }
            .unwrap();
            if result == 1 {
                return err(
                    "lower-collection-argument",
                    format!("supply the {} field", fields[dst[0] as usize].0),
                    args[0].span(),
                );
            }
            assert_eq!(result, 0);
            let mut body = Asm::new();
            let base = locals;
            let types: Vec<_> = schema
                .iter()
                .map(|id| self.b.plan().field(id).ty.0)
                .collect();
            let mut visits = vec![0; 2 * n];
            let emitted = k::cl_col_write_visits(
                self.collection_generation,
                w,
                0,
                u32::try_from(input.len()).unwrap(),
                schema.start,
                &types,
                &dst,
                &mut visits,
            )
            .unwrap();
            assert_eq!(emitted, dst[0]);
            let count = emitted as usize;
            let mut commands = vec![0; n + 1];
            let mut span = at;
            for i in 0..=count {
                if i < count {
                    let value = match &input[visits[2 * i] as usize] {
                        Expr::NamedArg(_, v, _) => v.as_ref(),
                        e => e,
                    };
                    span = value.span();
                    let have = if let Some((leaf, ty)) = self.collection_leaf(value, scope)? {
                        let mut piece = [0; 16];
                        let len = k::cl_col_instruction(
                            &leaf,
                            self.collection_generation,
                            0,
                            locals.into(),
                            crate::collection::TypeLoan::new(self.collection_generation).add(&ty),
                            &mut piece,
                        )
                        .unwrap();
                        assert!(len > 0 && len as usize <= piece.len());
                        body.collection_append(&piece[..len as usize]);
                        ty
                    } else {
                        // This expression needs the external checked AST visitor.
                        expr::compile(self, &mut body, value, scope, &mut locals)?
                    };
                    let want = &fields[visits[2 * i + 1] as usize].1;
                    let mut loan = crate::collection::TypeLoan::new(self.collection_generation);
                    let actual = loan.add(&have);
                    let expected = loan.add(want);
                    // Both entities share one spelling namespace for the
                    // directional carrier conversion.
                    let symbols = symbols(loan.text.iter().copied().map(Some));
                    for row in loan.rows[3..].chunks_exact_mut(4) {
                        if row[0] == 1 {
                            row[1] = symbols[row[1] as usize];
                        }
                    }
                    match k::cl_col_coerce(
                        self.collection_generation,
                        0,
                        u32::try_from(i + 1).unwrap(),
                        actual,
                        expected,
                        &loan.rows,
                    )
                    .unwrap()
                    {
                        1 => {}
                        2 => {
                            assert!(!write_instruction(&mut body, 33));
                        }
                        _ => panic!("invalid checked write result"),
                    }
                }
                let len = k::cl_col_locals(
                    u32::try_from(i).expect("projection exceeds u32"),
                    dst[1],
                    dst[0],
                    base.into(),
                    locals.into(),
                    &mut commands,
                )
                .unwrap();
                for &cmd in &commands[..len as usize] {
                    if write_instruction(&mut body, cmd) {
                        crate::next_local(&mut locals, span)?;
                    }
                }
            }
            let ty = if request >> 32 == 1 {
                draft.unwrap()
            } else if request >> 32 == 2 || dst[2] != 0 {
                shape
            } else {
                let numbers = &dst[3 + 3 * n..3 + 3 * n + count];
                let state = self.origin.as_mut().unwrap();
                let cache = &mut state.drafts;
                cache.resize(cache[0] as usize + 3 + count, 0);
                let p = self.b.plan();
                let next = u32::try_from(p.types.len()).expect("projection exceeds u32");
                let result = loop {
                    let result = k::cl_col_job_draft(
                        &mut state.receipt,
                        state.generation,
                        state.builder,
                        next,
                        numbers,
                        cache,
                        &mut state.draft_index,
                    )
                    .unwrap();
                    if result != u64::MAX - 1 {
                        assert_ne!(result, u64::MAX, "invalid draft storage");
                        break result;
                    }
                    let size = (state.draft_index.len() - 2).checked_mul(2).unwrap();
                    state.draft_index = vec![0; 2 + size];
                };
                let id = TypesId(result as u32);
                if result >> 32 == 1 {
                    let rows: Vec<_> = numbers
                        .iter()
                        .map(|&i| {
                            let field = p.field(FieldsId(schema.start + i));
                            (p.str(field.name).to_owned(), field.ty)
                        })
                        .collect();
                    assert_eq!(
                        self.b.record(
                            "#collection-set",
                            &rows
                                .iter()
                                .map(|(s, t)| (s.as_str(), *t))
                                .collect::<Vec<_>>()
                        ),
                        id
                    );
                }
                id
            };
            let (prefix, labels, fixups) = body.collection_parts();
            let mut bytes = vec![0; prefix.len() + 6];
            let encoded = k::cl_col_record(
                ty.0,
                &prefix,
                &labels,
                &fixups,
                self.b.collection_pool(),
                &self.b.collection_ranges(),
                &mut bytes,
            )
            .unwrap();
            let code = Code {
                offset: encoded as u32,
                len: (encoded >> 32) as u32,
            };
            assert_eq!(code.len as usize, bytes.len());
            self.b.collection_install(code, bytes);
            code
        };
        let mut site = [0; 9];
        let o = self.origin.as_mut().unwrap();
        let (pending, failure) = binding.unwrap_or((SlotsId(NONE), SlotsId(NONE)));
        assert_eq!(
            k::cl_origin_write(
                &o.window,
                op,
                asm.position(),
                argument.offset,
                argument.len,
                pending.0,
                failure.0,
                bind_id,
                &mut site,
                &mut o.counts
            )
            .unwrap(),
            0
        );
        asm.collection_append(&[
            u8::try_from(site[7]).unwrap(),
            u8::try_from(site[8]).unwrap(),
        ]);
        let slot = |v| (v != NONE).then_some(SlotsId(v));
        o.sites.push(WriteSite {
            action: ActionsId(site[0]),
            statement_offset: site[1],
            operation: [
                Operation::Add,
                Operation::Put,
                Operation::Remove,
                Operation::Set,
            ][site[2] as usize],
            argument: Code {
                offset: site[3],
                len: site[4],
            },
            result: slot(site[5]),
            pending: slot(site[6]),
        });
        if let Some(sites) = &mut self.sites {
            sites.writes.push((site[1].into(), at))
        }
        trace("write");
        Ok(())
    }
}
