// The actual arrival module drives this recording renderer. Its state owns
// one model and a compressed colour pool. Nothing here chooses a transfer.
use crate::producer::encode_mod::{encode, PAYLOAD};
use crate::{AlphaMode, Material};
use exact_game_asset::{
    model::{ModelRecord, Node, Part, NONE},
    model_picture::Encoding,
    Arrival, Entry, Kind, Refused, Shelf,
};
use std::{cell::RefCell, rc::Rc};
mod inputs {
    use exact_game_asset::{
        model::{self, Material, Part, NONE},
        model_picture::{self, Encoding},
        Cells, Entry, Kind, Place, Sampling,
    };
    use exact_game_core::data::Hasher;
    include!("inputs.rs");
    pub fn scene() -> (Vec<u8>, Vec<u8>, Entry, Entry) {
        let model = unit_model(13);
        let pic = encoded_picture(256, true, Encoding::Astc8x8);
        let a = model_entry(7, 31, &model);
        let b = picture_entry(13, 32, &pic, 256, true, Encoding::Astc8x8, 65);
        (model, pic, a, b)
    }
}
use exact_gpu_device::Format;
include!("pool.rs");
const POOLS: [&str; 6] = ["a", "b", "c", "d", "e", "f"];
struct Held {
    entry: Entry,
    geometry: Option<u32>,
    kinds: Vec<usize>,
    parts: Vec<Part>,
    nodes: Vec<Node>,
    payloads: Vec<u32>,
    ready: bool,
}
struct State {
    registered: bool,
    shelf: Shelf,
    catalogue: Vec<u8>,
    models: Vec<Held>,
    encodings: [Encoding; 6],
    resident: [[u64; 4]; 6],
    unwritten_placeholders: u8,
    culling: Option<Bounds>,
}
struct Bounds;
impl Bounds {
    fn arrive(&self, r: &mut Renderer, _: &State, models: &[usize]) {
        r.put(&[7, models.len() as u32, models[0] as u32]);
    }
}
struct ModelAssets<M: Mode>(Rc<RefCell<State>>, M);
trait Mode: Clone {
    fn motion(&self) -> Option<&Rc<RefCell<dyn Motion>>>;
}
impl Mode for () {
    fn motion(&self) -> Option<&Rc<RefCell<dyn Motion>>> {
        None
    }
}
trait Motion {
    fn admit(&self, a: &mut Arrival, d: u64, b: Vec<u8>) -> Result<(), exact_game_asset::Missed>;
    fn open(&mut self, h: u64, b: Vec<u8>) -> Result<Vec<u8>, Refused>;
    fn material(&self, h: u64, p: usize, b: &mut [u8]);
}
trait Moving: Mode {
    fn animation(&self) -> &Rc<RefCell<dyn Motion>>;
}
#[path = "original_arrival.rs"]
mod original;
#[derive(Default)]
pub struct Renderer {
    events: Vec<u8>,
    material: Vec<u8>,
    pixel_offset: u32,
}
impl Renderer {
    fn put(&mut self, v: &[u32]) {
        let mut row = [0; 12];
        row[..v.len()].copy_from_slice(v);
        for w in row {
            self.events.extend(w.to_le_bytes());
        }
    }
    fn write_vertices(&mut self, _: u32, first: u32, bytes: &[u8]) {
        self.put(&[2, first, bytes.len() as u32]);
    }
    fn write_indices(&mut self, _: u32, first: u32, values: &[u32]) {
        self.put(&[3, first, values[0], values[1], values[2]]);
    }
    fn write_payload(&mut self, p: u32, bytes: &[u8]) {
        self.put(&[4, p]);
        self.material.extend(bytes);
    }
    fn write_layer_mip(
        &mut self,
        name: &str,
        layer: u32,
        mip: u32,
        [x, y, w, h]: [u32; 4],
        bytes: &[u8],
    ) {
        let i = POOLS.iter().position(|s| *s == name).unwrap() as u32;
        if layer == 0 {
            self.put(&[6, i, bytes.len() as u32]);
        } else {
            self.put(&[
                5,
                i,
                layer,
                mip,
                x,
                y,
                w,
                h,
                self.pixel_offset,
                bytes.len() as u32,
            ]);
            self.pixel_offset += bytes.len() as u32;
        }
    }
    fn asset_ready(&mut self) {
        self.put(&[8]);
    }
}
pub fn harvest() {
    use original::{ArrivalFault::*, ModelArrival};
    let (model, pic, a, b) = inputs::scene();
    let cat = exact_game_asset::catalogue::write(256, [0; 2], &[a, b], &[]);
    for (name, v) in [("mesh", &model), ("pixels", &pic), ("scene", &cat)] {
        std::fs::write(format!("{name}.bin"), v).unwrap();
    }
    let mut rows = Vec::new();
    let shelf = Shelf::default();
    let _arrival = Arrival::models(&shelf, cat.clone(), 31, 256).unwrap();
    for mask in 0..32u32 {
        let mut bytes = model.clone();
        let m = &mut bytes[208..304];
        let flags = [0, 1, 2, 4, 5, 6][mask as usize % 6];
        for (j, value) in [0.2f32, 0.3, 0.5, 0.75, 4.0, 0.1, 0.8, 0.7, 0.6, 0.45]
            .iter()
            .enumerate()
        {
            m[j * 4..][..4].copy_from_slice(&value.to_le_bytes());
        }
        m[40] = flags;
        m[44] = (mask % 3 != 0) as u8;
        if m[44] != 0 {
            m[88..92].copy_from_slice(&0.72f32.to_le_bytes());
            m[92..96].copy_from_slice(&0.61f32.to_le_bytes());
        }
        for j in 0..5 {
            let pic = if mask & (1 << j) != 0 { 0 } else { NONE };
            m[48 + 8 * j..][..4].copy_from_slice(&pic.to_le_bytes());
            m[52 + 8 * j] = [10, 9, 6, 5, 2][j];
        }
        let r = ModelRecord::read(&bytes).unwrap();
        rows.extend(&bytes);
        rows.extend(original::observe(&shelf, &r, 0));
        rows.extend(u32::from((flags & 3) * 2 + ((flags >> 2) & 1)).to_le_bytes());
    }
    std::fs::write("factors.bin", rows).unwrap();
    let mut traces = Vec::new();
    for (case, fault) in [
        None,
        Some(LastWhole),
        Some(RowAStep),
        Some(WrittenAgain),
        Some(StaleBounds),
        None,
    ]
    .into_iter()
    .enumerate()
    {
        let held = Held {
            entry: a,
            geometry: Some(1),
            kinds: vec![0],
            parts: vec![],
            nodes: vec![],
            payloads: vec![9],
            ready: false,
        };
        let mut state = State {
            registered: true,
            shelf: Shelf::default(),
            catalogue: cat.clone(),
            models: vec![held],
            encodings: [Encoding::Rgba8; 6],
            resident: [[0; 4]; 6],
            unwritten_placeholders: 62,
            culling: Some(Bounds),
        };
        state.encodings[0] = Encoding::Astc8x8;
        if case == 3 || case == 5 {
            state.resident[0][1] = 2;
        }
        let shared = Rc::new(RefCell::new(state));
        let mut stream = ModelArrival::<()>::new(ModelAssets(shared.clone(), ()), 31, 256).unwrap();
        if let Some(fault) = fault {
            stream.inject(fault);
        }
        assert_eq!(stream.wanted().collect::<Vec<_>>(), [a.digest]);
        assert_eq!(
            stream.record(a.digest, vec![]),
            Err((Refused::Digest, a.handle))
        );
        stream.record(a.digest, model.clone()).unwrap();
        assert_eq!(stream.wanted().collect::<Vec<_>>(), [b.digest]);
        let mut r = Renderer {
            pixel_offset: 16,
            ..Renderer::default()
        };
        assert!(!stream.step(&mut r).unwrap());
        assert_eq!(stream.written(), 0);
        assert!(r.events.is_empty());
        stream.record(b.digest, pic.clone()).unwrap();
        let mut steps = 0;
        let mut rows = Vec::new();
        for bound in [0, 35, 36, 71, 36, 23, 24, 127, 128, 15, 16, 99, 1024, 256]
            .into_iter()
            .chain(std::iter::repeat(2048))
            .take(160)
        {
            stream.bound(bound);
            let done = stream.step(&mut r).unwrap();
            let mut header = Renderer::default();
            header.put(&[
                0,
                bound,
                stream.written(),
                done as u32,
                (r.events.len() / 48) as u32,
            ]);
            rows.extend(header.events);
            rows.append(&mut r.events);
            steps += 1u32;
            if done {
                break;
            }
        }
        assert!(shared.borrow().models[0].ready);
        traces.extend(steps.to_le_bytes());
        traces.extend(rows);
        assert_eq!(r.material.len(), 128);
        std::fs::write("payload.bin", r.material).unwrap();
    }
    std::fs::write("transfers.bin", traces).unwrap();
}
