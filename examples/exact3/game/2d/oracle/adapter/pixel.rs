#[derive(Clone, Debug, PartialEq)]
pub struct PixelArt {
    grid: [u32; 4],
    parallax: Vec<(i16, f32)>,
}

impl PixelArt {
    pub fn new([w, h]: [u32; 2]) -> Self {
        let mut grid = [0; 4];
        assert!(crate::g2::g2_grid(0, w, h, 0, &mut grid).unwrap());
        Self {
            grid,
            parallax: Vec::new(),
        }
    }
    pub fn integer_scale(mut self, bars: [u8; 4]) -> Self {
        assert!(crate::g2::g2_grid(1, 0, 0, u32::from_le_bytes(bars), &mut self.grid).unwrap());
        self
    }
    pub fn snapping(mut self) -> Self {
        assert!(crate::g2::g2_grid(2, 0, 0, 0, &mut self.grid).unwrap());
        self
    }
    fn table(&self) -> Vec<u32> {
        self.parallax
            .iter()
            .flat_map(|&(l, f)| [l as u16 as u32, f.to_bits()])
            .collect()
    }
    pub fn parallax(mut self, layer: i16, factor: f32) -> Self {
        let mut pair = [0; 2];
        match crate::g2::g2_parallax_add(
            layer as u16 as u32,
            factor.to_bits(),
            &self.table(),
            &mut pair,
        )
        .unwrap()
        {
            294 => refusal::parallax(layer.into(), factor),
            295 => refusal::parallax_twice(layer.into()),
            0 => self
                .parallax
                .push((pair[0] as i16, f32::from_bits(pair[1]))),
            _ => unreachable!(),
        }
        self
    }
    pub fn attach(
        &self,
        renderer: &mut exact_game_render_core::Renderer,
        view: exact_game_core::ViewId,
    ) {
        let [w, h, flags, colour] = self.grid;
        renderer.pixel_view(
            view,
            [w, h],
            flags & 1 != 0,
            colour.to_le_bytes(),
            flags & 2 != 0,
        );
    }
}
