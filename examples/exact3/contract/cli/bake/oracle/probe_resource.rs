pub fn resource_case(
    session: &mut BakedSession,
    flags: u32,
    op: u8,
    code: &str,
    message: &str,
    reason: &str,
) {
    use ResourcePart::*;
    let i = usize::from(flags & 16 != 0);
    session.eval.resources = vec![(flags & 1 != 0).then(|| exact_plan::Value::str("lent"))];
    session.eval.pending_resources = vec![flags & 2 != 0];
    session.eval.current_resources = vec![flags & 4 != 0];
    session.eval.failed_resources =
        vec![(flags & 8 != 0).then(|| (code.into(), message.into(), reason.into()))];
    let mut scope = BakeScope {
        state: &session.eval,
        frames: &[],
        plan: &session.plan,
        depth: 0,
    };
    let answer = match op {
        9 => scope.resource_failure(i, 7),
        10 => scope.mutation(i, flags & 1 != 0, 7),
        11 => scope.mutation_failure(i, 7),
        _ => scope.resource(
            i as u32,
            [
                Value,
                Pending,
                Failed,
                Current,
                HasMore,
                Capped,
                PendingMore,
                FailedMore,
                FailureMore,
            ][op as usize],
            7,
        ),
    }
    .unwrap();
    let mut d = vec![];
    if op == 0 && answer == exact_plan::Value::str("lent") {
        d.push(1);
    } else {
        d.push(0);
        d.extend(answer.to_bytes());
    }
    crate::vector("resource", &read_loan(&session.eval, i, op), &d);
}
