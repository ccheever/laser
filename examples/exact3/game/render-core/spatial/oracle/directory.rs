
#[derive(Default)]
struct SpatialChunk {
    head: k::RcSpatialHead,
    bands: Vec<k::RcSpatialBand>,
}
#[derive(Default)]
struct SpatialDirectory(Vec<SpatialChunk>);

fn spatial_sample(key: u64, end: u32, b: Option<Box3>) -> k::RcSpatialBand {
    k::RcSpatialBand {
        key, end, present: b.is_some() as u32,
        bounds: b.map(Box3::raw).unwrap_or_default(),
    }
}

// Unchanged tests build a first/rest fixture with private Rust fields.
// Decode only that input. Filtering uses the same table in both builds.
#[cfg(all(test, debug_assertions))]
impl SpatialDirectory {
    fn push(&mut self, chunk: ChunkBox) {
        let bands = std::iter::once(chunk.first).chain(chunk.rest)
            .map(|b| spatial_sample(b.key, b.end, b.bounds)).collect();
        self.0.push(SpatialChunk {
            head: k::RcSpatialHead {
                row: chunk.representative.unwrap_or(u32::MAX),
                dirty: chunk.dirty as u32,
            },
            bands,
        });
    }
}
