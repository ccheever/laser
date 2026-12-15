mod vm;
use exact_plan::collection::{CollectionPlan, Operation};
use exact_plan::TypeKind;
use std::any::Any;
use vm::Vm;

pub struct PageLinks;
impl PageLinks {
    pub const PAGED: Self = Self;
}
pub struct ProjectedOrderLinks;
impl ProjectedOrderLinks {
    pub const PROJECTED: Self = Self;
}
pub struct WindowLinks(u32);
impl WindowLinks {
    pub const EXTENDED: Self = Self(1);
    #[cfg(debug_assertions)]
    pub const DOUBLE_VALIDATION: Self = Self(2);
    #[cfg(debug_assertions)]
    pub const DOUBLE_DIFF: Self = Self(3);
}

fn kind(k: TypeKind) -> u32 {
    match k {
        TypeKind::Number => 1,
        TypeKind::Bool => 2,
        TypeKind::String => 3,
        _ => 0,
    }
}
fn operation(o: Operation) -> u32 {
    match o {
        Operation::Add => 1,
        Operation::Put => 2,
        Operation::Set => 3,
        Operation::Remove => 4,
    }
}
pub fn notebook_write_stamps(opened: &CollectionPlan) -> bool {
    let v = Vm::new();
    let p = opened.plan();
    let d = opened.declaration();
    let order = v.vec(0, d.order.iter().copied().map(u32::from));
    let id = v.call(47, &[order, d.authority as u32]);
    if id == OS_NONE {
        return false;
    }
    let fields = v.vec(
        0,
        p.fields.iter().map(|f| {
            let wire = match p.type_(f.ty).kind {
                TypeKind::Number => 0,
                TypeKind::Bool => 1,
                TypeKind::String => 2,
                _ => 3,
            };
            v.block(&[v.text(p.str(f.name)), wire])
        }),
    );
    let resources = v.vec(0, p.resources.iter().map(|r| v.text(p.str(r.source))));
    let ops = v.vec(0, d.sites.iter().map(|s| operation(s.operation)));
    let view = v.block(&[order, d.authority as u32, resources]);
    v.call(36, &[v.text(&p.app_id), v.text(&d.name), fields, ops, view]) != 0
}
impl DrawRefusal {
    pub fn capability(self) -> &'static str {
        message(Vm::new().call(
            52,
            &[match self {
                Self::Missing { .. } => 0,
                Self::Extra { .. } => 1,
                Self::Truncated { .. } => 2,
                Self::Order { .. } => 3,
            }],
        ))
    }
}
pub struct OriginState {
    vm: Vm,
    declarations: BTreeMap<u32, Declaration>,
    markers: BTreeMap<u32, (Vec<u32>, Vec<usize>)>,
    sites: Vec<u32>,
    live: RefCell<Option<Box<dyn FnMut() -> [u8; 16]>>>,
    tracker: Option<Box<dyn Any>>,
    reply: Option<Box<dyn Any>>,
    #[cfg(debug_assertions)]
    pub kept_current: bool,
    #[cfg(debug_assertions)]
    pub unfenced: bool,
    #[cfg(debug_assertions)]
    pub no_retake: bool,
    #[cfg(debug_assertions)]
    pub retake_kept: bool,
    #[cfg(debug_assertions)]
    pub page_seed: PageSeed,
    #[cfg(test)]
    base: Run,
    #[cfg(test)]
    presented: Run,
    #[cfg(test)]
    admitted: Vec<Admitted>,
}
impl OriginState {
    pub fn new(
        declaration: Declaration,
        window: SlotsId,
        key_index: usize,
        sets: BTreeMap<usize, Vec<u32>>,
        viewport: f64,
        epoch: u64,
        draws: Draws,
    ) -> Self {
        let v = Vm::new();
        let d = &declaration;
        v.set(OS_KEY, v.index(key_index));
        v.set(OS_NAME, v.text(&d.name));
        v.set(OS_PITCH, v.number(d.pitch));
        v.wide(6, &[OS_EPOCH], epoch);
        v.set(OS_WINDOW, window.0);
        v.set(OS_PENDING, d.pending.0);
        v.set(OS_CURRENT, d.current.0);
        v.set(OS_FAILURE, d.failure.0);
        v.set(OS_RELEASE, (!cfg!(any(test, debug_assertions))) as u32);
        let second = d
            .served
            .as_ref()
            .and_then(|part| part.second_key)
            .map_or(OS_NONE, |id| id.0);
        v.call(45, &[d.authority as u32, SERVED as u32, d.key.0, second]);
        v.call(50, &[v.vec(0, d.order.iter().copied().map(u32::from))]);
        let live = match draws {
            Draws::Live(f) => Some(f),
            Draws::Replay(q) => {
                v.set(OS_REPLAY, v.vec(0, q.into_iter().map(|d| v.put_draw(d))));
                None
            }
        };
        let mut markers = BTreeMap::new();
        let mut sites = vec![];
        for (i, s) in d.sites.iter().enumerate() {
            let places = sets.get(&i).map_or(0, |p| v.vec(0, p.iter().copied()));
            let site = v.block(&[
                s.action.0,
                s.statement_offset,
                operation(s.operation),
                s.pending.map_or(u32::MAX, |x| x.0),
                s.result.map_or(u32::MAX, |x| x.0),
                places,
                0,
            ]);
            v.call(15, &[site]);
            sites.push(site);
        }
        for s in &d.sites {
            markers.entry(s.action.0).or_insert_with(|| {
                let words = v.items(v.call(16, &[s.action.0])).collect::<Vec<_>>();
                words.chunks_exact(2).map(|p| (p[0], p[1] as usize)).unzip()
            });
        }
        v.wide(9, &[], viewport.to_bits());
        v.call(56, &[]);
        Self {
            declarations: BTreeMap::from([(v.get(OS_NAME), declaration)]),
            vm: v,
            markers,
            sites,
            live: RefCell::new(live),
            tracker: None,
            reply: None,
            #[cfg(debug_assertions)]
            kept_current: false,
            #[cfg(debug_assertions)]
            unfenced: false,
            #[cfg(debug_assertions)]
            no_retake: false,
            #[cfg(debug_assertions)]
            retake_kept: false,
            #[cfg(debug_assertions)]
            page_seed: PageSeed::None,
            #[cfg(test)]
            base: Default::default(),
            #[cfg(test)]
            presented: Default::default(),
            #[cfg(test)]
            admitted: vec![],
        }
    }
    fn sync(&self) -> &Vm {
        self.vm.collect();
        #[cfg(debug_assertions)]
        {
            let v = &self.vm;
            v.set(OS_KEEP, self.kept_current as u32);
            v.set(OS_UNFENCED, self.unfenced as u32);
            v.set(OS_NO_RETAKE, self.no_retake as u32);
            v.set(OS_RETAKE_KEPT, self.retake_kept as u32);
            v.set(OS_PAGE_SEED, self.page_seed as u32);
        }
        &self.vm
    }
    pub fn with_window_links(self, l: Option<&'static WindowLinks>) -> Self {
        self.vm.set(OS_EXT, l.map_or(0, |w| w.0));
        self
    }
    pub fn with_paging(self, l: Option<&'static PageLinks>) -> Self {
        self.vm.set(OS_PAGED, l.is_some() as u32);
        self
    }
    pub fn with_projected_order(
        self,
        s: Option<(usize, bool, &'static ProjectedOrderLinks)>,
    ) -> Self {
        self.vm
            .set(OS_ORDER, s.map_or(u32::MAX, |x| self.vm.index(x.0)));
        self.vm.set(OS_DESC, s.is_some_and(|x| x.1) as u32);
        self
    }
    pub fn set_viewport(&mut self, h: f64) -> bool {
        self.sync().wide(9, &[], h.to_bits()) != 0
    }
    pub fn take_owed_read(&mut self) -> bool {
        self.sync().call(10, &[]) != 0
    }
    pub fn unshown_refusals(&self) -> usize {
        self.vm.get(OS_UNSHOWN) as usize
    }
    pub fn limit(&self) -> usize {
        self.vm.get(OS_LIMIT) as usize
    }
    pub fn take_work(&mut self) -> Vec<OriginWork> {
        self.vm.collect();
        let v = &self.vm;
        v.items(v.call(8, &[OS_WORK]))
            .map(|p| match v.get(p) {
                1 => OriginWork::Open,
                2 => OriginWork::Edit {
                    op: v.op(v.get(p + 1)),
                    expected: v.head(v.get(p + 2)),
                    points: v.items(v.get(p + 3)).map(|s| v.point(s)).collect(),
                },
                3 => OriginWork::Read {
                    read: v.load(p + 1),
                    limit: v.get(p + 3) as usize,
                },
                _ => unreachable!(),
            })
            .collect()
    }
    pub fn draws(&self) -> Vec<RecordedDraw> {
        let v = &self.vm;
        v.items(v.get(OS_DRAWS)).map(|p| v.draw(p)).collect()
    }
    pub fn draw_refusal(&self) -> Option<DrawRefusal> {
        let v = &self.vm;
        let p = v.get(OS_REFUSAL);
        if p == 0 {
            return None;
        }
        let turn = v.load(p);
        let d = v.get(p + 2);
        let site = v.get(d + 1);
        Some(match v.get(d) {
            21 => DrawRefusal::Missing { turn, site },
            22 => DrawRefusal::Extra { turn, site },
            23 => DrawRefusal::Truncated {
                turn,
                site,
                len: v.get(d + 2) as usize,
            },
            24 => DrawRefusal::Order {
                turn,
                site,
                recorded: v.get(d + 2),
            },
            _ => unreachable!(),
        })
    }
    pub fn finish_replay(&self) -> Result<(), DrawRefusal> {
        let p = self.vm.call(17, &[]);
        if p == 0 {
            Ok(())
        } else {
            Err(DrawRefusal::Extra {
                turn: self.vm.load(p),
                site: self.vm.get(p + 2),
            })
        }
    }
    pub fn head(&self) -> Option<Head> {
        let p = self.vm.get(OS_HEAD);
        (p != 0).then(|| self.vm.head(p))
    }
    pub fn declaration(&self) -> &Declaration {
        &self.declarations[&self.vm.get(OS_NAME)]
    }
    pub fn superseded(&self, r: u64) -> bool {
        self.vm.wide(12, &[], r) != 0
    }
    pub fn waiting(&self) -> usize {
        self.vm.call(13, &[]) as usize
    }
    pub fn unconfirmed(&self) -> usize {
        self.vm.call(14, &[]) as usize
    }
    pub fn rollbacks_owed(&self) -> usize {
        self.vm.get(OS_ROLLBACKS) as usize
    }
    pub fn concluded(&mut self, refused: bool) {
        self.vm.call(24, &[refused as u32]);
    }
    pub fn markers(&self, a: ActionsId) -> Option<&[u32]> {
        if self.vm.call(51, &[a.0]) == 0 {
            return None;
        }
        self.markers.get(&a.0).map(|x| x.0.as_slice())
    }
    pub fn marker_sites(&self, a: ActionsId) -> Option<&[usize]> {
        if self.vm.call(51, &[a.0]) == 0 {
            return None;
        }
        self.markers.get(&a.0).map(|x| x.1.as_slice())
    }
    pub fn window_slot(&self) -> SlotsId {
        SlotsId(self.vm.get(OS_WINDOW))
    }
    pub fn has_owed(&self) -> bool {
        self.vm.get(self.vm.get(OS_OWED)) != 0
    }
    pub fn turn_ended_pure(
        &mut self,
        _: &Plan,
        accepted: bool,
        wrote: bool,
        logs: &mut Vec<String>,
    ) -> bool {
        self.vm.collect();
        let v = &self.vm;
        let lines = v.call(3, &[]);
        let due = v.call(25, &[accepted as u32, wrote as u32, lines]);
        logs.extend(v.items(lines).map(|l| v.string(l)));
        if v.get(OS_REPLY) == 0 {
            self.reply = None
        }
        due != 0
    }
    pub fn owe(&mut self, writes: Vec<(SlotsId, Value)>) {
        self.vm.collect();
        self.vm.size(writes.len());
        for (s, x) in writes {
            self.vm.call(22, &[s.0, self.vm.put_value(&x)]);
        }
    }
    pub fn projection_reads_ref<T: 'static>(&self) -> Option<&T> {
        if self.vm.get(OS_TRACKER) == 0 {
            return None;
        }
        self.tracker.as_deref()?.downcast_ref()
    }
    pub fn set_projection_reads<T: 'static>(&mut self, t: Option<Box<T>>) {
        self.vm.set(OS_TRACKER, t.is_some() as u32);
        self.tracker = t.map(|b| b as Box<dyn Any>)
    }
    pub fn take_projection_reads<T: 'static>(&mut self) -> Option<Box<T>> {
        self.vm.set(OS_TRACKER, 0);
        self.tracker.take()?.downcast().ok()
    }
    pub fn reply_status_ref<T: 'static>(&self) -> Option<&T> {
        if self.vm.get(OS_REPLY) == 0 {
            return None;
        }
        self.reply.as_deref()?.downcast_ref()
    }
    pub fn set_reply_status<T: 'static>(&mut self, t: Option<Box<T>>) {
        self.vm.set(OS_REPLY, t.is_some() as u32);
        self.reply = t.map(|b| b as Box<dyn Any>)
    }
    pub fn clear_refused_publication(&mut self) -> bool {
        self.vm.call(23, &[]) != 0
    }
    #[cfg(debug_assertions)]
    pub fn live_read(&self) -> Option<(u64, usize)> {
        (self.vm.get(OS_LIVE) != 0)
            .then(|| (self.vm.load(OS_READS), self.vm.get(OS_ASKED) as usize))
    }
    #[cfg(debug_assertions)]
    pub fn set_window_links(&mut self, l: Option<&'static WindowLinks>) {
        self.vm.set(OS_EXT, l.map_or(0, |w| w.0))
    }
    #[cfg(debug_assertions)]
    pub fn set_page_links(&mut self, l: Option<&'static PageLinks>) {
        self.vm.set(OS_PAGED, l.is_some() as u32)
    }
    #[cfg(debug_assertions)]
    pub fn set_limit(&mut self, n: usize) {
        self.vm.set(OS_LIMIT, self.vm.size(n))
    }
    #[cfg(debug_assertions)]
    pub fn force_demand_read(&mut self) {
        self.vm.collect();
        self.vm.call(11, &[]);
    }
    #[cfg(debug_assertions)]
    pub fn ask_is_out(&self) -> bool {
        self.vm.get(OS_ASK) == 1
    }
    pub fn fits(&self, answer: &OriginAnswer) -> Result<(), &'static str> {
        let v = self.sync();
        match v.call(18, &[v.answer(answer)]) {
            0 => Ok(()),
            n => Err(message(n)),
        }
    }
    pub fn apply_answer_pure(
        &mut self,
        answer: OriginAnswer,
        current: bool,
    ) -> (bool, Option<String>, &'static str) {
        let v = self.sync();
        let a = v.answer(&answer);
        let due = v.call(19, &[a, current as u32]);
        if due == 2 {
            panic!("fits");
        }
        let log = v.get(OS_LOG);

        (
            due != 0,
            (log != 0).then(|| v.string(log)),
            message(v.get(OS_WHAT)),
        )
    }
    pub fn begin_publish(&mut self) -> Vec<(SlotsId, Value)> {
        self.vm.collect();
        self.vm.writes(self.vm.call(20, &[]))
    }
    pub fn conclude_publish(
        &mut self,
        owed: Vec<(SlotsId, Value)>,
        stood: bool,
        mark: bool,
    ) -> Vec<(SlotsId, Value)> {
        let v = self.sync();
        let offer = v.vec(
            0,
            owed.iter()
                .map(|(slot, val)| v.call(2, &[slot.0, v.put_value(val)])),
        );
        v.writes(v.call(21, &[offer, stood as u32, mark as u32]))
    }

    pub fn capture_with<const STAMPED: bool, E>(
        &self,
        plan: &Plan,
        action: ActionsId,
        body_len: usize,
        slots: &[Value],
        eval_body: impl FnOnce(
            &[u32],
            &mut dyn FnMut(
                usize,
                &[Value],
                bool,
                &mut dyn FnMut(exact_plan::Code, &[(SlotsId, Value)], &[Value]) -> Result<Value, E>,
            ) -> Result<Option<Value>, E>,
        ) -> Result<(), E>,
        on_refusal: impl Fn(usize, &'static str) -> E,
    ) -> Result<Vec<(SlotsId, Value)>, E> {
        self.vm.collect();
        let Some((offsets, sites)) = self.markers(action).zip(self.marker_sites(action)) else {
            return Ok(vec![]);
        };
        let v = &self.vm;
        let kinds = v.vec(
            0,
            plan.type_(self.declaration().shape)
                .fields
                .iter()
                .map(|id| kind(plan.type_(plan.field(id).ty).kind)),
        );
        let overrides = v.writes(v.call(26, &[kinds, STAMPED as u32]));
        let mut hook = |at: usize,
                        locals: &[Value],
                        binds: bool,
                        eval: &mut dyn FnMut(
            exact_plan::Code,
            &[(SlotsId, Value)],
            &[Value],
        ) -> Result<Value, E>| {
            if v.wide(54, &[v.size(sites.len())], at as u64) != 0 {
                panic!("index out of bounds");
            }
            let i = sites[at];
            let site = &self.declaration().sites[i];
            let pc = site.statement_offset as usize;
            let mut status = v.call(27, &[v.index(i)]);
            if status == 100 {
                let bytes = self.live.borrow_mut().as_mut().unwrap()();
                let live = v.vec(0, bytes.into_iter().map(u32::from));
                status = v.call(27, &[v.index(i), live]);
            }
            if status != 0 {
                return Err(on_refusal(pc, message(status)));
            }
            let arg = eval(site.argument, &overrides, locals)?;
            v.set(
                self.sites[i] + 6,
                v.text(plan.str(plan.action(action).name)),
            );
            let old = |slot: Option<SlotsId>| {
                slot.map_or(0, |s| slots.get(s.0 as usize).map_or(0, |x| v.put_value(x)))
            };
            let missing = v.call(55, &[v.index(i), v.size(slots.len())]);
            let status = v.call(
                28,
                &[
                    v.index(i),
                    v.put_value(&arg),
                    old(site.pending),
                    old(site.result),
                    binds as u32,
                ],
            );
            if status != 0 {
                return Err(on_refusal(pc, message(status)));
            }
            if missing != 0 {
                panic!("index out of bounds");
            }
            let made = v.get(v.get(OS_JOB) + 6);
            Ok((made != 0).then(|| v.value(made)))
        };
        eval_body(offsets, &mut hook)?;
        let p = v.call(29, &[]);
        Vm::stamp_status(v.get(OS_PANIC));
        if p == 0 {
            Err(on_refusal(body_len, message(22)))
        } else {
            Ok(v.writes(p))
        }
    }
}
