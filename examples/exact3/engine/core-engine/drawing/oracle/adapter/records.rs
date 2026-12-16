use super::drawing::{Door, DrawingCapability};
use draw_k as k;
use exact_engine_api::{
    CanvasDrawing, DrawBox, DrawCause, DrawEnvironment, DrawFailure, DrawIdentity, DrawList,
    DrawRequest, DrawStamp, Reply, Verdict,
};
use exact_plan::Value;

pub(super) type CanvasKey = (u32, u32);

#[derive(Clone)]
pub(super) struct SurfaceInputs {
    pub(super) node: u32,
    pub(super) name: String,
    pub(super) names: Vec<String>,
    pub(super) values: Vec<Value>,
}

mod transport {
    extern crate alloc;
    include!(env!("CE_DRAW_TRANSPORT"));
}

struct Packed {
    name: String,
    names: Vec<String>,
    header: Vec<u8>,
    arguments: Vec<u8>,
}
impl Packed {
    fn new(raw: SurfaceInputs) -> Self {
        let mut header = vec![
            Value::Number(f64::from(raw.node)),
            Value::from(raw.name.as_str()),
        ];
        header.extend(raw.names.iter().map(|s| Value::from(s.as_str())));
        Self {
            name: raw.name,
            names: raw.names,
            header: transport::items(&header),
            arguments: transport::items(&raw.values),
        }
    }
    fn same(&self, store: &mut Store, slot: u32) -> bool {
        let same =
            |a: &[u8], b: &[u8]| match draw_deps::ce_drawing_values(a, b, true, &mut []).unwrap() {
                0 => false,
                1 => true,
                _ => panic!("invalid Plan value loan"),
            };
        same(&self.header, &part(store, slot, 1, 0))
            && same(&self.arguments, &part(store, slot, 2, 0))
    }
    fn bytes(arguments: Vec<u8>) -> Vec<u8> {
        let mut out = vec![0; arguments.len()];
        let n = draw_deps::ce_drawing_values(&arguments, &[], false, &mut out).unwrap();
        assert!(n as usize <= out.len());
        out.truncate(n as usize);
        out
    }
}

type Store = k::payload::host::Session;

fn part(store: &mut Store, slot: u32, kind: u32, index: u32) -> Vec<u8> {
    let n = u32::try_from(store.read_part(0, slot, kind, index, &mut []).unwrap()).unwrap();
    let mut dst = vec![0; n as usize];
    assert_eq!(
        store.read_part(0, slot, kind, index, &mut dst).unwrap(),
        n as u64
    );
    dst
}

// The two borrowed lookup results must outlive a call into K.
struct Payload {
    name: String,
    failure: Option<DrawFailure>,
}

pub(super) struct DrawRecords {
    store: Store,
    registry: std::cell::RefCell<k::registry::host::Session>,
    loans: Vec<Option<Payload>>,
}

impl Default for DrawRecords {
    fn default() -> Self {
        let mut store = Store::new(1).unwrap();
        store.create(0).unwrap();
        let mut registry = k::registry::host::Session::new(1).unwrap();
        registry.create(0).unwrap();
        assert!(registry.reg_init(0).unwrap());
        Self {
            store,
            registry: std::cell::RefCell::new(registry),
            loans: vec![None],
        }
    }
}

fn key(pair: CanvasKey) -> u64 {
    u64::from(pair.0) | (u64::from(pair.1) << 32)
}

fn layout_words(content: DrawBox, env: DrawEnvironment) -> [u64; 6] {
    let color = env
        .current_color
        .map_or(0, |v| (1 << 32) | u64::from(u32::from_be_bytes(v)));
    [
        content.x.to_bits().into(),
        content.y.to_bits().into(),
        content.width.to_bits().into(),
        content.height.to_bits().into(),
        color | (u64::from(env.rtl) << 33),
        u64::from(env.p3),
    ]
}

fn content(r: &[u64]) -> DrawBox {
    let f = |i: usize| f32::from_bits(r[i] as u32);
    DrawBox {
        x: f(17),
        y: f(18),
        width: f(19),
        height: f(20),
    }
}

fn identity(r: &[u64], session: u64, incarnation: &DrawStamp) -> DrawIdentity {
    DrawIdentity {
        session,
        incarnation: incarnation.clone(),
        node: r[0] as u32,
        generation: (r[0] >> 32) as u32,
        version: r[11],
    }
}

fn validate(store: &mut Store, list: &DrawList, ids: &mut Vec<u32>) -> Result<(), DrawFailure> {
    for bytes in &list.lists {
        let start = ids.len();
        ids.resize(start + bytes.len() / 8, 0);
        let mut meta = [0; 2];
        let mut message = [0; 1024];
        let result = draw_deps::canvas_index(
            bytes,
            true,
            ids,
            start.try_into().unwrap(),
            &mut [],
            &mut message,
            &mut meta,
        )
        .unwrap();
        ids.truncate((result >> 32) as usize);
        if result & 0x80000000 != 0 {
            let mut out = vec![0; message.len() + 64];
            let n = store
                .describe(0, &message[..meta[1] as usize], &mut out)
                .unwrap();
            assert!(n <= out.len() as u64);
            out.truncate(n as usize);
            return Err(DrawFailure::Unavailable(String::from_utf8(out).unwrap()));
        }
    }
    Ok(())
}

impl DrawRecords {
    fn slot(&self, pair: CanvasKey) -> u32 {
        self.registry
            .borrow_mut()
            .reg_find(0, key(pair), false)
            .unwrap()
    }
    fn payload(&self, slot: u32) -> &Payload {
        self.loans[slot as usize].as_ref().unwrap()
    }
    fn transfer(&mut self, slot: u32) {
        match self.registry.get_mut().reg_transfer(0).unwrap() {
            0 => (),
            1 => assert!(self.store.set_gradients(0, slot, &[]).unwrap()),
            _ => panic!("Canvas retirement storage exhausted"),
        }
    }
    fn row(&self, slot: u32) -> [u64; 24] {
        let mut words = [0; 24];
        assert!(self
            .registry
            .borrow_mut()
            .reg_row(0, slot, &mut words)
            .unwrap());
        words
    }
    fn invalidate(&mut self, slot: u32) {
        self.transfer(slot);
        let loan = self.loans[slot as usize].as_mut().unwrap();
        self.store.discard(0, slot, true).unwrap();
        loan.failure = None;
    }
    fn remove(&mut self, slot: u32, live: &[u64]) {
        if self.registry.get_mut().reg_remove(0, slot, live).unwrap() {
            self.transfer(slot);
            self.store.discard(0, slot, false).unwrap();
            self.loans[slot as usize] = None;
        }
    }
    pub(super) fn observe(&mut self, live: Vec<(CanvasKey, SurfaceInputs)>, now: f64) {
        let keys: Vec<_> = live.iter().map(|(pair, _)| key(*pair)).collect();
        for i in 1..self.loans.len() {
            self.remove(i as u32, &keys);
        }
        for (pair, inputs) in live {
            let old = self.slot(pair);
            let inputs = Packed::new(inputs);
            let same = old != 0 && inputs.same(&mut self.store, old);
            let slot = self
                .registry
                .get_mut()
                .reg_observe(0, key(pair), now.to_bits(), same)
                .unwrap();
            assert_ne!(slot, 0);
            if slot as usize == self.loans.len() {
                self.loans.push(None);
            }
            if !same {
                if old != 0 {
                    self.invalidate(slot);
                }
                self.store.discard(0, slot, false).unwrap();
                assert!(self.store.append(0, slot, 1, &inputs.header).unwrap());
                assert!(self.store.append(0, slot, 2, &inputs.arguments).unwrap());
                for name in inputs.names {
                    assert!(self.store.append(0, slot, 3, name.as_bytes()).unwrap());
                }
                self.loans[slot as usize] = Some(Payload {
                    name: inputs.name,
                    failure: None,
                });
            }
        }
    }
    pub(super) fn wake(&mut self, resources: Vec<u32>) {
        assert!(self.registry.get_mut().reg_wake(0, &resources).unwrap());
    }
    pub(super) fn laid_out(
        &mut self,
        dark: bool,
        mut read: impl FnMut(CanvasKey) -> Option<(DrawBox, DrawEnvironment)>,
    ) {
        assert!(self.registry.get_mut().reg_appearance(0, dark).unwrap());
        for i in 1..self.loans.len() {
            if self.loans[i].is_none() {
                continue;
            }
            let raw = self.row(i as u32)[0];
            let pair = (raw as u32, (raw >> 32) as u32);
            match read(pair) {
                Some(input) => {
                    let _ = self.check_layout(pair, Some(input));
                }
                None => self.remove(i as u32, &[]),
            }
        }
    }
    pub(super) fn check_layout(
        &mut self,
        pair: CanvasKey,
        input: Option<(DrawBox, DrawEnvironment)>,
    ) -> Result<(), Verdict> {
        let slot = self.slot(pair);
        let words = input.map(|(b, e)| layout_words(b, e));
        let v = self
            .registry
            .get_mut()
            .reg_layout(0, slot, words.as_ref().map_or(&[][..], |s| &s[..]))
            .unwrap();
        if v == 6 {
            self.invalidate(slot)
        }
        if v == 0 {
            Ok(())
        } else {
            Err(Verdict::ALL[v as usize])
        }
    }
    pub(super) fn check_resources(
        &mut self,
        pair: CanvasKey,
        resources: &super::draw_resources::Resources,
    ) -> Result<(), Verdict> {
        let slot = self.slot(pair);
        let (stamp, block) = resources.status(&self.payload(slot).name);
        let v = self
            .registry
            .get_mut()
            .reg_resources(0, slot, stamp, block != 0)
            .unwrap();
        if v == 6 {
            self.invalidate(slot)
        }
        if v == 0 {
            Ok(())
        } else {
            Err(Verdict::ALL[v as usize])
        }
    }
    pub(super) fn take(
        &mut self,
        session: u64,
        incarnation: &DrawStamp,
        scale: f64,
        time_ms: f64,
        #[cfg(exact_app_calls)] resources: &super::draw_resources::Resources,
    ) -> Result<Vec<DrawRequest<DrawingCapability>>, String> {
        let mut out = Vec::new();
        loop {
            let slot = self.registry.get_mut().reg_next(0).unwrap();
            if slot == 0 {
                break;
            }
            #[cfg(exact_app_calls)]
            let (stamp, block) = resources.status(&self.payload(slot).name);
            #[cfg(not(exact_app_calls))]
            let (stamp, block) = (0, 0);
            let wait = block;
            match self
                .registry
                .get_mut()
                .reg_take(0, slot, wait, stamp, scale.to_bits())
                .unwrap()
            {
                0 => continue,
                1 => (),
                5 => {
                    assert!(self.registry.get_mut().reg_finish(0, 0, true).unwrap());
                    return Err("draw versions exhausted; reopen the session".into());
                }
                _ => unreachable!(),
            }
            let r = &self.row(slot);
            let identity = identity(r, session, incarnation);
            let names = (0..self.store.extent(0, slot, 3).unwrap())
                .map(|i| String::from_utf8(part(&mut self.store, slot, 3, i)).unwrap())
                .collect();
            out.push(DrawRequest {
                capability: DrawingCapability(Door::Draw(identity.clone())),
                identity,
                surface: self.payload(slot).name.clone(),
                names,
                args: Packed::bytes(part(&mut self.store, slot, 2, 0)),
                content: content(r),
                environment: DrawEnvironment {
                    current_color: (r[21] & (1 << 32) != 0).then(|| (r[21] as u32).to_be_bytes()),
                    rtl: r[21] >> 33 != 0,
                    p3: r[22] != 0,
                },
                scale,
                time_ms,
                mounted_ms: f64::from_bits(r[23]),
                cause: [
                    DrawCause::Mount,
                    DrawCause::Arguments,
                    DrawCause::Geometry,
                    DrawCause::Style,
                ][r[13] as usize],
                recorder: r[12],
            });
        }
        assert!(self
            .registry
            .get_mut()
            .reg_finish(0, out.len().try_into().unwrap(), false)
            .unwrap());
        Ok(out)
    }
    pub(super) fn queue_room(&mut self, n: usize) {
        assert!(self.registry.get_mut().reg_room(0, n as u64).unwrap());
    }
    pub(super) fn retirements(&mut self) -> Vec<u64> {
        let reg = self.registry.get_mut();
        let n = reg.reg_retirements(0, &mut []).unwrap();
        let mut dst = vec![0; n as usize];
        assert_eq!(reg.reg_retirements(0, &mut dst).unwrap(), n);
        dst
    }
    pub(super) fn surface_by_node(&self, node: u32) -> Option<&str> {
        self.loans[self
            .registry
            .borrow_mut()
            .reg_find(0, node.into(), true)
            .unwrap() as usize]
            .as_ref()
            .map(|p| p.name.as_str())
    }
    pub(super) fn failure_by_node(&self, node: u32) -> Option<&DrawFailure> {
        self.loans[self
            .registry
            .borrow_mut()
            .reg_find(0, node.into(), true)
            .unwrap() as usize]
            .as_ref()?
            .failure
            .as_ref()
    }
    pub(super) fn check(&self, pair: CanvasKey, version: u64) -> Result<(), Verdict> {
        let v = self
            .registry
            .borrow_mut()
            .reg_check(0, key(pair), version)
            .unwrap();
        if v == 0 {
            Ok(())
        } else {
            Err(Verdict::ALL[v as usize])
        }
    }
    pub(super) fn deliver_checked(&mut self, pair: CanvasKey, reply: Reply) -> Verdict {
        let slot = self.slot(pair);
        let p = self.loans[slot as usize].as_mut().unwrap();
        let (tag, list, failure) = match reply {
            Reply::Drawn(Ok(list)) => {
                let n = self.store.get_gradients(0, slot, &mut []).unwrap();
                let mut ids = vec![0; n as usize];
                assert_eq!(self.store.get_gradients(0, slot, &mut ids).unwrap(), n);
                match validate(&mut self.store, &list, &mut ids) {
                    Ok(()) => {
                        assert!(self.store.set_gradients(0, slot, &ids).unwrap());
                        (0, Some(list), None)
                    }
                    Err(e) => (3, None, Some(e)),
                }
            }
            Reply::Drawn(Err(DrawFailure::Full)) => (1, None, None),
            Reply::Drawn(Err(e)) => (2, None, Some(e)),
            _ => (
                4,
                None,
                Some(DrawFailure::Unavailable(
                    "use a draw reply for a draw capability".into(),
                )),
            ),
        };
        let v = self.registry.get_mut().reg_deliver(0, slot, tag).unwrap();
        if tag != 1 {
            p.failure = failure;
            self.store.discard(0, slot, true).unwrap();
            if let Some(list) = list {
                for bytes in list.lists {
                    assert!(self.store.append(0, slot, 4, &bytes).unwrap());
                }
                if list.wants_frame {
                    assert!(self.store.append(0, slot, 5, &[]).unwrap());
                }
            }
        }
        self.transfer(slot);
        Verdict::ALL[v as usize]
    }
    pub(super) fn mounting(&self) -> bool {
        self.registry.borrow_mut().reg_mounting(0).unwrap()
    }
    pub(super) fn ready(&self) -> bool {
        self.registry.borrow_mut().reg_ready(0).unwrap()
    }
    pub(super) fn publish(
        &mut self,
        session: u64,
        incarnation: &DrawStamp,
        scale: f64,
        revision: u64,
    ) -> Vec<CanvasDrawing> {
        let mut out = Vec::new();
        loop {
            let result = self.registry.get_mut().reg_publish(0).unwrap();
            if result == 0 {
                return out;
            }
            let slot = result as u32;
            let r = &self.row(slot);
            let list = DrawList {
                lists: (0..self.store.extent(0, slot, 4).unwrap())
                    .map(|i| part(&mut self.store, slot, 4, i))
                    .collect(),
                wants_frame: self.store.extent(0, slot, 5).unwrap() != 0,
            };
            self.store.discard(0, slot, true).unwrap();
            out.push(CanvasDrawing {
                identity: identity(r, session, incarnation),
                content: content(r),
                scale,
                revision,
                reset: result >> 32 != 0,
                list,
            });
        }
    }
    pub(super) fn repaint(&mut self) {
        for i in 0..self.loans.len() {
            if self.registry.get_mut().reg_repaint(0, i as u32).unwrap() {
                self.invalidate(i as u32);
            }
        }
    }
    fn counters(&self) -> [u64; 11] {
        let mut dst = [0; 11];
        assert!(self
            .registry
            .borrow_mut()
            .reg_counters(0, &mut dst)
            .unwrap());
        dst
    }
    pub(super) fn counts(&self) -> [usize; 7] {
        let words = self.counters();
        std::array::from_fn(|i| words[i] as usize)
    }
    pub(super) fn visits(&self) -> [usize; 3] {
        let words = self.counters();
        std::array::from_fn(|i| words[i + 7] as usize)
    }
    pub(super) fn seed(&mut self) {
        assert!(self.registry.get_mut().reg_seed(0).unwrap());
    }
}
