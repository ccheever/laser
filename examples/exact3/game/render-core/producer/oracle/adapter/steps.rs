pub struct StepPipelines(k::RcStepPipelines, Vec<k::RcStepPipeline>);

impl StepPipelines {
    pub fn insert(&mut self, id: PipelineId, requirements: StepPipeline) {
        let row=k::RcStepPipeline {
            color_only: requirements.color_only as u8,
            has_filter: requirements.filter_binding.is_some() as u8,
            filter_binding: requirements.filter_binding.unwrap_or_default(),
        };
        let needed=k::rc_step_pipelines_insert(&mut self.0,&mut self.1,id.0,row).unwrap();
        if needed!=0 {
            self.1.resize(u32::try_from(needed).unwrap() as usize,Default::default());
            assert_eq!(k::rc_step_pipelines_insert(&mut self.0,&mut self.1,id.0,row).unwrap(),0);
        }
    }

    pub(crate) fn get(table: Option<&Self>, id:u32) -> StepPipeline {
        let (header,rows) = table.map_or((Default::default(), &[][..]), |t|(t.0,t.1.as_slice()));
        let row=k::rc_step_pipelines_get(header,rows,id).unwrap();
        StepPipeline { color_only:row.color_only!=0,
            filter_binding:(row.has_filter!=0).then_some(row.filter_binding) }
    }
}

