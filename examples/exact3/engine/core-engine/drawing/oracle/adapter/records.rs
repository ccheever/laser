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
    fn same(&self, other: &Self) -> bool {
        let same =
            |a: &[u8], b: &[u8]| match draw_deps::ce_drawing_values(a, b, true, &mut []).unwrap() {
                0 => false,
                1 => true,
                _ => panic!("invalid Plan value loan"),
            };
        same(&self.header, &other.header) && same(&self.arguments, &other.arguments)
    }
    fn bytes(&self) -> Vec<u8> {
        let mut out = vec![0; self.arguments.len()];
        let n = draw_deps::ce_drawing_values(&self.arguments, &[], false, &mut out).unwrap();
        assert!(n as usize <= out.len());
        out.truncate(n as usize);
        out
    }
}

// Payload lifetimes follow slot grants in q. Only the API has the
// typed values and opaque construction stamps.
struct Payload {
    inputs: Packed,
    list: Option<DrawList>,
    failure: Option<DrawFailure>,
    gradients: Vec<u32>,
}

pub(super) struct DrawRecords {
    q: Vec<u64>,
    loans: Vec<Option<Payload>>,
    retired: Vec<u64>,
}

impl Default for DrawRecords {
    fn default() -> Self {
        Self {
            q: vec![0; 16],
            loans: vec![None],
            retired: vec![],
        }
    }
}

fn key(pair: CanvasKey) -> u64 {
    u64::from(pair.0) | (u64::from(pair.1) << 32)
}

fn row(slot: u32) -> usize {
    16 + 24 * (slot as usize - 1)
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

fn validate(list: &DrawList, ids: &mut Vec<u32>) -> Result<(), DrawFailure> {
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
            let error = std::str::from_utf8(&message[..meta[1] as usize]).unwrap();
            return Err(DrawFailure::Unavailable(format!(
                "invalid canvas list: malformed canvas list: {error}"
            )));
        }
    }
    Ok(())
}

impl DrawRecords {
    fn slot(&self, pair: CanvasKey) -> u32 {
        k::ce_drawing_find(&self.q, key(pair), false).unwrap()
    }
    fn payload(&self, slot: u32) -> &Payload {
        self.loans[slot as usize].as_ref().unwrap()
    }
    fn transfer(&mut self, slot: u32) {
        if self.q[3] != 0 {
            self.loans[slot as usize]
                .as_mut()
                .unwrap()
                .gradients
                .clear();
        }
        loop {
            match k::ce_drawing_transfer(&mut self.q, &mut self.retired).unwrap() {
                0 => return,
                1 => self.retired.resize(self.retired.len() * 2 + 1, 0),
                _ => unreachable!(),
            }
        }
    }
    fn invalidate(&mut self, slot: u32) {
        self.transfer(slot);
        let loan = self.loans[slot as usize].as_mut().unwrap();
        loan.list = None;
        loan.failure = None;
    }
    fn remove(&mut self, slot: u32, live: &[u64]) {
        if k::ce_drawing_remove(&mut self.q, slot, live).unwrap() {
            self.transfer(slot);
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
            let same = old != 0 && self.payload(old).inputs.same(&inputs);
            let slot = loop {
                let slot =
                    k::ce_drawing_observe(&mut self.q, key(pair), now.to_bits(), same).unwrap();
                if slot != 0 {
                    break slot;
                }
                self.q.resize(self.q.len() + 24, 0);
                self.loans.push(None);
            };
            if old == 0 {
                self.loans[slot as usize] = Some(Payload {
                    inputs,
                    list: None,
                    failure: None,
                    gradients: vec![],
                });
            } else if !same {
                self.invalidate(slot);
                self.loans[slot as usize].as_mut().unwrap().inputs = inputs;
            }
        }
    }
    pub(super) fn wake(&mut self, resources: Vec<u32>) {
        for name in resources {
            k::ce_drawing_wake(&mut self.q, name).unwrap();
        }
    }
    pub(super) fn laid_out(
        &mut self,
        dark: bool,
        mut read: impl FnMut(CanvasKey) -> Option<(DrawBox, DrawEnvironment)>,
    ) {
        k::ce_drawing_appearance(&mut self.q, dark).unwrap();
        for i in 1..self.loans.len() {
            if self.loans[i].is_none() {
                continue;
            }
            let raw = self.q[row(i as u32)];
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
        let v = k::ce_drawing_layout(
            &mut self.q,
            slot,
            words.as_ref().map_or(&[][..], |s| &s[..]),
        )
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
        let (stamp, block) = resources.status(&self.payload(slot).inputs.name);
        let v = k::ce_drawing_check_resources(&mut self.q, slot, stamp, block != 0).unwrap();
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
            let slot = k::ce_drawing_next(&mut self.q).unwrap();
            if slot == 0 {
                break;
            }
            #[cfg(exact_app_calls)]
            let (stamp, block) = resources.status(&self.payload(slot).inputs.name);
            #[cfg(not(exact_app_calls))]
            let (stamp, block) = (0, 0);
            let wait = block;
            match k::ce_drawing_take(&mut self.q, slot, wait, stamp, scale.to_bits()).unwrap() {
                0 => continue,
                1 => (),
                5 => {
                    k::ce_drawing_finish_take(&mut self.q, 0, true).unwrap();
                    return Err("draw versions exhausted; reopen the session".into());
                }
                _ => unreachable!(),
            }
            let r = &self.q[row(slot)..];
            let identity = identity(r, session, incarnation);
            let inputs = &self.payload(slot).inputs;
            out.push(DrawRequest {
                capability: DrawingCapability(Door::Draw(identity.clone())),
                identity,
                surface: inputs.name.clone(),
                names: inputs.names.clone(),
                args: inputs.bytes(),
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
        k::ce_drawing_finish_take(&mut self.q, out.len().try_into().unwrap(), false).unwrap();
        Ok(out)
    }
    pub(super) fn queue_room(&mut self, n: usize) {
        k::ce_core_drawing_draw_queue_room(&mut self.q, n as u64).unwrap();
    }
    pub(super) fn retirements(&mut self) -> Vec<u64> {
        let n = k::ce_core_drawing_take_draw_retirements(&mut self.q).unwrap();
        self.retired[..n as usize].to_vec()
    }
    pub(super) fn surface_by_node(&self, node: u32) -> Option<&str> {
        self.loans[k::ce_drawing_find(&self.q, node.into(), true).unwrap() as usize]
            .as_ref()
            .map(|p| p.inputs.name.as_str())
    }
    pub(super) fn failure_by_node(&self, node: u32) -> Option<&DrawFailure> {
        self.loans[k::ce_drawing_find(&self.q, node.into(), true).unwrap() as usize]
            .as_ref()?
            .failure
            .as_ref()
    }
    pub(super) fn check(&self, pair: CanvasKey, version: u64) -> Result<(), Verdict> {
        let v = k::ce_drawing_check(&self.q, key(pair), version).unwrap();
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
            Reply::Drawn(Ok(list)) => match validate(&list, &mut p.gradients) {
                Ok(()) => (0, Some(list), None),
                Err(e) => (3, None, Some(e)),
            },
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
        let v = k::ce_drawing_deliver(&mut self.q, slot, tag).unwrap();
        if tag != 1 {
            p.failure = failure;
            p.list = list;
        }
        self.transfer(slot);
        Verdict::ALL[v as usize]
    }
    pub(super) fn mounting(&self) -> bool {
        k::ce_core_drawing_waiting_on_canvas_mount(&self.q, true).unwrap()
    }
    pub(super) fn ready(&self) -> bool {
        k::ce_drawing_ready(&self.q).unwrap()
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
            let result = k::ce_drawing_publish(&mut self.q).unwrap();
            if result == 0 {
                return out;
            }
            let slot = result as u32;
            let r = &self.q[row(slot)..];
            let list = self.loans[slot as usize]
                .as_mut()
                .unwrap()
                .list
                .take()
                .unwrap_or(DrawList {
                    lists: vec![],
                    wants_frame: false,
                });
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
            if k::ce_drawing_repaint(&mut self.q, i as u32).unwrap() {
                self.invalidate(i as u32);
            }
        }
    }
    pub(super) fn counts(&self) -> [usize; 7] {
        std::array::from_fn(|i| self.q[i + 4] as usize)
    }
    pub(super) fn visits(&self) -> [usize; 3] {
        std::array::from_fn(|i| self.q[i + 11] as usize)
    }
    pub(super) fn seed(&mut self) {
        self.q[14] = 1;
    }
}
