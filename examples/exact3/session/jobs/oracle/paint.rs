use super::*;
use serde_json::json;

pub(crate) fn sample(dir: &Path) {
    for before in [PREPARING, SUPERSEDED, PUBLISHING] {
        for next in [0, SUPERSEDED, PUBLISHING] {
            let permit = Permit(AtomicU8::new(before));
            let out = match next {
                0 => u8::from(permit.superseded()),
                SUPERSEDED => u8::from(permit.change(next)),
                PUBLISHING => u8::from(permit.publish()) * PUBLISHING,
                _ => unreachable!(),
            };
            println!("{}", json!(["permit", before, next, out]));
        }
    }
    std::fs::write(dir.join("app.forma"),"forma scrub\n\ndials\n  roundness: length = inherit\n\ntheme\n  one = #223344\n  two = #334455\n  -exact-secondary-label = #445566 scheme=fixed\n  control.radius = roundness\n").unwrap();
    for (host, target, property, value) in [
        ("web", "one", "opacity", "0.2"),
        ("web#", "one", "color", "#245f93"),
        ("web#two", "one", "font-size", "20px"),
        ("web", "one", "box-shadow", "0 2px 4px #555555"),
        ("webb", "one", "opacity", "0.2"),
        ("web/", "one", "opacity", "0.2"),
        ("ios", "one", "opacity", "0.2"),
        ("web", "one", "opacity", "garbage"),
        ("web", "one", "", ""),
        ("web", "one", "", "\u{a0}\u{3000}"),
        ("web", "one", "", "#112233\r"),
        ("web", "one", "", "\na"),
        ("web", "one", "", " ä "),
        ("web#two", "one", "", "light-dark(#245f93, #8ec8fa)"),
    ] {
        let record = if property.is_empty() {
            json!({"set_token":{"name":target,"value":value}})
        } else {
            json!({"set_style":{"test_id":target,"property":property,"value":value}})
        };
        let valid = match serde_json::from_value::<Record>(record.clone()).unwrap() {
            Record::SetStyle { value, .. } => crate::edit::valid_offer(property, &value),
            _ => true,
        };
        let mut q = Queue::default();
        let offered = q
            .offered(
                Some(dir),
                &Op::Host {
                    host: host.into(),
                    record,
                },
            )
            .is_some();
        println!(
            "{}",
            json!(["offer", host, property.is_empty(), valid, value, offered])
        );
    }
    for (host, a, p, b, q, barrier, published) in [
        ("web", "one", "opacity", "one", "opacity", false, false),
        ("web", "one", "opacity", "one", "opacity", false, true),
        ("web", "one", "opacity", "one", "opacity", true, false),
        ("web", "one", "opacity", "two", "opacity", false, false),
        ("web", "one", "opacity", "one", "color", false, false),
        ("web#b", "one", "opacity", "one", "opacity", false, false),
        ("web", "roundness", "", "dial:roundness", "", false, false),
        (
            "web",
            "secondary-label",
            "",
            "-exact-secondary-label",
            "",
            false,
            false,
        ),
        ("web", "one", "", "two", "", false, false),
        ("web", "one", "", "one", "", true, false),
    ] {
        let ingress = Ingress::new(Some(dir));
        let (tx, rx) = std::sync::mpsc::channel();
        let (reply, _) = std::sync::mpsc::channel();
        let post = |host: &str, target: &str, property: &str| {
            let record = if property.is_empty() {
                json!({"set_token":{"name":target,"value":"12px"}})
            } else {
                json!({"set_style":{"test_id":target,"property":property,"value":if property=="opacity"{"0.2"}else{"#245f93"}}})
            };
            let op = Op::Host {
                host: host.into(),
                record,
            };
            assert!(ingress
                .send(&tx, Msg::Call(1, Ok(op), reply.clone()))
                .is_ok());
            let Msg::Edit(_, _, _, _, permit) = rx.recv().unwrap() else {
                panic!("edit")
            };
            let queue = ingress.queue.lock().unwrap();
            let key = match &queue.previous.as_ref().unwrap().target {
                Target::Style(id, prop) => json!([2, id, prop, 0, 0, 0]),
                Target::Design(path, s) => json!([
                    3,
                    path.file_name().unwrap().to_str().unwrap(),
                    "",
                    s.line,
                    s.col,
                    s.end_col
                ]),
            };
            (permit, key)
        };
        let (first, left) = post("web", a, p);
        if published {
            assert!(first.publish())
        }
        if barrier {
            ingress.barrier()
        }
        let (_second, right) = post(host, b, q);
        println!(
            "{}",
            json!([
                "queue",
                host,
                left,
                right,
                barrier,
                published,
                first.superseded(),
                first.publish()
            ])
        );
    }
}
