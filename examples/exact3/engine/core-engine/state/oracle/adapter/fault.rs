// Project dependency tags and borrowed payloads for K. Leaf numbers and
// reader ranges use the core-eval ce_chain convention.
use exact_core::{CoreFault, CoreVerdict as C, RefusalCause};
use exact_core_plan::{ActionError as A, ReadSite, Trap};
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
            f.field = format!("{e:?}");
            1
        }
        A::Trap(t) => {
            f.trap(t, plan);
            2
        }
        A::Core(c) => {
            f.field = format!("{c:?}");
            f.core = match c {
                C::Door(_) => 0,
                C::ResourceExhausted => 1,
                C::Refused(RefusalCause::Fault(err)) => {
                    if let CoreFault::LayoutRefused(key) = err {
                        f.layout = Some(key.key());
                    }
                    2
                }
                C::InvalidPlan(_) => 3,
            };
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
                Question { cause, .. } => {
                    self.chain.extend([5, 0, 0, 0]);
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
                [23, 0, 0, typed as u32]
            }
            MissingCapability { pc, capability } => {
                self.field = capability.into();
                [24, pc as u32, 0, 0]
            }
            _ => unreachable!(),
        });
    }
}
