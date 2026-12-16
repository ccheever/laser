// Project public trap fields into core-eval's four-word rows, outer
// frames first after the leaf. Do not preformat names or identifiers.
fn timer_wire(error: &TimerActionError) -> (Vec<u64>, &'static str) {
    use exact_core_eval::{QuestionSite as Q, ReadSite as R, Trap::*};
    let mut node = match error {
        TimerActionError::MissingRouter => return (Vec::new(), ""),
        TimerActionError::Trap(trap) => trap,
        _ => unreachable!("unexpected timer gate error"),
    };
    let mut words = vec![0; 4];
    let mut text = "";
    loop {
        let leaf = match node {
            Reader { site, cause } => {
                let (tag, id) = match site {
                    R::Derive(v) => (1, u64::from(v.0)),
                    R::Binding(v) => (2, u64::from(v.0)),
                    R::Resource(v) => (3, *v as u64),
                    R::Region(v) => (4, u64::from(*v)),
                };
                words.extend([tag, id, 0, 0]);
                node = cause;
                continue;
            }
            Question {site, cause} => {
                let (tag, id) = match site {
                    Q::Gate => (5, 0),
                    Q::Argument(n) => (6, *n as u64),
                    Q::List => (7, 0),
                    Q::Key => (8, 0),
                    Q::PageKey => (9, 0),
                    Q::Continuation => (10, 0),
                };
                words.extend([tag, id, 0, 0]);
                node = cause;
                continue;
            }
            Malformed {pc} => [1, *pc as u64, 0, 0],
            StackUnderflow {pc} => [2, *pc as u64, 0, 0],
            UnwrapNone {pc} => [3, *pc as u64, 0, 0],
            TypeMismatch {pc,op} => [4, *pc as u64, *op as u64, 0],
            WriteNotDeclared {pc,slot} => [5, *pc as u64, 0, (*slot).into()],
            BadParam {pc,index} => [6, *pc as u64, 0, (*index).into()],
            BadScope {pc,depth} => [7, *pc as u64, 0, (*depth).into()],
            BadField {pc,index} => [8, *pc as u64, 0, (*index).into()],
            BadJump {pc,target} => [9, *pc as u64, 0, (*target).into()],
            StringTooLong {pc} => [10, *pc as u64, 0, 0],
            CallDepth {pc} => [11, *pc as u64, 0, 0],
            ValueTooLarge {pc} => [12, *pc as u64, 0, 0],
            ValueTooDeep {pc} => [13, *pc as u64, 0, 0],
            IterationLimit {pc} => [14, *pc as u64, 0, 0],
            RangeCount {pc,non_finite} => [15, *pc as u64, 0, (*non_finite).into()],
            PathParameter {pc} => [16, *pc as u64, 0, 0],
            Arity {pc,expected} => [17, *pc as u64, 0, *expected as u64],
            CallLimit {pc} => [18, *pc as u64, 0, 0],
            NonFiniteKey {pc} => [19, *pc as u64, 0, 0],
            NoResult => [20, 0, 0, 0],
            NonFiniteSourceArgument {pc: Some(pc),argument} => [21, *pc as u64, 0, *argument as u64],
            Constraint(message) => { text = *message; [22, 0, 0, 0] }
            SlotValue {slot,typed} => [23, *slot as u64, 0, (*typed).into()],
            MissingCapability {pc,capability} => { text = *capability; [24, *pc as u64, 0, 0] }
            NonFiniteSourceArgument {pc: None,argument} => [25, 0, 0, *argument as u64],
        };
        words[..4].copy_from_slice(&leaf);
        return (words, text);
    }
}
