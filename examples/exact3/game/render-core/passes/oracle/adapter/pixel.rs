#[derive(Default)]
struct Grids {
    keys: Vec<u64>,
    rows: Vec<k::RcPixelView>,
    used: u32,
}

impl Grids {
    fn change(
        &mut self,
        view: ViewId,
        grid: k::RcPixelView,
        remove: bool,
        [w, h]: [u32; 2],
    ) -> bool {
        loop {
            let action = k::rc_pixel_prepare(
                &mut self.keys,
                &mut self.rows,
                self.used,
                view.0,
                &grid,
                remove,
                w,
                h,
            )
            .unwrap();
            match action as u32 {
                0 => return false,
                1 => return true,
                2 | 3 => {
                    self.used = (action >> 32) as u32;
                    return true;
                }
                4 => {
                    let n = (action >> 32) as usize;
                    let mut keys = vec![0; n];
                    let mut rows = vec![Default::default(); n];
                    assert!(k::rc_pixel_resize(
                        &self.keys, &self.rows, self.used, &mut keys, &mut rows
                    )
                    .unwrap());
                    self.keys = keys;
                    self.rows = rows;
                }
                6 => crate::refusal::pixel_virtual(grid.width, grid.height),
                272 => crate::refusal::raise_pixel_fit(crate::refusal::pixel_fit(
                    grid.width,
                    grid.height,
                    w,
                    h,
                )),
                _ => panic!("invalid grid storage"),
            }
        }
    }
}
