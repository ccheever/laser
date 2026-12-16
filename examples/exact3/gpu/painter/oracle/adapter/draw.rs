// Buffers lend capacity only. The K prefix is authoritative on each call.
#[derive(Default)]
struct ByteLoan {
    slab: Vec<u8>,
    end: u32,
}
impl ByteLoan {
    fn append(&mut self, data: &[u8]) {
        self.slab.resize(self.end as usize + data.len(), 0);
        assert!(gp_driver::gp_extend(&mut self.slab, &mut self.end, data).unwrap());
    }
    fn bytes(&self) -> &[u8] {
        &self.slab[..self.end as usize]
    }
}
#[derive(Default)]
struct StepLoan {
    slab: Vec<u32>,
    count: u32,
}
impl StepLoan {
    fn append(&mut self, step: Step) {
        let mut row = [0; 12];
        match step {
            Step::Copy(r) => row[3..7].copy_from_slice(&[r.x, r.y, r.width, r.height]),
            Step::Draw(p, r, k, _, glyph) => {
                row[..8].copy_from_slice(&[
                    1,
                    p,
                    glyph as u32,
                    r.x,
                    r.y,
                    r.width,
                    r.height,
                    k.is_some() as u32,
                ]);
                row[8..].copy_from_slice(&k.unwrap_or_default().map(f32::to_bits));
            }
            Step::Blur(i) => {
                row[0] = 2;
                row[1] = i.try_into().unwrap();
            }
        }
        self.slab.resize(13 * (self.count as usize + 1), 0);
        assert!(gp_driver::gp_push_step(&mut self.slab, &mut self.count, &row).unwrap());
    }
}

#[derive(Default)]
struct TileLoan {
    rows: Vec<gp_engine::gp_TileInfo>,
    count: u32,
    slab: Vec<u32>,
    cursor: u32,
}

impl TileLoan {
    fn append(&mut self, t: &BlurTile, masked: bool) {
        let copy = |kind: HaloSource, r: &d::Rect, dx, dy| gp_engine::gp_Halo {
            texture: kind as u32,
            x: r.x,
            y: r.y,
            width: r.width,
            height: r.height,
            dx,
            dy,
        };
        let copies: Vec<_> = t
            .assemble
            .iter()
            .map(|c| copy(c.source, &c.src_rect, c.dst_x, c.dst_y))
            .chain(
                t.saves
                    .iter()
                    .map(|c| copy(c.target, &c.src_rect, c.dst_x, c.dst_y)),
            )
            .collect();
        let r = &t.scissor;
        let row = gp_engine::gp_TileInfo {
            masked: masked as u32,
            assemble: t.assemble.len() as u32,
            saves: t.saves.len() as u32,
            halo_w: t.halo_size[0],
            halo_h: t.halo_size[1],
            x: r.x,
            y: r.y,
            width: r.width,
            height: r.height,
            start: 0,
        };
        self.rows
            .resize(self.count as usize + 1, Default::default());
        self.slab.resize(self.cursor as usize + 7 * copies.len(), 0);
        assert!(
            gp_engine::gp_stage_tile(
                &mut self.rows,
                &mut self.count,
                &row,
                &copies,
                &mut self.slab,
                &mut self.cursor
            )
            .unwrap()
        );
    }
    fn region(&self, tile: u32, op: u32, index: u32) -> (u32, d::Rect, u32, u32) {
        let mut r = gp_engine::gp_Halo::default();
        assert!(gp_engine::gp_region(&self.rows, &self.slab, tile, op, index, &mut r).unwrap());
        (
            r.texture,
            d::Rect {
                x: r.x,
                y: r.y,
                width: r.width,
                height: r.height,
            },
            r.dx,
            r.dy,
        )
    }
}
