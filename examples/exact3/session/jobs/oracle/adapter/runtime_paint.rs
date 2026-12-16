#[cfg(test)]
mod jobs_runtime {
    use super::*;
    use std::sync::mpsc;

    #[test]
    fn paint() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("app.forma");
        std::fs::write(&path, "forma sample\n\ntheme\n  -exact-secondary-label = #112233 scheme=fixed\n").unwrap();
        let q = Ingress::new(Some(root.path()));
        let (tx, rx) = mpsc::channel();
        let (reply, _) = mpsc::channel();
        let post = |wire| {
            let op = if wire {
                Op::Host {
                    host: "web".into(),
                    record: serde_json::json!({"set_token":{"name":"secondary-label","value":"#abcdef"}}),
                }
            } else {
                Op::EditHostToken {
                    host: "web".into(),
                    name: "secondary-label".into(),
                    value: "#abcdef".into(),
                    range: None,
                }
            };
            assert!(q.send(&tx, Msg::Call(1, Ok(op), reply.clone())).is_ok());
            let Msg::Edit(_, _, _, _, permit) = rx.try_recv().unwrap() else {
                panic!("edit")
            };
            permit
        };
        let first = post(true);
        std::fs::remove_file(path).unwrap();
        let second = post(false);
        let result = (first.superseded(), first.publish(), second.publish());
        eprintln!("ANSWER {result:?}");
        assert_eq!(result, (true, false, true));
        {
            let queue = q.queue.lock().unwrap();
            eprintln!("RUST reads {}", queue.reads);
            eprintln!("RUST record_action {}", 1 + queue.supersessions);
        }
        let size: usize = contract_lower::forma_vocab()
            .roles
            .iter()
            .map(|role| role.name.len() + 5)
            .sum();
        eprintln!("RUST roles_len {size}");
        q.barrier();
    }
}
