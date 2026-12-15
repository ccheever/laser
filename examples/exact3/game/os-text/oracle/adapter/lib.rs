#[cfg(target_vendor = "apple")]
mod apple_ffi;
pub mod decode;
pub mod fallback;
#[cfg(any(test, target_arch = "wasm32"))]
pub mod wasm_ffi;
mod k {
    include!(env!("PORT_ABI"));
}
use exact_game_host::OsTextBridge;
use exact_gpu_painter::{
    ExglDoc, ExglGlyph, ExglLine, ExglRun, GlyphBitmap, GlyphRasterizer, EXGL_MAX_VERSION,
};
use std::sync::Arc;
pub const MAX_MEMO_GLYPHS: usize = 512;

fn shape(text: &str, raw: &[u8], size: f32, color: u32, deco: u8) -> Vec<u32> {
    // Oversized host packets cannot satisfy the EXSL size contract.
    let raw = if u32::try_from(raw.len()).is_ok() {
        raw
    } else {
        &[]
    };
    let words = k::got_shape_space(text.as_bytes(), raw).expect("line byte length");
    assert_ne!(words, 0, "shaped line exceeds the u32 ABI");
    let mut w = vec![0; words as usize];
    let used = k::got_shape(
        text.as_bytes(),
        raw,
        size.to_bits(),
        color,
        deco.into(),
        &mut w,
    )
    .unwrap();
    w.truncate(used as usize);
    w
}
fn line(w: &[u32], y: u32) -> ExglLine {
    let f = f32::from_bits;
    let mut runs = Vec::<ExglRun>::new();
    for g in w[5..].chunks_exact(10) {
        if g[0] != 0 {
            runs.push(ExglRun {
                face_index: g[1],
                size_bits: w[4],
                color_rgba: g[2],
                decorations: g[3] as u8,
                glyphs: vec![],
            });
        }
        runs.last_mut().unwrap().glyphs.push(ExglGlyph {
            gid: g[4] as u16,
            x: f(g[5]),
            y: f(g[6]),
            advance: f(g[7]),
            source_start: g[8],
            source_end: g[9],
        });
    }
    ExglLine {
        origin_x: 0.,
        origin_y: f(y),
        baseline: f(w[0]),
        used: f(w[1]),
        height: f(w[2]),
        runs,
    }
}
pub struct OsGlyphEngine {
    state: Vec<u64>,
    pool: Vec<u8>,
    name: &'static str,
    bridge: Option<Arc<dyn OsTextBridge>>,
    #[cfg(target_vendor = "apple")]
    apple: Option<apple_ffi::AppleCoreText>,
}
impl Default for OsGlyphEngine {
    fn default() -> Self {
        Self::new()
    }
}
impl OsGlyphEngine {
    pub fn new() -> Self {
        Self::open(0)
    }
    pub fn new_fallback() -> Self {
        Self::open(1)
    }
    fn open(request: u32) -> Self {
        let mut engine = Self {
            state: vec![0; k::got_inspect(&[], 4).unwrap() as usize],
            pool: vec![],
            name: "",
            bridge: None,
            #[cfg(target_vendor = "apple")]
            apple: None,
        };
        engine.install(request, "", None);
        engine
    }
    fn install(&mut self, request: u32, name: &'static str, bridge: Option<Arc<dyn OsTextBridge>>) {
        let mut slots = [0; 2];
        k::got_install(
            &mut self.state,
            request,
            cfg!(target_vendor = "apple"),
            &mut slots,
        )
        .unwrap();
        match slots[0] {
            0 => {}
            1 => self.bridge = None,
            #[cfg(target_vendor = "apple")]
            2 => self.apple = None,
            _ => unreachable!(),
        }
        match slots[1] {
            0 => {}
            1 => {
                self.name = name;
                self.bridge = bridge;
            }
            #[cfg(target_vendor = "apple")]
            2 => self.apple = Some(apple_ffi::AppleCoreText::new()),
            _ => unreachable!(),
        }
    }
    pub fn set_host_bridge(&mut self, name: &'static str, bridge: Arc<dyn OsTextBridge>) {
        self.install(2, name, Some(bridge));
    }
    pub fn set_android_bridge(&mut self, bridge: Arc<dyn OsTextBridge>) {
        self.install(3, "", Some(bridge));
    }
    pub fn backend_name(&self) -> &'static str {
        match k::got_inspect(&self.state, 2).unwrap() {
            1 => "Fallback",
            2 => self.name,
            3 => "AndroidCanvas",
            4 => "CoreText",
            _ => unreachable!(),
        }
    }
    pub fn cache_len(&self) -> usize {
        k::got_inspect(&self.state, 0).unwrap() as usize
    }
    pub fn rasterize_calls(&self) -> u64 {
        k::got_inspect(&self.state, 1).unwrap()
    }
    #[cfg(target_vendor = "apple")]
    pub fn apple_face_count(&self) -> usize {
        match k::got_inspect(&self.state, 3).unwrap() {
            2 => self.apple.as_ref().unwrap().face_count(),
            _ => 0,
        }
    }
    #[cfg(target_vendor = "apple")]
    pub fn apple_face_name(&self, i: u32) -> Option<&str> {
        match k::got_inspect(&self.state, 3).unwrap() {
            2 => self.apple.as_ref().unwrap().face_name(i),
            _ => None,
        }
    }
    pub fn shape_line(
        &mut self,
        text: &str,
        size: f32,
        bold: bool,
        color: u32,
        deco: u8,
    ) -> ExglLine {
        let mut request = [0];
        let op = k::got_shape_request(&self.state, size.to_bits(), &mut request).unwrap();
        let size = f32::from_bits(request[0]);
        let raw = match op {
            1 => vec![],
            2 => self
                .bridge
                .as_ref()
                .unwrap()
                .shape_line(text, size, bold)
                .unwrap_or_default(),
            #[cfg(target_vendor = "apple")]
            4 => {
                return self
                    .apple
                    .as_mut()
                    .unwrap()
                    .shape_line(text, size, bold, color, deco)
            }
            _ => unreachable!(),
        };
        line(&shape(text, &raw, size, color, deco), 0)
    }
    pub fn shape_banner_doc(&mut self, lines: &[(&str, f32, bool, u32, u8)], gap: f32) -> ExglDoc {
        let mut source = vec![];
        let mut dst = Vec::with_capacity(lines.len());
        let mut doc = [0; 5];
        loop {
            let item = lines.get(doc[0] as usize);
            let bytes = item.map_or(0, |t| u32::try_from(t.0.len()).expect("line byte length"));
            if !k::got_doc_next(
                &mut doc,
                u32::try_from(lines.len()).expect("line count"),
                bytes,
            )
            .unwrap()
            {
                assert!(item.is_none(), "document source exceeds the u32 ABI");
                break;
            }
            let &(text, size, bold, color, deco) = item.unwrap();
            source.resize(doc[4] as usize, 0);
            let mut line = self.shape_line(text, size, bold, color, deco);
            let mut spans: Vec<_> = line
                .runs
                .iter()
                .flat_map(|run| &run.glyphs)
                .flat_map(|g| [g.source_start, g.source_end])
                .collect();
            let y = k::got_doc_finish(
                &mut doc,
                &mut spans,
                &mut source,
                text.as_bytes(),
                line.height.to_bits(),
                gap.to_bits(),
            )
            .unwrap();
            line.origin_x = 0.;
            line.origin_y = f32::from_bits(y);
            for (g, p) in line
                .runs
                .iter_mut()
                .flat_map(|run| &mut run.glyphs)
                .zip(spans.chunks_exact(2))
            {
                g.source_start = p[0];
                g.source_end = p[1];
            }
            dst.push(line);
        }
        ExglDoc {
            version: EXGL_MAX_VERSION,
            flags: 0,
            rtl: false,
            source_text: String::from_utf8(source).unwrap(),
            lines: dst,
        }
    }
}
impl GlyphRasterizer for OsGlyphEngine {
    fn rasterize(&mut self, face: u32, gid: u16, bits: u32) -> Option<GlyphBitmap> {
        let mut hit = [0; 2];
        let request = k::got_lookup(&mut self.state, face, gid.into(), bits, &mut hit).unwrap();
        let raw = match request {
            0 => None,
            1 => fallback::rasterize(face, gid, bits)
                .as_ref()
                .map(decode::encode_rasterized_glyph),
            2 => self
                .bridge
                .as_ref()
                .unwrap()
                .rasterize_glyph(face, gid, f32::from_bits(bits)),
            3 => {
                return decode::decode_rasterized_glyph(
                    &self.pool[hit[0] as usize..][..hit[1] as usize],
                )
            }
            #[cfg(target_vendor = "apple")]
            4 => self
                .apple
                .as_mut()
                .unwrap()
                .rasterize(face, gid, bits)
                .as_ref()
                .map(decode::encode_rasterized_glyph),
            _ => unreachable!(),
        }
        .filter(|bytes| u32::try_from(bytes.len()).is_ok())
        .unwrap_or_default();
        loop {
            let need = k::got_store(
                &mut self.state,
                &mut self.pool,
                face,
                gid.into(),
                bits,
                &raw,
            )
            .unwrap();
            if need == 0 {
                break;
            }
            self.pool.resize(need as usize, 0);
        }
        decode::decode_rasterized_glyph(&raw)
    }
}
