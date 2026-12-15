use super::*;
use plan_semantics_k::ffi::plan_semantics_component_call as call;
include!("projection.rs");

fn pair(v: u64) -> Option<(ComponentDefsId, u32)> {
    (v != u64::MAX).then_some((ComponentDefsId(v as u32), (v >> 32) as u32))
}

impl Plan {
    fn component_call(&self, op: u32, id: u32) -> u64 {
        call(&sem_rows(self), op, id).unwrap()
    }
    pub fn is_component_region(&self, region: RegionsId) -> bool {
        self.component_call(1, region.0) == 1
    }
    pub fn component_action_prop(&self, action: ActionsId) -> Option<(ComponentDefsId, u32)> {
        pair(self.component_call(2, action.0))
    }
    pub fn def_frame(&self, def: ComponentDefsId) -> Option<&ComponentDefFramesRow> {
        self.component_def_frames
            .get(self.component_call(3, def.0) as usize)
    }
    pub fn use_frame(&self, use_id: ComponentUsesId) -> Option<&ComponentUseFramesRow> {
        self.component_use_frames
            .get(self.component_call(4, use_id.0) as usize)
    }
    pub fn component_prop(&self, derive: u32) -> Option<(ComponentDefsId, u32)> {
        pair(self.component_call(5, derive))
    }
    pub(crate) fn validate_components(&self) -> Result<(), PlanError> {
        let v = self.component_call(0, 0);
        if v == 0 {
            return Ok(());
        }
        assert_eq!(v >> 48, 14);
        let table = table_id::name((v >> 40) as u8);
        let field = sem_field(table, (v >> 32) as u8);
        Err(PlanError::BadReference {
            table,
            row: v as u32,
            field,
        })
    }
}
