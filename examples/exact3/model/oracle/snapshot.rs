fn intent(s: &mut String, i: &Intent) {
    let k = match i.kind {
        Kind::OneShot => "one",
        Kind::Subscription => "stream",
        Kind::Durable(Recovery::Idempotent) => "recover",
        Kind::Durable(Recovery::Unknown) => "unknown",
    };
    let (ord, key) = match i.ordering {
        Ordering::Independent => ("independent", 0),
        Ordering::Read(v) => ("read", v),
        Ordering::Send(v) => ("send", v),
    };
    let src = i.source;
    write!(
        s,
        " {} {k} {} {ord} {key} {} {} {}",
        i.owner, i.handler, src.file, src.start, src.end
    )
    .unwrap();
}
fn work(s: &mut String, w: &Work) {
    let c = &w.identity;
    write!(
        s,
        "{} {} {} {}",
        c.ticket, c.session, c.generation, w.operation
    )
    .unwrap();
    assert_eq!((c.kind, c.owner), (w.intent.kind, w.intent.owner));
    intent(s, &w.intent)
}
fn snapshot(s: &mut String, o: Observation) {
    writeln!(
        s,
        "{} {} {} {} {} {}",
        o.session, o.generation, o.ended as u8, o.suspended as u8, o.revision, o.refuse_next as u8
    )
    .unwrap();
    writeln!(
        s,
        "{}",
        o.state
            .iter()
            .map(|(k, v)| format!("{k} {v}"))
            .collect::<Vec<_>>()
            .join(" ")
    )
    .unwrap();
    write!(s, "{}", o.owners.len()).unwrap();
    for p in o.owners {
        write!(
            s,
            " {} {} {} {} {}",
            p.id,
            p.parent.unwrap_or(0),
            p.kind as u32,
            p.key,
            p.life as u32
        )
        .unwrap();
    }
    writeln!(s, "\n{}", o.capabilities.len()).unwrap();
    for c in o.capabilities {
        work(s, &c.work);
        let (k, n) = match c.status {
            Status::Pending { next } => (0, next),
            Status::Consumed => (1, 0),
            Status::Cancelled => (2, 0),
        };
        writeln!(s, " {k} {n} {}", c.transport_pending as u8).unwrap();
    }
    writeln!(s, "{}", o.outbox.len()).unwrap();
    for w in o.outbox {
        work(s, &w);
        s.push('\n');
    }
    writeln!(s, "{}", o.held.len()).unwrap();
    for h in o.held {
        write!(s, "{}", h.operation).unwrap();
        intent(s, &h.intent);
        s.push('\n');
    }
    write!(s, "{}", o.queued.len()).unwrap();
    for (id, a) in o.queued {
        write!(s, " {id} {a}").unwrap();
    }
    writeln!(s, "\n{}", request_text(&o.requests)).unwrap();
}
