// The overlay supplies the checked-arithmetic setting of its Cargo
// workspace. The standalone profile tests supply the rustc setting.
impl Atlas {
    pub fn new(size: [u32; 2], grid: [u32; 2], rgba: Vec<u8>) -> Self {
        let [w, h] = size;
        let [c, r] = grid;
        let mut expected = [0; 1];
        match crate::g2::g2_atlas_new(w, h, c, r, rgba.len() as u64, ATLAS_CHECKED, &mut expected)
            .unwrap()
        {
            0 => Self { size, grid, rgba },
            2 => panic!("attempt to multiply with overflow"),
            200 => refusal::atlas_size(w, h, expected[0] as usize, rgba.len()),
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
        match crate::g2::g2_flat_plan(
            cell,
            columns,
            colours.len() as u64,
            ATLAS_CHECKED,
            &mut dims,
        )
        .unwrap()
        {
            0 => (),
            1 => panic!("attempt to divide by zero"),
            2 => panic!("attempt to multiply with overflow"),
            200 => refusal::atlas_size(dims[0], dims[1], 0, 0),
            201 => refusal::atlas_grid(columns, dims[2], dims[0], dims[1]),
            _ => unreachable!(),
        }
        let [w, h, rows] = dims;
        let mut rgba = vec![0; w as usize * h as usize * 4];
        // Atlas::flat narrows the count, but indexes the original palette.
        // Lend only the addressable prefix, including any final padding.
        let end = colours.len().min(columns as usize * rows as usize);
        assert!(crate::g2::g2_flat(
            cell,
            columns,
            colours.len() as u64,
            ATLAS_CHECKED,
            colours[..end].as_flattened(),
            &mut rgba
        )
        .unwrap());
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
        let [aw, ah] = self.size;
        let [cols, rows] = self.grid;
        let value =
            crate::g2::g2_colour(aw, ah, cols, rows, cell, ATLAS_CHECKED, &self.rgba).unwrap();
        match value {
            u64::MAX => panic!("attempt to multiply with overflow"),
            0..=0xffffffff => (value as u32).to_le_bytes(),
            start if start >= 0x200000000 => panic!(
                "range start index {} out of range for slice of length {}",
                start - (2u64 << 32),
                self.rgba.len()
            ),
            end => panic!(
                "range end index {} out of range for slice of length {}",
                end - (1u64 << 32),
                self.rgba.len()
            ),
        }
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
