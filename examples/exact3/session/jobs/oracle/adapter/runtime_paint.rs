#[cfg(test)]
mod jobs_runtime {
    use super::*;
    use std::sync::mpsc;

    #[test]
    fn paint() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("app.forma");
        std::fs::write(&path, "forma sample\n\ntheme\n  one = #112233\n").unwrap();
        let q = Ingress::new(Some(root.path()));
        let (tx, rx) = mpsc::channel();
        let (reply, _) = mpsc::channel();
        let post = || {
            let op = Op::EditHostToken {
                host: "web".into(),
                name: "one".into(),
                value: "#abcdef".into(),
                range: None,
            };
            assert!(q.send(&tx, Msg::Call(1, Ok(op), reply.clone())).is_ok());
            let Msg::Edit(_, _, _, _, permit) = rx.try_recv().unwrap() else {
                panic!("edit")
            };
            permit
        };
        let first = post();
        std::fs::remove_file(path).unwrap();
        let second = post();
        let result = (first.superseded(), first.publish(), second.publish());
        eprintln!("ANSWER {result:?}");
        assert_eq!(result, (true, false, true));
        {
            let queue = q.queue.lock().unwrap();
            eprintln!("RUST reads {}", queue.reads);
            eprintln!("RUST record_action {}", 1 + queue.supersessions);
        }
        q.barrier();
    }
}
