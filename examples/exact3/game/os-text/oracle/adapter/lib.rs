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
    let n = k::got_line_words(raw).unwrap() as usize;
    let mut w = vec![0; 5 + text.len().max(n / 5) * 10];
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
        let engine = Self::new_fallback();
        #[cfg(target_vendor = "apple")]
        {
            let mut engine = engine;
            engine.apple = Some(apple_ffi::AppleCoreText::new());
            engine.name = "CoreText";
            k::got_reset(&mut engine.state, 4).unwrap();
            return engine;
        }
        #[cfg(not(target_vendor = "apple"))]
        engine
    }
    pub fn new_fallback() -> Self {
        let mut state = vec![0; 4 + MAX_MEMO_GLYPHS * 5];
        k::got_reset(&mut state, 1).unwrap();
        Self {
            state,
            pool: vec![],
            name: "Fallback",
            bridge: None,
            #[cfg(target_vendor = "apple")]
            apple: None,
        }
    }
    pub fn set_host_bridge(&mut self, name: &'static str, bridge: Arc<dyn OsTextBridge>) {
        self.name = name;
        self.bridge = Some(bridge);
        #[cfg(target_vendor = "apple")]
        {
            self.apple = None;
        }
        k::got_reset(&mut self.state, 2).unwrap();
    }
    pub fn set_android_bridge(&mut self, b: Arc<dyn OsTextBridge>) {
        self.set_host_bridge("AndroidCanvas", b)
    }
    pub fn backend_name(&self) -> &'static str {
        self.name
    }
    pub fn cache_len(&self) -> usize {
        self.state[1] as usize
    }
    pub fn rasterize_calls(&self) -> u64 {
        self.state[2]
    }
    #[cfg(target_vendor = "apple")]
    pub fn apple_face_count(&self) -> usize {
        self.apple.as_ref().map_or(0, |a| a.face_count())
    }
    #[cfg(target_vendor = "apple")]
    pub fn apple_face_name(&self, i: u32) -> Option<&str> {
        self.apple.as_ref()?.face_name(i)
    }
    fn shaped(&mut self, text: &str, size: f32, bold: bool, color: u32, deco: u8) -> Vec<u32> {
        let mut request = [0];
        let op = k::got_shape_request(&self.state, size.to_bits(), &mut request).unwrap();
        let size = f32::from_bits(request[0]);
        #[cfg(target_vendor = "apple")]
        if op == 4 {
            let a = self.apple.as_mut().unwrap();
            let l = a.shape_line(text, size, bold, color, deco);
            let mut w = vec![
                l.baseline.to_bits(),
                l.used.to_bits(),
                l.height.to_bits(),
                0,
                size.to_bits(),
            ];
            for run in l.runs {
                for (i, g) in run.glyphs.into_iter().enumerate() {
                    w[3] += 1;
                    w.extend([
                        u32::from(i == 0),
                        run.face_index,
                        run.color_rgba,
                        run.decorations.into(),
                        g.gid.into(),
                        g.x.to_bits(),
                        g.y.to_bits(),
                        g.advance.to_bits(),
                        g.source_start,
                        g.source_end,
                    ]);
                }
            }
            return w;
        }
        let raw = match op {
            1 => vec![],
            2 => self
                .bridge
                .as_ref()
                .unwrap()
                .shape_line(text, size, bold)
                .unwrap_or_default(),
            _ => unreachable!(),
        };
        shape(text, &raw, size, color, deco)
    }
    pub fn shape_line(
        &mut self,
        text: &str,
        size: f32,
        bold: bool,
        color: u32,
        deco: u8,
    ) -> ExglLine {
        line(&self.shaped(text, size, bold, color, deco), 0)
    }
    pub fn shape_banner_doc(&mut self, lines: &[(&str, f32, bool, u32, u8)], gap: f32) -> ExglDoc {
        let mut source = vec![];
        let mut dst = Vec::with_capacity(lines.len());
        let mut y = 0;
        for (i, &(text, size, bold, color, deco)) in lines.iter().enumerate() {
            let at = source.len() + usize::from(i != 0);
            source.resize(at + text.len(), 0);
            let mut w = self.shaped(text, size, bold, color, deco);
            let next = k::got_banner(
                &mut w,
                &mut source,
                at as u32,
                text.as_bytes(),
                y,
                gap.to_bits(),
            )
            .unwrap();
            dst.push(line(&w, y));
            y = next;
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
