// This module is appended only to a fault-injection build of the adapter.
#[cfg(test)]
mod jobs_runtime {
    use super::*;
    use std::sync::{mpsc, Arc};

    #[test]
    fn workers() {
        let root = tempfile::tempdir().unwrap();
        let dir = root.path();
        let mut handles = Handles::default();
        let mut hosts = Running::new(crate::Hosts::default(), dir, None, None);
        let (tx, rx) = mpsc::channel();
        let open = handles
            .start(&mut hosts, "web".into(), "/".into(), tx.clone())
            .unwrap();
        assert!(open.handle.ends_with("/open-1"));
        assert!(handles
            .blocked_host("web")
            .unwrap()
            .message
            .contains(&open.handle));
        eprintln!("RUST open_len {}", open.handle.len());
        eprintln!("RUST open_id {}", open.handle.rsplit('-').next().unwrap());
        eprintln!(
            "RUST busy_len {}",
            handles.blocked_host("web").unwrap().message.len()
        );
        handles.join();
        let Msg::Opened(handle, _, verdict, at) = rx.try_recv().unwrap() else {
            panic!("opened")
        };
        handles.finish(&handle, verdict, at);

        let verifier: crate::Verifier = Arc::new(|_, depth, states, _| {
            assert_eq!((depth, states), (Some(0), Some(3)));
            OpenVerdict {
                result: serde_json::json!({"checkpoint":"done"}),
                findings: vec![],
                text: "answer".into(),
            }
        });
        let info = handles
            .verify(
                Some(&verifier),
                Verify {
                    app: Some(dir),
                    dir,
                    depth: Some(0),
                    states: Some(3),
                    merge: None,
                },
                tx,
            )
            .unwrap();
        eprintln!("RUST verify_id {}", info.handle.rsplit('-').next().unwrap());
        eprintln!("RUST bounds_len {}", info.url.len());
        assert_eq!(info.url, "depth Some(0), states Some(3)");
        handles.join();
        let Msg::Verified(handle, verdict, at) = rx.try_recv().unwrap() else {
            panic!("verified")
        };
        let (tell, reply) = mpsc::channel();
        handles.wait(42, handle.clone(), 10000, tell, "before".into());
        assert!(handles.deadline().unwrap() > Instant::now());
        std::fs::write(
            dir.join("verify-2.open-stage.json"),
            br#"{"name":"recorded","started_at_ms":0}"#,
        )
        .unwrap();
        handles.finish(&handle, verdict, at);
        let listed = handles.list().unwrap();
        assert_eq!(listed[1].state, "passed");
        assert_eq!(listed[1].stage, "recorded");
        assert!(listed[1].stage_elapsed_ms > 0);
        handles.wake("after");
        let answer = reply.try_recv().unwrap();
        eprintln!(
            "ANSWER {:?}",
            (
                &info.url,
                &listed[1].state,
                &listed[1].stage,
                answer.seq,
                &answer.checkpoint
            )
        );
        eprintln!("RUST reply_seq {}", answer.seq);
        assert_eq!((answer.seq, answer.checkpoint), (42, "done".into()));
        assert!(matches!(answer.result,Ok(Answer::OpenDone(v)) if v.text=="answer"));
    }
}
