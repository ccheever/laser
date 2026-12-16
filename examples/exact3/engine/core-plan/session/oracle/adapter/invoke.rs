// The closure loans exact-core's typed Image to the requested evaluator.
// K owns validation, the writer lifetime and refusal ordering.
use super::*;
#[cfg(exact_core_no_std)]
#[allow(unused_imports)]
use crate::vocab::no_std_prelude::*;

impl<const DATA: bool, const SELECT: u32> Session<DATA, SELECT> {
    pub fn action(&mut self, id: ActionsId, params: &[Value]) -> Result<(), ActionError> {
        self.invoke(id, params, Context::default(), |_, _| Ok(())).map(drop)
    }

    pub(super) fn invoke(
        &mut self,
        id: ActionsId,
        params: &[Value],
        context: Context<Value>,
        before_settlement: impl FnOnce(&mut Turn<'_>, &State) -> Result<(), CoreFault>,
    ) -> Result<Vec<SlotsId>, ActionError> {
        let mut call = port::invoke(&self.plan, id, params)?;
        self.settle(&context, |plan, state| {
            let mut phase = call.reply(2, false);
            let id = call.id();
            let row = &plan.actions[id.0 as usize];
            let snapshot = BTreeMap::new();
            let mut scope = Image::<DATA>::new(state, &snapshot);
            scope.context = context.clone();
            scope.params = params;
            scope.allowed = Some((plan, row.writes));
            scope.declared = row.writes.iter().map(|id| plan.write(id).slot.0.into()).collect();
            let mut refusal = None;
            loop {
                match phase {
                    3 => {
                        #[cfg(not(exact_core_no_std))]
                        state.session_port.as_ref().unwrap().begin_action(id.0);
                    }
                    4 => {
                        #[cfg(not(exact_core_no_std))]
                        let result = port::dispatch_action(plan, state, id, params, &mut scope);
                        #[cfg(exact_core_no_std)]
                        let result = eval(state.run, &state.actions[id.0 as usize], plan, &mut scope)
                            .map(drop).map_err(ActionError::Trap);
                        refusal = result.err();
                    }
                    5 => {
                        #[cfg(not(exact_core_no_std))]
                        state.session_port.as_ref().unwrap().end_action();
                    }
                    6 => refusal = port::validate_sends(DATA, &scope.sends).err(),
                    7 => return Ok(ActionIntents {
                        writes: scope.writes,
                        journal: scope.journal,
                        demands: port::demands(scope.demands),
                        sends: scope.sends,
                        commands: scope.commands,
                        head: None,
                        did_reset: scope.did_reset,
                    }),
                    12 | 13 => return Err(refusal.unwrap()),
                    _ => panic!("invoke writer request {phase}"),
                }
                phase = call.reply(phase, matches!(phase, 4 | 6) && refusal.is_some());
            }
        }, before_settlement)
    }
}
