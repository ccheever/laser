// Project dependency tags and borrowed payloads for K. Leaf numbers and
// reader ranges use the core-eval ce_chain convention.
use exact_core::{CoreFault, CoreVerdict as C, RefusalCause};
use exact_core_eval::QuestionSite;
use exact_core_plan::{ActionError as A, ReadSite, Trap};
use exact_core_regions::mounted::EventError;
use exact_plan::Plan;

#[derive(Default)]
pub struct Fault {
    pub kind: u32,
    pub core: u32,
    pub layout: Option<&'static str>,
    pub field: String,
    pub names: String,
    pub chain: Vec<u32>,
    pub x: u64,
    pub y: u64,
    pub constraint: Option<&'static str>,
}

pub fn project(e: &A, plan: Option<&Plan>) -> Fault {
    let mut f = Fault::default();
    f.kind = match e {
        A::UnknownAction(id) => {
            f.x = id.0.into();
            0
        }
        A::Event(e) => {
            f.x = match e {
                EventError::UnknownTarget(id) => {
                    f.y = (u64::from(id.generation) << 32) | u64::from(id.slot);
                    0
                }
                EventError::MissingHandler(kind) => {
                    f.y = *kind as u64;
                    1
                }
                EventError::ControlPayload(text) => {
                    f.field = text.clone();
                    2
                }
                EventError::Argument(t) => {
                    f.trap(t, None);
                    3
                }
            };
            1
        }
        A::Trap(t) => {
            f.trap(t, plan);
            2
        }
        A::Core(c) => {
            let fault = match *c {
                C::Door(d) => {
                    f.core = 0;
                    f.y = d as u64;
                    None
                }
                C::ResourceExhausted => {
                    f.core = 1;
                    None
                }
                C::Refused(RefusalCause::Fault(err)) => {
                    f.core = 2;
                    Some(err)
                }
                C::InvalidPlan(err) => {
                    f.core = 3;
                    Some(err)
                }
            };
            f.x = u64::from(f.core);
            if let Some(err) = fault {
                f.y = match err {
                    CoreFault::DivByZero => 0,
                    CoreFault::CycleDetected => 1,
                    CoreFault::InvalidPhase => 2,
                    CoreFault::StepBudgetExceeded => 3,
                    CoreFault::DepthBudgetExceeded => 4,
                    CoreFault::InvalidOpcode => 5,
                    CoreFault::UnsupportedOpcode => 6,
                    CoreFault::TypeMismatch => 7,
                    CoreFault::StackUnderflow => 8,
                    CoreFault::OutOfBounds => 9,
                    CoreFault::AllocationRefused => 10,
                    CoreFault::ResourceExhausted => 11,
                    CoreFault::InvalidPlan => 12,
                    CoreFault::MalformedRecord => 13,
                    CoreFault::MalformedStyle => 14,
                    CoreFault::IntegerOverflow => 15,
                    CoreFault::StaleSlot => 16,
                    CoreFault::StaleBase => 17,
                    CoreFault::BudgetExceeded => 18,
                    CoreFault::StaleScope => 19,
                    CoreFault::LayoutRefused(key) => {
                        if f.core == 2 {
                            f.layout = Some(key.key());
                        }
                        20 | ((key as u64) << 8)
                    }
                };
            }
            3
        }
        A::Arity {
            action,
            expected,
            actual,
        } => {
            f.field = action.clone();
            f.x = *expected as u64;
            f.y = *actual as u64;
            4
        }
        A::ArgumentType { param, .. } => {
            f.field = param.clone();
            5
        }
        A::NonFiniteValue { name } => {
            f.field = name.clone();
            6
        }
        A::NonFiniteDerive { name } => {
            f.field = name.clone();
            7
        }
        A::SlotType { slot } => {
            f.field = slot.clone();
            8
        }
        A::StringTooLong { name } => {
            f.field = name.clone();
            9
        }
        A::NonFiniteClock => 10,
        A::ClockOutOfRange => 11,
        A::MissingRouter => 12,
        A::RouterRefused => 13,
    };
    f
}

impl Fault {
    fn trap(&mut self, mut t: &Trap, p: Option<&Plan>) {
        use Trap::*;
        self.chain = vec![0; 4];
        loop {
            let start = self.names.len();
            match t {
                Question { site, cause } => {
                    let (tag, id) = match *site {
                        QuestionSite::Gate => (5, 0),
                        QuestionSite::Argument(id) => (6, id as u32),
                        QuestionSite::List => (7, 0),
                        QuestionSite::Key => (8, 0),
                        QuestionSite::PageKey => (9, 0),
                        QuestionSite::Continuation => (10, 0),
                    };
                    self.chain.extend([tag, id, 0, 0]);
                    t = cause;
                }
                Reader { site, cause } => {
                    let (tag, id) = match *site {
                        ReadSite::Derive(id) => {
                            if let Some(p) = p {
                                self.names += p.str(p.derive(id).name)
                            }
                            (1, id.0)
                        }
                        ReadSite::Binding(id) => (2, id.0),
                        ReadSite::Resource(i) => {
                            if let Some(p) = p {
                                self.names += p.str(p.resources[i].name)
                            }
                            (3, i as u32)
                        }
                        ReadSite::Region(i) => (4, i),
                    };
                    self.chain
                        .extend([tag, id, start as u32, (self.names.len() - start) as u32]);
                    t = cause;
                }
                _ => break,
            }
        }
        self.chain[..4].copy_from_slice(&match *t {
            Malformed { pc } => [1, pc as u32, 0, 0],
            StackUnderflow { pc } => [2, pc as u32, 0, 0],
            UnwrapNone { pc } => [3, pc as u32, 0, 0],
            TypeMismatch { pc, op } => [4, pc as u32, op as u32, 0],
            WriteNotDeclared { pc, slot } => [5, pc as u32, 0, slot],
            BadParam { pc, index } => [6, pc as u32, 0, index.into()],
            BadScope { pc, depth } => [7, pc as u32, 0, depth.into()],
            BadField { pc, index } => [8, pc as u32, 0, index.into()],
            BadJump { pc, target } => [9, pc as u32, 0, target],
            StringTooLong { pc } => [10, pc as u32, 0, 0],
            CallDepth { pc } => [11, pc as u32, 0, 0],
            ValueTooLarge { pc } => [12, pc as u32, 0, 0],
            ValueTooDeep { pc } => [13, pc as u32, 0, 0],
            IterationLimit { pc } => [14, pc as u32, 0, 0],
            RangeCount { pc, non_finite } => [15, pc as u32, 0, non_finite as u32],
            PathParameter { pc } => [16, pc as u32, 0, 0],
            Arity { pc, expected } => [17, pc as u32, 0, expected as u32],
            CallLimit { pc } => [18, pc as u32, 0, 0],
            NonFiniteKey { pc } => [19, pc as u32, 0, 0],
            NoResult => [20, 0, 0, 0],
            NonFiniteSourceArgument { pc, argument } => {
                [21, pc.map_or(u32::MAX, |v| v as u32), 0, argument as u32]
            }
            Constraint(s) => {
                self.constraint = Some(s);
                self.field = s.into();
                [22, 0, 0, 0]
            }
            SlotValue { slot, typed } => {
                if let Some(p) = p {
                    self.field = p.str(p.slots[slot].name).into()
                }
                [23, slot as u32, 0, typed as u32]
            }
            MissingCapability { pc, capability } => {
                self.field = capability.into();
                [24, pc as u32, 0, 0]
            }
            _ => unreachable!(),
        });
    }
}
