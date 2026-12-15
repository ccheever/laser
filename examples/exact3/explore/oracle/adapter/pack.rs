use exact_model::*;
pub fn answer(a: Answer) -> (u64, u64) {
    match a {
        Answer::Value(v) => (0, v as u64),
        Answer::Failed(v) => (1, v as u64),
    }
}
pub fn pack(c: &Command) -> [u64; 6] {
    use Command::*;
    match c {
        Call {
            call,
            owner,
            action,
        } => [
            0,
            *owner,
            match call {
                exact_model::Call::Posted => 0,
                exact_model::Call::Sync(s) => *s as u64 + 1,
            },
            *action as u64,
            0,
            0,
        ],
        Drain => [1, 0, 0, 0, 0, 0],
        Deliver { ticket, completion } => {
            let (k, v) = answer(completion.answer);
            [2, *ticket, completion.sequence, k, v, 0]
        }
        ForeignDelivery {
            session,
            ticket,
            completion,
        } => {
            let (k, v) = answer(completion.answer);
            [3, *session, *ticket, completion.sequence, k, v]
        }
        Delay => [4, 0, 0, 0, 0, 0],
        Drop(t) => [5, *t, 0, 0, 0, 0],
        Retire(o) => [6, *o, 0, 0, 0, 0],
        Life { owner, life } => [7, *owner, *life as _, 0, 0, 0],
        Create { parent, kind, key } => [8, *parent, *kind as _, *key, 0, 0],
        Suspend => [9, 0, 0, 0, 0, 0],
        Resume => [10, 0, 0, 0, 0, 0],
        Reload => [11, 0, 0, 0, 0, 0],
        RefuseNext => [12, 0, 0, 0, 0, 0],
        End => [13, 0, 0, 0, 0, 0],
        Restore => [14, 0, 0, 0, 0, 0],
        RestoreFrom(_) => [15, 0, 0, 0, 0, 0],
    }
}
pub fn kind(k: Kind) -> u64 {
    match k {
        Kind::OneShot => 0,
        Kind::Subscription => 1,
        Kind::Durable(r) => 2 + r as u64,
    }
}
fn source(v: &mut Vec<u64>, s: Source) {
    v.extend([s.file as u64, s.start as _, s.end as _])
}
fn intent(v: &mut Vec<u64>, i: &Intent) {
    let (tag, key) = match i.ordering {
        Ordering::Independent => (0, 0),
        Ordering::Read(k) => (1, k),
        Ordering::Send(k) => (2, k),
    };
    v.extend([i.owner, kind(i.kind), i.handler as _, tag, key as _]);
    source(v, i.source)
}
fn work(v: &mut Vec<u64>, w: &Work) {
    let i = &w.identity;
    v.extend([
        i.ticket,
        i.session,
        i.generation,
        i.owner,
        kind(i.kind),
        w.operation,
    ]);
    intent(v, &w.intent)
}
fn state(v: &mut Vec<u64>, s: &State) {
    v.push(s.len() as _);
    for (&k, &n) in s {
        v.extend([k as u64, n as _])
    }
}
fn list(v: &mut Vec<u64>, a: &[u64]) {
    v.push(a.len() as _);
    v.extend(a)
}
pub fn observation(o: &Observation) -> Vec<u64> {
    let mut v = vec![
        o.session,
        o.generation,
        o.ended as _,
        o.suspended as _,
        o.revision,
        o.refuse_next as _,
        14,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
    ];
    v.push(o.owners.len() as _);
    for t in &o.owners {
        v.extend([
            t.id,
            t.parent.is_some() as _,
            t.parent.unwrap_or_default(),
            t.kind as _,
            t.key,
            t.life as _,
        ])
    }
    v[7] = v.len() as _;
    v.push(o.capabilities.len() as _);
    for t in &o.capabilities {
        work(&mut v, &t.work);
        let (status, next) = match t.status {
            Status::Pending { next } => (0, next),
            Status::Consumed => (1, 0),
            Status::Cancelled => (2, 0),
        };
        v.extend([status, next, t.transport_pending as _]);
    }
    v[8] = v.len() as _;
    state(&mut v, &o.state);
    v[9] = v.len() as _;
    v.push(o.outbox.len() as _);
    for w in &o.outbox {
        work(&mut v, w)
    }
    v[10] = v.len() as _;
    v.push(o.requests.len() as _);
    for r in &o.requests {
        let start = v.len();
        let (k, a, b) = match r.outcome {
            Outcome::Pending => (0, 0, 0),
            Outcome::Unknown => (1, 0, 0),
            Outcome::Landed(x) => {
                let (t, n) = answer(x);
                (2, t, n)
            }
            Outcome::Refused(e) => (3, e as _, 0),
        };
        v.extend([0, r.operation, r.issued_turn, k, a, b]);
        source(&mut v, r.source);
        list(&mut v, &r.tickets);
        v.push(r.accepted.len() as _);
        for c in &r.accepted {
            let (t, n) = answer(c.answer);
            v.extend([c.sequence, t, n]);
        }
        v[start] = (v.len() - start) as _;
    }
    v[11] = v.len() as _;
    v.push(o.held.len() as _);
    for h in &o.held {
        v.push(h.operation);
        intent(&mut v, &h.intent)
    }
    v[12] = v.len() as _;
    v.push(o.queued.len() as _);
    for &(id, a) in &o.queued {
        v.extend([id, a as _])
    }
    v[13] = v.len() as _;
    v
}
fn records(v: &mut Vec<u64>, rows: &[Record], images: &mut Vec<DurableState>) {
    v.push(rows.len() as _);
    for r in rows {
        let p = v.len();
        v.extend([0, r.index]);
        v.extend(super::encode(&r.input, images));
        v.extend([r.verdict as u64, 15, 0, 0, 0, 0, 0]);
        state(v, &r.reads);
        v[p + 10] = (v.len() - p) as _;
        v.push(r.proposal.writes.len() as _);
        for w in &r.proposal.writes {
            v.extend([w.key as u64, w.value as _]);
            source(v, w.source)
        }
        v[p + 11] = (v.len() - p) as _;
        v.push(r.proposal.effects.len() as _);
        for i in &r.proposal.effects {
            intent(v, i)
        }
        v[p + 12] = (v.len() - p) as _;
        list(v, &r.released);
        v[p + 13] = (v.len() - p) as _;
        list(v, &r.cancelled);
        v[p + 14] = (v.len() - p) as _;
        records(v, &r.waited, images);
        v[p] = (v.len() - p) as _;
    }
}
pub fn response(r: &Response, images: &mut Vec<DurableState>) -> Vec<u64> {
    let mut v = vec![0, r.verdict as u64, 5, 0, 0];
    v.extend(observation(&r.observation));
    v[3] = v.len() as _;
    records(&mut v, &r.records, images);
    v[4] = v.len() as _;
    v.push(r.waited.len() as _);
    for w in &r.waited {
        v.extend(response(w, images))
    }
    v[0] = v.len() as _;
    v
}
