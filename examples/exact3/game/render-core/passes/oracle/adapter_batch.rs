impl PartialEq for Batch {
    fn eq(&self, other: &Self) -> bool {
        let a = self.geometry;
        let b = other.geometry;
        k::rc_batch_equal(&self.row(), &other.row(), a.1, b.1, a.2, b.2).unwrap()
    }
}
impl Eq for Batch {}

impl Batch {
    fn row(&self) -> k::RcBatch {
        let (counted, repetitions) = self.counted.map_or((0, 0), |(p, n)| (p.0, n));
        let (first, count) = self.range.unwrap_or_default();
        k::RcBatch {
            pipeline: self.pipeline.0,
            has_counted: self.counted.is_some() as u8,
            counted,
            repetitions,
            geometry: self.geometry.0,
            has_range: self.range.is_some() as u8,
            first,
            count,
            base_vertex: self.base_vertex,
            keys_start: self.keys.start,
            keys_end: self.keys.end,
        }
    }
    fn from_row(row: k::RcBatch, geometry: GeometryId) -> Batch {
        Batch {
            pipeline: PipelineId(row.pipeline),
            counted: (row.has_counted != 0).then_some((PipelineId(row.counted), row.repetitions)),
            draw_counted: None,
            geometry: GeometryId(row.geometry, geometry.1, geometry.2),
            range: (row.has_range != 0).then_some((row.first, row.count)),
            base_vertex: row.base_vertex,
            keys: row.keys_start..row.keys_end,
        }
    }
    pub fn new(pipeline: PipelineId, geometry: GeometryId) -> Batch {
        Batch::from_row(k::rc_batch_new(pipeline.0, geometry.0).unwrap(), geometry)
    }
    fn edit(self, op: u32, a: u64, b: u64, base: i32) -> Self {
        let mut row = self.row();
        assert!(k::rc_batch_edit(&mut row, op, a, b, base).unwrap());
        let mut batch = Batch::from_row(row, self.geometry);
        batch.draw_counted = self.draw_counted;
        batch
    }
    pub fn counted(self, pipeline: PipelineId, vertices: u32) -> Self {
        let mut batch = self.edit(0, pipeline.0.into(), vertices.into(), 0);
        batch.draw_counted = Some(crate::counted::draw);
        batch
    }
    pub fn range(self, first: u32, count: u32) -> Self {
        self.edit(1, first.into(), count.into(), 0)
    }
    pub fn base_vertex(self, base: i32) -> Self {
        self.edit(2, 0, 0, base)
    }
    pub fn keys(self, keys: Range<u64>) -> Self {
        self.edit(3, keys.start, keys.end, 0)
    }
}

