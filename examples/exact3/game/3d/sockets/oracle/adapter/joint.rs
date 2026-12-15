use g3_native as k;
impl AtJoint {
    fn row(&self) -> k::G3AtJoint {
        k::G3AtJoint {
            host: (u64::from(self.host.index) << 32) | u64::from(self.host.generation),
            name_first: 0,
            name_count: self.name.len() as u32,
            overlay: self.scope.is_some() as u8,
            view: self.scope.map_or(0, |v| v.0),
            offset_pose: 0,
        }
    }
    fn bind(row: k::G3AtJoint, name: String, poses: &[Pose]) -> Self {
        assert_eq!(row.name_count as usize, name.len());
        Self {
            host: Entity { index: (row.host >> 32) as u32, generation: row.host as u32 },
            name,
            scope: (row.overlay != 0).then_some(ViewId(row.view)),
            offset: poses[row.offset_pose as usize],
        }
    }
    pub fn new(host: Entity, name: impl Into<String>) -> Self {
        let name = name.into();
        let row = k::g3_at_joint_new(host.index, host.generation, 0, name.len() as u32).unwrap();
        Self::bind(row, name, &[Pose::IDENTITY])
    }
    pub fn offset(self, offset: Pose) -> Self {
        let row = k::g3_at_joint_offset(&self.row(), 1).unwrap();
        Self::bind(row, self.name, &[self.offset, offset])
    }
    pub fn in_view(self, view: ViewId) -> Self {
        let row = k::g3_at_joint_in_view(&self.row(), view.0).unwrap();
        Self::bind(row, self.name, &[self.offset])
    }
}
