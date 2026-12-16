// Each optional payload has its own arena of capacity one. The page
// owns all scalar values and the handle into each arena.
#[derive(Debug, Clone)]
struct Page {
    live: k::KsEnv,
    segments: Vec<k::KsRect>,
    scale: Option<f32>,
    styles: Option<crate::ControlTextStyles>,
    fonts: Option<crate::ButtonFonts>,
    screen: Option<(f32, f32)>,
    regions: Option<[[f32; 4]; 5]>,
    title: Option<crate::Rect>,
    root: Option<[f32; 4]>,
    local: Option<[f32; 4]>,
}

fn rects(v: &[crate::Rect]) -> Vec<k::KsRect> {
    v.iter()
        .map(|r| k::KsRect {
            xBits: r.x.to_bits(),
            yBits: r.y.to_bits(),
            widthBits: r.width.to_bits(),
            heightBits: r.height.to_bits(),
        })
        .collect()
}
fn shape(x: u8, y: u8) -> u32 {
    u32::from(x) | u32::from(y) << 8
}
fn payload<T: Clone>(source: &Option<T>, handle: u32) -> Option<T> {
    source.as_slice().get(handle as usize).cloned()
}
impl Page {
    fn install(e: Env) -> Self {
        let bits = [
            e.cell_borders,
            e.cell_spaces,
            e.border_scale.is_some(),
            e.control_text_styles.is_some(),
            e.button_fonts.is_some(),
            e.screen.is_some(),
            e.regions.is_some(),
            e.titlebar_area.is_some(),
            e.root_local.is_some(),
            e.local.is_some(),
        ];
        let flags = bits.into_iter().rev().fold(0, |a, b| a << 1 | u32::from(b));
        let meta = [
            e.top.to_bits(),
            e.right.to_bits(),
            e.bottom.to_bits(),
            e.left.to_bits(),
            shape(e.cols, e.rows),
            e.viewport_width.to_bits(),
            e.viewport_height.to_bits(),
            e.root_font_size.to_bits(),
            flags,
        ];
        Self {
            live: k::ks_tree_environment(&meta, e.segments.len().try_into().unwrap()).unwrap(),
            segments: rects(&e.segments),
            scale: e.border_scale,
            styles: e.control_text_styles,
            fonts: e.button_fonts,
            screen: e.screen,
            regions: e.regions,
            title: e.titlebar_area,
            root: e.root_local,
            local: e.local,
        }
    }
    fn read(&self) -> Env {
        let p = &self.live;
        Env {
            top: f32::from_bits(p.topBits),
            right: f32::from_bits(p.rightBits),
            bottom: f32::from_bits(p.bottomBits),
            left: f32::from_bits(p.leftBits),
            cols: p.cols as u8,
            rows: p.rows as u8,
            segments: self
                .segments
                .iter()
                .skip(p.segments as usize)
                .map(|r| {
                    crate::Rect::new(
                        f32::from_bits(r.xBits),
                        f32::from_bits(r.yBits),
                        f32::from_bits(r.widthBits),
                        f32::from_bits(r.heightBits),
                    )
                })
                .collect(),
            viewport_width: f32::from_bits(p.viewportWidthBits),
            viewport_height: f32::from_bits(p.viewportHeightBits),
            cell_borders: p.cellBorders != 0,
            cell_spaces: p.cellSpaces != 0,
            root_font_size: f32::from_bits(p.rootFontSizeBits),
            border_scale: payload(&self.scale, p.borderScale),
            control_text_styles: payload(&self.styles, p.controlTextStyles),
            button_fonts: payload(&self.fonts, p.buttonFonts),
            screen: payload(&self.screen, p.screen),
            regions: payload(&self.regions, p.regions),
            titlebar_area: payload(&self.title, p.titlebarArea),
            root_local: payload(&self.root, p.rootLocal),
            local: payload(&self.local, p.local),
        }
    }
}
