use super::{k, store, tables};
use exact_apple_session::CoreEngine;
use exact_engine_api::*;
use exact_image_api::ImageSize;
use exact_scene as scene;
use std::cell::RefCell;

pub struct ImageProducer {
    inner: scene::Producer,
}
impl ImageProducer {
    pub fn new(session: u64) -> Result<Self, String> {
        Ok(Self {
            inner: scene::Producer::new(session, 1)?,
        })
    }
    pub fn snapshot(&self) -> &scene::Snapshot {
        self.inner.snapshot()
    }
}

pub struct CoreImageScene {
    pub producer: ImageProducer,
    store: RefCell<store::bindings::host::Session>,
}
fn verdict(code: u32) -> Verdict {
    Verdict::ALL[code as usize]
}

impl CoreImageScene {
    pub fn new(id: u64) -> Result<Self, String> {
        let mut store = store::owner();
        assert!(store.get_mut().scene(0, id).unwrap());
        Ok(Self {
            producer: ImageProducer::new(id)?,
            store,
        })
    }
    #[cfg(test)]
    pub fn applied_size(&self, node: u32) -> Option<(f32, f32)> {
        let mut sizes = self.store.borrow_mut();
        sizes.has(0, node).unwrap().then(|| {
            let d = sizes.get(0, node).unwrap();
            (f32::from_bits(d as u32), f32::from_bits((d >> 32) as u32))
        })
    }
    pub fn take(&mut self, e: &mut CoreEngine) -> Result<Option<scene::Revision>, String> {
        self.take_with_access(e, false)
    }
    pub fn project_live(&self, e: &CoreEngine) -> Result<Option<scene::Tables>, String> {
        let projected = e.project_tables()?;
        if k::aim_projection(true, projected.is_some()).unwrap() == 0 {
            return Ok(None);
        };
        let (images, vectors) = e.image_and_vector_rows()?;
        convert_tables(projected.unwrap(), &images, &vectors, true).map(Some)
    }
    pub fn take_with_access(
        &mut self,
        e: &mut CoreEngine,
        access: bool,
    ) -> Result<Option<scene::Revision>, String> {
        self.take_inner(e, access, false)
    }
    #[cfg(feature = "reports")]
    pub fn take_paired_with_access(
        &mut self,
        e: &mut CoreEngine,
        access: bool,
    ) -> Result<Option<scene::Revision>, String> {
        self.take_inner(e, access, true)
    }
    fn take_inner(
        &mut self,
        e: &mut CoreEngine,
        access: bool,
        paired: bool,
    ) -> Result<Option<scene::Revision>, String> {
        let mut phase = 0;
        let mut inner = None::<Acknowledgement>;
        let mut publication = None::<scene::Revision>;
        let mut parents = Vec::<u32>::new();
        loop {
            let h = inner.unwrap_or(Acknowledgement::new(0, 0, 0));
            let op = self
                .store
                .get_mut()
                .take_step(
                    0,
                    phase,
                    self.producer.snapshot().header.revision,
                    inner.is_some(),
                    h.session,
                    h.revision,
                    h.generation,
                    publication.is_some(),
                    paired,
                    publication.as_ref().is_some_and(|r| r.header.whole != 0),
                    publication.as_ref().is_some_and(|r| !r.removals.is_empty()),
                    !parents.is_empty(),
                )
                .unwrap();
            match op {
                0 => return Ok(None),
                1 => {
                    inner = e.take_revision()?.map(|r| {
                        Acknowledgement::new(
                            r.header.session,
                            r.header.revision,
                            r.header.generation,
                        )
                    });
                    phase = 1;
                }
                2 => {
                    self.producer.inner = scene::Producer::new(h.session, h.generation)?;
                    phase = 2;
                }
                3 => {
                    let projected = e.project_companion_snapshot()?;
                    if k::aim_projection(false, projected.is_some()).unwrap() == 0 {
                        return Ok(None);
                    };
                    let (t, i, v, p) = projected.unwrap();
                    parents = p;
                    publication = self
                        .producer
                        .inner
                        .walked(convert_tables(t, &i, &v, access)?)?;
                    phase = 3;
                }
                4 => {
                    let _ = e.acknowledge(h);
                    return Ok(None);
                }
                5 => return Ok(publication),
                #[cfg(feature = "reports")]
                6 => {
                    let r = publication.as_mut().unwrap();
                    let held = self.producer.inner.acknowledged_tables();
                    if k::aim_pair_source(held.is_some()).unwrap() {
                        r.replaces =
                            super::pairs::collect(self.store.get_mut(), held.unwrap(), r, &parents);
                    }
                    return Ok(publication);
                }
                _ => unreachable!(),
            }
        }
    }
    fn finish(
        &mut self,
        e: &mut CoreEngine,
        a: Acknowledgement,
        refuse: bool,
        dialogs: bool,
        #[cfg(exact_native)] commands: &mut Vec<DialogCommand>,
    ) -> Verdict {
        let h = self.producer.snapshot().header;
        let mut phase = 0;
        let mut v = Verdict::Accepted;
        loop {
            let mut ack = [0; 3];
            let op = self
                .store
                .get_mut()
                .flight_step(
                    0,
                    phase,
                    h.revision,
                    h.generation,
                    a.session,
                    a.revision,
                    a.generation,
                    refuse,
                    dialogs,
                    v as u32,
                    &mut ack,
                )
                .unwrap();
            let inner = Acknowledgement::new(ack[0], ack[1], ack[2] as u32);
            match op {
                32 => {
                    let ack = scene::Acknowledgement::new(a.session, a.revision, a.generation);
                    v = self
                        .producer
                        .inner
                        .acknowledge(&ack)
                        .map_or(Verdict::OutOfOrder, |_| Verdict::Accepted);
                    phase = 1;
                }
                33 => {
                    v = e.acknowledge(inner);
                    phase = 2;
                }
                36 => {
                    v = e.refuse(inner);
                    phase = 2;
                }
                34 => {
                    self.producer.inner.refused();
                    phase = 3;
                }
                #[cfg(exact_native)]
                35 => {
                    match e.acknowledge_dialogs(inner) {
                        Ok(c) => *commands = c,
                        Err(reason) => v = reason,
                    }
                    phase = 2;
                }
                _ => return verdict(op),
            }
        }
    }
    pub fn acknowledge(&mut self, e: &mut CoreEngine, a: Acknowledgement) -> Verdict {
        self.finish(
            e,
            a,
            false,
            false,
            #[cfg(exact_native)]
            &mut Vec::new(),
        )
    }
    pub fn refuse(&mut self, e: &mut CoreEngine, a: Acknowledgement) -> Verdict {
        self.finish(
            e,
            a,
            true,
            false,
            #[cfg(exact_native)]
            &mut Vec::new(),
        )
    }
    #[cfg(exact_native)]
    pub fn acknowledge_dialogs(
        &mut self,
        e: &mut CoreEngine,
        a: Acknowledgement,
    ) -> Result<Vec<DialogCommand>, Verdict> {
        let mut commands = Vec::new();
        match self.finish(e, a, false, true, &mut commands) {
            Verdict::Accepted => Ok(commands),
            v => Err(v),
        }
    }
    #[cfg(exact_native)]
    pub fn set_presented_dialogs(&mut self, e: &mut CoreEngine, open: &[Node]) {
        e.set_presented_dialogs(open)
    }
    pub fn sizes<const SEED: u8>(&mut self, e: &mut CoreEngine, sizes: &[ImageSize]) -> Verdict {
        let h = self.producer.snapshot().header;
        let mut rest = sizes;
        loop {
            let (part, next) = rest.split_at(rest.len().min(65536));
            let sessions: Vec<_> = part.iter().map(|s| s.session).collect();
            let op = k::aim_batch(h.session, &sessions).unwrap();
            if op != 32 {
                return verdict(op);
            }
            if next.is_empty() {
                break;
            }
            rest = next;
        }
        let v = e.image_sizes_for_scene(h.session, h.revision, h.generation, sizes);
        if k::aim_apply_sizes(v as u32).unwrap() {
            for row in sizes {
                let dims = (u64::from(row.height.to_bits()) << 32) | u64::from(row.width.to_bits());
                assert!(self
                    .store
                    .get_mut()
                    .put(0, row.node, dims, row.source.is_empty())
                    .unwrap());
            }
        }
        v
    }
    pub fn dispatch_shown(
        &self,
        e: &mut CoreEngine,
        shown: ShownIdentity,
        t: exact_core_scene::Target,
        mut event: Event,
        #[cfg(exact_native)] secure: bool,
    ) -> Verdict {
        let held = self.producer.snapshot();
        let target = scene::Target::new(t.revision, t.node, t.generation);
        let live = held.resolve(&target).is_ok()
            && super::admission::live(e.node_generation(t.node), t.generation);
        let inner = self
            .store
            .borrow_mut()
            .inner(0, held.header.revision, t.revision)
            .unwrap();
        #[cfg(exact_native)]
        let (native, submit) = (
            matches!(event, Event::Native { .. }),
            matches!(event, Event::Submit { .. }),
        );
        #[cfg(not(exact_native))]
        let (native, submit, secure) = (false, false, false);
        let op = k::aim_dispatch(
            self.producer.inner.session(),
            shown.construction.session,
            live,
            e.posted_len() != 0,
            secure,
            native,
            submit,
            matches!(event, Event::Observed { .. }),
            inner,
        )
        .unwrap();
        let v = match op {
            32 => e.post(event),
            33 => {
                #[cfg(exact_native)]
                let mode = k::aim_shown_input(
                    native,
                    submit,
                    matches!(event, Event::Text { .. }),
                    matches!(
                        event,
                        Event::Native {
                            kind: exact_core_scene::NativeEvent::Key,
                            ..
                        }
                    ),
                )
                .unwrap();
                #[cfg(exact_native)]
                if mode & 4 != 0 {
                    match &mut event {
                        Event::Native { target, .. } | Event::Submit { target } => {
                            target.revision = inner
                        }
                        _ => unreachable!(),
                    }
                }
                #[cfg(exact_native)]
                let input = match (mode & 3, event) {
                    (1, Event::Text { node, text }) => ShownInput::text(node, text, secure),
                    (2, Event::Native { target, value, .. }) => {
                        ShownInput::key(target, value, secure)
                    }
                    (0, other) => ShownInput::from(other),
                    _ => unreachable!(),
                };
                #[cfg(not(exact_native))]
                let input = ShownInput::from(event);
                e.post_shown(shown, inner, t.generation, input)
            }
            _ => return verdict(op),
        };
        if k::aim_run_posted(v as u32).unwrap() {
            e.run()
        } else {
            v
        }
    }
    #[cfg(any(feature = "reports", test))]
    pub fn scroll_target<const OLD: bool>(
        &self,
        e: &CoreEngine,
        t: exact_core_scene::Target,
    ) -> Result<bool, String> {
        let held = self.producer.snapshot();
        let item = held.item(t.node);
        if !k::aim_scroll_target(
            t.revision,
            held.header.revision,
            OLD,
            held.inert(t.node),
            item.is_some(),
            t.generation,
            item.map_or(0, |v| v.node.generation),
            item.map_or(0, |v| v.node.flags),
        )
        .unwrap()
        {
            return Ok(false);
        }
        let Some(core) = e.project_tables()? else {
            return Ok(false);
        };
        match k::aim_visible(OLD, e.image_scroll_visible(t.node, t.generation)).unwrap() {
            0 => return Ok(false),
            1 => return Ok(true),
            _ => {}
        }
        let mut remaining = 0;
        for row in &core.items {
            remaining = k::aim_scroll_cursor(remaining, row.node.node, t.node).unwrap();
            if remaining == 0 {
                continue;
            }
            let n = row.node;
            let shown = held.item(n.node);
            let other = shown.map_or_else(scene::Node::default, |r| r.node);
            let a = core.sides.scroll_extents.get(&u64::from(n.node));
            let b = held.row::<scene::ScrollExtent>(n.node);
            let step = k::aim_scroll_row(
                remaining,
                shown.is_some(),
                n.generation,
                other.generation,
                n.width,
                n.height,
                other.width,
                other.height,
                a.is_some(),
                b.is_some(),
                a.map_or(0., |r| r.0.width),
                a.map_or(0., |r| r.0.height),
                b.map_or(0., |r| r.0.width),
                b.map_or(0., |r| r.0.height),
                &row.children,
                shown.map_or(&[][..], |r| &r.children),
            )
            .unwrap();
            match step {
                0 => return Ok(false),
                1 => return Ok(true),
                n => remaining = n - 1,
            }
        }
        Ok(false)
    }
}
