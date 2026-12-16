#[derive(Default)]
struct PipelineBatch {
    batch: gm_resource_registry::GmResourceBatch,
    jobs: [gm_resource_registry::GmPipelineWork; 8],
    ready: [gm_resource_registry::GmPrepared; 8],
    loans: [Option<Result<PreparedPipeline, String>>; 8],
}
impl PipelineBatch {
    fn is_empty(&self) -> bool { self.batch.count == 0 }
}
