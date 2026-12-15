use exact_core_plan::ActionError;
use exact_engine_api::Verdict;
use exact_plan::{ActionsId, Plan};
mod fault;

#[derive(Debug)]
pub struct ActionRefusal {
    pub action: Option<ActionsId>,
    pub error: ActionError,
    pub retry: bool,
    #[cfg(feature = "development")]
    pub detail: Option<String>,
}

impl ActionRefusal {
    pub(super) fn new(action: Option<ActionsId>, error: ActionError, retry: bool) -> Self {
        Self {
            action,
            retry,
            #[cfg(feature = "development")]
            detail: state_k::ce_state_take_detail(fault::project(&error, None).kind, true)
                .unwrap()
                .then(crate::routing::take_router_refusal)
                .flatten(),
            error,
        }
    }

    pub fn message(&self, plan: &Plan) -> String {
        let f = fault::project(&self.error, Some(plan));
        let name = self
            .action
            .and_then(|id| plan.actions.get(id.0 as usize))
            .map(|a| plan.str(a.name));
        #[cfg(feature = "development")]
        let detail = self.detail.as_deref();
        #[cfg(not(feature = "development"))]
        let detail = None;
        let mut bytes = vec![0; 128];
        loop {
            let n = state_k::ce_action_refusal_message(
                f.kind,
                self.retry,
                name.is_some(),
                detail.is_some(),
                name.unwrap_or_default().as_bytes(),
                detail.unwrap_or(&f.field).as_bytes(),
                f.names.as_bytes(),
                &f.chain,
                f.x,
                f.y,
                &mut bytes,
            )
            .unwrap();
            if n == u32::MAX - 2 {
                bytes.resize(bytes.len() * 2, 0);
                continue;
            }
            assert!(n as usize <= bytes.len());
            bytes.truncate(n as usize);
            return String::from_utf8(bytes).unwrap();
        }
    }
}

#[derive(Debug)]
pub(super) enum Reason {
    Named(&'static str),
    Message(String),
    Action(ActionRefusal),
}

impl Reason {
    pub(super) fn delivery(action: Option<ActionsId>, error: ActionError) -> (Self, Verdict) {
        let f = fault::project(&error, None);
        let row = state_k::ce_delivery(f.kind, f.core, f.layout.is_some()).unwrap();
        let verdict = Verdict::ALL[row as u32 as usize];
        let r = match row >> 32 {
            0 => Self::Named(f.layout.unwrap()),
            2 => Self::Action(ActionRefusal::new(
                action,
                error,
                verdict == Verdict::Delayed,
            )),
            _ => unreachable!(),
        };
        (r, verdict)
    }
    pub(super) fn key<const SELECT: u32>(&self) -> &'static str {
        let (tag, f, retry, text) = match self {
            Self::Named(s) => (0, fault::Fault::default(), false, *s),
            Self::Message(_) => (1, fault::Fault::default(), false, ""),
            Self::Action(a) => {
                let f = fault::project(&a.error, None);
                let text = f.constraint.or(f.layout).unwrap_or("");
                (2, f, a.retry, text)
            }
        };
        let mut bytes = vec![0; text.len().max(64)];
        let n = state_k::ce_reason_key(
            tag,
            f.kind,
            f.chain.first().copied().unwrap_or(0),
            f.chain.get(4).copied().unwrap_or(0),
            retry,
            f.layout.is_some() && f.core == 2,
            SELECT,
            text.as_bytes(),
            &mut bytes,
        )
        .unwrap() as usize;
        let key = std::str::from_utf8(&bytes[..n]).unwrap();
        if text.starts_with(key) {
            return &text[..n];
        }
        // Intern K's result in static storage as required by the borrowed API.
        const STATIC: &[&str] = &[
            "reply.refused",
            "action.retry",
            "derive.trap",
            "resource.trap",
            "region.trap",
            "binding.trap",
            "action.source-argument",
            "action.trap",
            "action.slot-type",
            "action.non-finite-value",
            "action.non-finite-derive",
            "action.string-too-long",
            "action.arguments",
            "action.event",
            "action.refused",
        ];
        STATIC.iter().copied().find(|s| *s == key).unwrap()
    }
}
