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
impl AnchorTable {
    pub fn project_all(
        frame_index: u64,
        world_anchors: impl IntoIterator<Item = (u32, [f32; 3])>,
        view_proj: [f32; 16],
        viewport: [f32; 2],
    ) -> Self {
        let (ids, xyz): (Vec<_>, Vec<_>) = world_anchors.into_iter().unzip();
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
        Self {
            frame_index: t.frame_index,
            anchors: rows
                .chunks_exact(5)
                .map(|p| WorldAnchor {
                    id: p[0],
                    screen_x: f32::from_bits(p[1]),
                    screen_y: f32::from_bits(p[2]),
                    depth: f32::from_bits(p[3]),
                    visible: p[4] != 0,
                })
                .collect(),
        }
    }
    pub fn get(&self, id: u32) -> Option<&WorldAnchor> {
        let rows: Vec<_> = self
            .anchors
            .iter()
            .flat_map(|a| [a.id, 0, 0, 0, 0])
            .collect();
        let table = k::GhAnchorTable {
            frame_index: self.frame_index,
            count: self.anchors.len().try_into().unwrap(),
            valid: true,
        };
        self.anchors
            .get(k::gh_get(table, &rows, id).unwrap() as usize)
    }
}
