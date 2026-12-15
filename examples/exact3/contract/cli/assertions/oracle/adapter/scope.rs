use crate::vnext::Payloads;

struct PureScenario {
    plan: Plan,
    slots: Payloads,
    derives: Vec<Option<Rc<[Step]>>>,
    cached_derives: Payloads,
    // Temporary borrowed result for the original slot(&str) API.
    projection: Option<Value>,
}

struct PureScope<'a> {
    slots: &'a mut Payloads,
    transaction: Option<&'a mut [u32]>,
    derives: &'a [Option<Rc<[Step]>>],
    cached_derives: &'a Payloads,
    params: &'a [Value],
}

impl Scope for PureScope<'_> {
    fn slot(&mut self, slot:SlotsId, pc:usize) -> Result<Value,Trap> {
        let handle=match &self.transaction {
            Some(state)=>cli_k::cli_scenario_read(slot.0,state).unwrap(),
            None if (slot.0 as usize)<self.slots.rows_count()/2=>slot.0,
            None=>return Err(Trap::Malformed{pc}),
        };
        self.slots.get(handle).ok_or(Trap::Malformed{pc})
    }
    fn derive(&mut self, index:u32, pc:usize) -> Result<Value,Trap> {
        self.cached_derives.get(index).ok_or(Trap::Malformed{pc})
    }
