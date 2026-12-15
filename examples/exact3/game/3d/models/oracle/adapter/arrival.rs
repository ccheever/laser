use super::*;
use exact_game_asset::Missed;
use exact_game_render_core::Renderer;
use g3_native as k;

pub struct ModelArrival<M: Mode = ()> {
    assets: ModelAssets<M>,
    state: [u64; 29],
    order: Vec<u32>,
    slots: Vec<u32>,
    data: Vec<Option<Vec<u8>>>,
    pending: Vec<u8>,
    models: Vec<usize>,
    materials: Vec<[u8; PAYLOAD]>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArrivalFault {
    LastWhole,
    RowAStep,
    WrittenAgain,
    StaleBounds,
}

impl<M: Mode> ModelArrival<M> {
    pub(super) fn new(assets: ModelAssets<M>, group: u64, bound: u32) -> Result<Self, Refused> {
        let (mut state, mut order, mut slots) = ([0; 29], Vec::new(), Vec::new());
        let s = assets.0.borrow();
        let submit = |state: &mut [u64], order: &mut [u32], slots: &mut [u32]| {
            k::g3_model_assets_group(
                &s.catalogue,
                group,
                bound,
                s.registered,
                assets.1.motion().is_some(),
                state,
                order,
                slots,
            )
            .unwrap()
        };
        let mut q = submit(&mut state, &mut order, &mut slots);
        if q.status == 1 {
            order.resize(q.detail as usize, 0);
            slots.resize(q.remaining as usize, 0);
            q = submit(&mut state, &mut order, &mut slots);
        }
        if q.status != 0 {
            return Err(model_refusal(q.status));
        }
        drop(s);
        Ok(Self {
            assets,
            state,
            order,
            slots,
            data: vec![None; q.detail as usize],
            pending: Vec::new(),
            models: Vec::new(),
            materials: Vec::new(),
        })
    }
    pub fn bound(&mut self, bytes: u32) {
        k::g3_model_arrival_state(0, bytes, false, &mut self.state).unwrap();
    }
    pub fn inject(&mut self, fault: ArrivalFault) {
        k::g3_model_arrival_state(1, fault as u32 + 1, cfg!(debug_assertions), &mut self.state)
            .unwrap();
    }
    pub fn written(&self) -> u32 {
        k::g3_model_arrival_state(3, 0, false, &mut self.state.clone())
            .unwrap()
            .written as u32
    }
    pub fn wanted(&self) -> impl Iterator<Item = u64> + '_ {
        let mut start = 0;
        std::iter::from_fn(move || {
            let s = self.assets.0.borrow();
            let q = k::g3_model_arrival_wanted(
                &s.catalogue,
                &self.state,
                &self.order,
                &self.slots,
                start,
            )
            .unwrap();
            if q.detail == 0 {
                return None;
            }
            start = q.detail;
            Some(q.completed)
        })
    }
    pub fn record(&mut self, digest: u64, bytes: Vec<u8>) -> Result<(), Missed> {
        let s = self.assets.0.borrow();
        let mut copies = vec![0; self.order.len()];
        let q = k::g3_model_arrival_record(
            &s.catalogue,
            &bytes,
            digest,
            &mut self.state,
            &mut self.order,
            &mut self.slots,
            &mut copies,
        )
        .unwrap();
        if q.status != 0 {
            return Err((model_refusal(q.status), q.completed));
        }
        let mut bytes = Some(bytes);
        for &slot in copies[..q.detail as usize].iter().rev() {
            self.data[slot as usize] = if slot == copies[0] {
                bytes.take()
            } else {
                bytes.clone()
            };
        }
        Ok(())
    }
    pub fn step(&mut self, renderer: &mut Renderer) -> Result<bool, Refused> {
        k::g3_model_arrival_state(2, 0, false, &mut self.state).unwrap();
        loop {
            let next =
                k::g3_model_arrival_next(&self.order, &mut self.state, &mut self.slots).unwrap();
            if next.status == 0 {
                return Ok(true);
            }
            if next.detail == 0 {
                return Ok(false);
            }
            let mut s = self.assets.0.borrow_mut();
            let state = &mut *s;
            if next.detail == 2 {
                let q = k::g3_model_arrival_finish(
                    &state.plan,
                    state.unwritten_placeholders as u32,
                    state.culling.is_some(),
                    &mut self.state,
                )
                .unwrap();
                match q.detail {
                    0 => return Ok(false),
                    6 => {
                        let i = q.completed as usize;
                        let enc = state.encodings[i];
                        let bs = enc.block_size();
                        renderer.write_layer_mip(POOLS[i], 0, 0, [0, 0, bs, bs], &white_block(enc));
                        state.unwritten_placeholders = q.remaining as u8;
                    }
                    7 => {
                        if q.completed != 0 {
                            state
                                .culling
                                .as_ref()
                                .unwrap()
                                .arrive(renderer, state, &self.models);
                        }
                        for &i in &self.models {
                            state.models[i].ready = true;
                        }
                        renderer.asset_ready();
                        return Ok(true);
                    }
                    _ => unreachable!(),
                }
                continue;
            }
            let slot = next.completed as usize;
            if next.detail == 1 {
                let bytes = self.data[slot].take().unwrap();
                let e = Catalogue::read(&state.catalogue)?.entry(slot).unwrap();
                self.pending = bytes;
                if e.kind == Kind::Model {
                    if next.remaining != 0 {
                        let motion = self.assets.1.motion().unwrap();
                        self.pending = motion
                            .borrow_mut()
                            .open(e.handle, std::mem::take(&mut self.pending))?;
                    }
                    let mut spans = [0; 7];
                    let q = k::g3_model_arrival_open(
                        &self.pending,
                        &state.plan,
                        &mut self.state,
                        &mut spans,
                    )
                    .unwrap();
                    if q.status != 0 {
                        return Err(model_refusal(q.status));
                    }
                    let i = q.detail as usize;
                    let held = &mut state.models[i];
                    self.materials.clear();
                    for j in 0..q.completed as u32 {
                        let mut bytes = [0; PAYLOAD];
                        let row = k::g3_model_arrival_material(
                            &state.catalogue,
                            &self.pending,
                            &spans,
                            j,
                            &mut bytes,
                        )
                        .unwrap();
                        if row.status != 0 {
                            return Err(model_refusal(row.status));
                        }
                        held.kinds[j as usize] = row.detail as usize;
                        self.materials.push(bytes);
                    }
                    let record = ModelRecord::read(&self.pending)?;
                    held.parts = (0..q.completed as u32)
                        .map(|j| record.part(j).unwrap())
                        .collect();
                    held.nodes = (0..q.remaining as u32)
                        .map(|j| record.node(j).unwrap())
                        .collect();
                    self.models.push(i);
                }
            }
            let mut rect = [0; 7];
            let held = self.models.last().map(|&i| &state.models[i]);
            let geometry = held.and_then(|m| m.geometry);
            let q = k::g3_model_arrival_step(
                &state.catalogue,
                &self.pending,
                &state.plan,
                geometry.is_some(),
                &mut self.state,
                state.resident.as_flattened_mut(),
                &mut rect,
            )
            .unwrap();
            if q.status != 4 {
                return Err(model_refusal(q.status));
            }
            let first = q.completed as usize;
            let n = q.remaining as usize;
            match q.detail {
                0 => return Ok(false),
                1 => self.pending.clear(),
                2 => renderer.write_vertices(
                    geometry.unwrap(),
                    first as u32,
                    &self.pending[rect[0] as usize..][..n * 36],
                ),
                3 => {
                    let mut words = vec![0; 2 * n];
                    assert!(k::g3_model_arrival_indices(
                        &self.pending,
                        first as u32,
                        n as u32,
                        &mut words
                    )
                    .unwrap());
                    renderer.write_indices(geometry.unwrap(), first as u32, &words[..n]);
                    renderer.write_indices(geometry.unwrap(), rect[0], &words[n..]);
                }
                4 => {
                    let held = held.unwrap();
                    let row = &mut self.materials[first];
                    if let Some(motion) = self.assets.1.motion() {
                        motion.borrow().material(held.entry.handle, first, row);
                    }
                    renderer.write_payload(held.payloads[first], row);
                }
                5 => renderer.write_layer_mip(
                    POOLS[rect[0] as usize],
                    rect[1],
                    rect[2],
                    rect[3..].try_into().unwrap(),
                    &self.pending[first..first + n],
                ),
                _ => unreachable!(),
            }
        }
    }
}
