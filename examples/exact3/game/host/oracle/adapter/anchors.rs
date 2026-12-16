use crate::k;
pub fn project_world_anchor(
    id: u32,
    [x, y, z]: [f32; 3],
    view_proj: [f32; 16],
    viewport: [f32; 2],
) -> WorldAnchor {
    let a = k::gh_project_world_anchor(id, x, y, z, &view_proj, viewport[0], viewport[1]).unwrap();
    WorldAnchor {
        id: a.id,
        screen_x: a.screen_x,
        screen_y: a.screen_y,
        depth: a.depth,
        visible: a.visible,
    }
}
// Five output words per anchor. Bound the scratch space independently
// of the caller's iterator length and preserve order across batches.
const ROWS: usize = 4096;
impl AnchorTable {
    pub fn project_all(
        frame_index: u64,
        world_anchors: impl IntoIterator<Item = (u32, [f32; 3])>,
        view_proj: [f32; 16],
        viewport: [f32; 2],
    ) -> Self {
        let mut iter = world_anchors.into_iter();
        let mut table = Self {
            frame_index,
            anchors: Vec::new(),
        };
        loop {
            let (ids, xyz): (Vec<_>, Vec<_>) = iter.by_ref().take(ROWS).unzip();
            let mut rows = vec![0; 5 * ids.len()];
            let t = k::gh_project_all(
                frame_index,
                &ids,
                xyz.as_flattened(),
                &view_proj,
                viewport[0],
                viewport[1],
                &mut rows,
            )
            .unwrap();
            assert!(t.valid);
            table.frame_index = t.frame_index;
            table
                .anchors
                .extend(rows.chunks_exact(5).map(|p| WorldAnchor {
                    id: p[0],
                    screen_x: f32::from_bits(p[1]),
                    screen_y: f32::from_bits(p[2]),
                    depth: f32::from_bits(p[3]),
                    visible: p[4] != 0,
                }));
            if ids.len() < ROWS {
                return table;
            }
        }
    }
    pub fn get(&self, id: u32) -> Option<&WorldAnchor> {
        self.anchors.chunks(ROWS).find_map(|batch| {
            let rows: Vec<_> = batch.iter().flat_map(|a| [a.id, 0, 0, 0, 0]).collect();
            let table = k::GhAnchorTable {
                frame_index: self.frame_index,
                count: batch.len() as u32,
                valid: true,
            };
            batch.get(k::gh_get(table, &rows, id).unwrap() as usize)
        })
    }
}
