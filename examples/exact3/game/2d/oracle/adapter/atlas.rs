impl Atlas {
    pub fn new(size: [u32; 2], grid: [u32; 2], rgba: Vec<u8>) -> Self {
        let [w, h] = size;
        let [c, r] = grid;
        match crate::g2::g2_atlas_new(w, h, c, r, rgba.len() as u64).unwrap() {
            0 => Self { size, grid, rgba },
            200 => refusal::atlas_size(w, h, w as usize * h as usize * 4, rgba.len()),
            201 => refusal::atlas_grid(c, r, w, h),
            _ => unreachable!(),
        }
    }
    pub fn from_rgba(size: [u32; 2], rgba: Vec<u8>) -> Self {
        let grid = crate::g2::g2_single_grid().unwrap();
        Self::new(size, [grid as u32, (grid >> 32) as u32], rgba)
    }
    pub fn flat(cell: u32, columns: u32, colours: &[[u8; 4]]) -> Self {
        let mut dims = [0; 3];
        assert_eq!(
            crate::g2::g2_flat_size(cell, columns, colours.len().try_into().unwrap(), &mut dims)
                .unwrap(),
            0
        );
        let [w, h, rows] = dims;
        let mut rgba = vec![0; (w * h * 4) as usize];
        assert!(crate::g2::g2_flat(cell, columns, colours.as_flattened(), &mut rgba).unwrap());
        Self {
            size: [w, h],
            grid: [columns, rows],
            rgba,
        }
    }
    pub fn size(&self) -> [u32; 2] {
        let w = crate::g2::g2_dimensions(self.size[0], self.size[1]).unwrap();
        [w as u32, (w >> 32) as u32]
    }
    pub fn cells(&self) -> u32 {
        crate::g2::g2_cells(self.grid[0], self.grid[1]).unwrap()
    }
    pub fn colour(&self, cell: u32) -> [u8; 4] {
        self.region(0, cell, [0; 4], [false; 2]).1
    }
    fn region(
        &self,
        tag: u32,
        cell: u32,
        [x, y, w, h]: [u32; 4],
        flip: [bool; 2],
    ) -> ([f32; 4], [u8; 4]) {
        let [aw, ah] = self.size;
        let mut v = [0; 5];
        let mask = flip[0] as u32 | (flip[1] as u32) << 1;
        match crate::g2::g2_atlas_region(aw,ah,self.grid[0],self.grid[1],tag,cell,x,y,w,h,mask,&self.rgba,&mut v).unwrap() {
            0=>(std::array::from_fn(|i|f32::from_bits(v[i])),v[4].to_le_bytes()),
            202=>refusal::cell(cell.try_into().unwrap(),self.cells()),
            203 if tag==1=>refusal::region(x,y,w,h,aw,ah),
            #[cfg(debug_assertions)]
            203 if tag==3=>panic!("a sprite names a picture, and its sprites were given no shelf: build them with `Sprites::pictures`"),
            203=>refusal::region(x,y,w,h,0,0),_=>unreachable!()
        }
    }
    pub(crate) fn region_uv_and_colour(
        &self,
        region: Region,
        flip: [bool; 2],
    ) -> ([f32; 4], [u8; 4]) {
        match region {
            Region::Cell(c) => self.region(0, c.into(), [0; 4], flip),
            Region::Rect {
                x,
                y,
                width,
                height,
            } => self.region(1, 0, [x, y, width, height], flip),
            Region::Layer { rect, .. } => self.region(2, 0, rect, flip),
            Region::Picture { .. } => self.region(3, 0, [0; 4], flip),
        }
    }
}
