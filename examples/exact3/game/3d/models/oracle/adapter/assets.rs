use exact_game_asset::model_picture::Encoding as PoolEncoding;
use exact_gpu_device::Capabilities as PoolCaps;
use g3_native as mk;

fn pool(e: &Entry) -> usize {
    mk::g3_model_pool(e.size[0], e.border).unwrap() as usize
}
fn pool_shape(i: usize, count: u32, enc: PoolEncoding) -> (u32, u32, u32) {
    let q = mk::g3_model_pool_shape(i as u32, count, enc as u32).unwrap();
    assert_eq!(q.op, 1);
    (q.first, q.count, q.offset as u32)
}
fn pool_format(enc: PoolEncoding, colour: bool) -> Format {
    let q = mk::g3_model_pool_shape(if colour { 0 } else { 3 }, 0, enc as u32).unwrap();
    match q.target {
        0 => Format::Rgba8Unorm,
        1 => Format::Rgba8UnormSrgb,
        10 => Format::Astc4x4Unorm,
        11 => Format::Astc4x4UnormSrgb,
        12 => Format::Astc8x8Unorm,
        13 => Format::Astc8x8UnormSrgb,
        14 => Format::Bc7RgbaUnorm,
        15 => Format::Bc7RgbaUnormSrgb,
        tag => panic!("unexpected Format tag {tag}"),
    }
}
fn white_block(enc: PoolEncoding) -> Vec<u8> {
    let mut dst = [0; 16];
    let n = mk::g3_model_white(enc as u32, &mut dst).unwrap();
    dst[..n as usize].to_vec()
}

fn model_refusal(status: u32) -> Refused {
    use Refused::*;
    [
        Short,
        Magic,
        Kind,
        Version,
        Field,
        Empty,
        Overflow,
        Length,
        Grid,
        Rect,
        Samples,
        Order,
        Place,
        Palette,
        Index,
        Digest,
        Unlike,
        Absent,
        Bound,
        UnsupportedEncoding,
    ][(status - 820) as usize]
}

impl ModelAssets {
    pub fn new(shelf: Shelf, catalogue: &[u8]) -> Result<Self, Refused> {
        Self::with_capabilities(shelf, catalogue, PoolCaps::default())
    }
    pub fn with_capabilities(
        shelf: Shelf,
        catalogue: &[u8],
        capabilities: PoolCaps,
    ) -> Result<Self, Refused> {
        let submit = |plan: &mut [u32]| {
            mk::g3_model_assets_new(
                catalogue,
                capabilities.contains(PoolCaps::TEXTURE_COMPRESSION_ASTC),
                capabilities.contains(PoolCaps::TEXTURE_COMPRESSION_BC),
                shelf.seeded(ReadSeed::PlaceUnchecked),
                shelf.seeded(ReadSeed::CapabilitiesUnchecked),
                plan,
            )
            .unwrap()
        };
        let mut plan = vec![0; 14];
        let mut q = submit(&mut plan);
        if q.status == 1 {
            plan.resize(q.detail as usize, 0);
            q = submit(&mut plan);
        }
        if q.status == 2 {
            let (handle, other, layer, pool) = (
                q.completed,
                q.remaining,
                q.detail % 256,
                POOLS[(q.detail / 256) as usize],
            );
            panic!("M-layer: pictures {handle:#x} and {other:#x} are both on layer {layer} of {pool}: bake each picture into a layer of its own");
        }
        if q.status != 0 {
            return Err(model_refusal(q.status));
        }
        // Materialize the provider's typed entries only at the indices K selected.
        let cat = Catalogue::read(catalogue)?;
        let _ = Arrival::models(&shelf, catalogue.to_vec(), 0, 256)?;
        let mut models = Vec::with_capacity(plan[13] as usize);
        for row in plan[14..].chunks_exact(3) {
            models.push(HeldModel {
                entry: cat.entry(row[0] as usize).unwrap(),
                first: row[1],
                geometry: None,
                payloads: Vec::new(),
                parts: Vec::new(),
                kinds: vec![0; row[2] as usize],
                nodes: Vec::new(),
                ready: false,
                drawn: [[0; 2]; 4],
                stands: Vec::new(),
            });
        }
        Ok(Self(
            Rc::new(RefCell::new(State {
                culling: None,
                shelf,
                catalogue: catalogue.to_vec(),
                models,
                layers: plan[..6].try_into().unwrap(),
                encodings: std::array::from_fn(|i| {
                    PoolEncoding::from_byte(plan[6 + i] as u8).unwrap()
                }),
                unwritten_placeholders: plan[12] as u8,
                resident: [[0; 4]; 6],
                work: Default::default(),
                registered: false,
                plan,
            })),
            (),
        ))
    }
}
