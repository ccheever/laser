use exact_model::fixtures::Fixture;
use exact_model::*;
use std::fmt::Write;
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
fn main() {
    let dir = std::env::var("S").unwrap();
    let inputs = std::fs::read_to_string(format!("{dir}/inputs.tsv")).unwrap();
    let mut cases = String::new();
    let mut names = String::new();
    let mut seen = std::collections::BTreeSet::new();
    for line in inputs.lines() {
        let mut t = line.split('\t');
        let name = t.next().unwrap();
        let scenario = t.next().unwrap().parse().unwrap();
        let press = t.next().unwrap().parse::<u32>().unwrap();
        let session = t.next().unwrap().parse().unwrap();
        let app = Fixture::from_id(scenario).unwrap();
        let commands = t.map(|s| Command::from_text(s).unwrap()).collect();
        let sched = Schedule {
            scenario,
            seed: 7,
            commands,
        };
        let mut modes = vec![press];
        if name.starts_with("mutant_") {
            modes.push(1);
        }
        for mode in modes {
            let text = sched.to_text();
            if !seen.insert((session, mode, text.clone())) {
                continue;
            }
            let mut model = Model::new(
                app,
                session,
                if mode == 0 {
                    PressMode::Posted
                } else {
                    PressMode::Synchronous
                },
            );
            let mut out = String::new();
            for cmd in sched.commands.clone() {
                let r = model.step(cmd);
                for w in r.waited {
                    snapshot(&mut out, w.observation)
                }
                snapshot(&mut out, r.observation);
            }
            out += "---\n";
            out += &trace_text(&model.records());
            writeln!(cases, "7 {mode} 0:{session} {text:?} {out:?}").unwrap();
            writeln!(names, "{name}").unwrap();
            if name == "audit_durable_wrap_3_1" {
                let mut last = String::new();
                snapshot(&mut last, model.observe());
                writeln!(cases, "11 {mode} 0:{session} {text:?} {last:?}").unwrap();
                writeln!(names, "{name}_final").unwrap();
            }
            if name.contains("durable") || name.contains("destruction") {
                let checkpoint = model.into_durable().to_text();
                writeln!(cases, "8 {mode} 0:{session} {text:?} {checkpoint:?}").unwrap();
                writeln!(names, "{name}_checkpoint").unwrap();
            }
        }
    }
    let f = Fixture::Durable;
    let mut key = String::new();
    snapshot(&mut key, f.model().observe());
    key += "1 1 1 0";
    for k in f.durable_keys() {
        write!(key, " {k}").unwrap();
    }
    key.push('\n');
    writeln!(cases, "9 0 0:100 {:?} {key:?}", "exact-schedule 2 6 0\n").unwrap();
    writeln!(names, "durable_initial_key").unwrap();
    println!("{} stateful vectors", cases.lines().count());
    std::fs::write(format!("{dir}/turns.cases"), cases).unwrap();
    std::fs::write(format!("{dir}/names.txt"), names).unwrap();
}
