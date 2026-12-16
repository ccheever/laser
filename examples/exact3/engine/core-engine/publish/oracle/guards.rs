
#[test]
fn receipt_checks_session_before_generation() {
    let plan = contract::compile("component App\n  view\n    text \"Inbox\"\n").unwrap();
    let mut h = crate::failure_tests::Host::new(&plan);
    h.apply(&crate::failure_tests::Op::Open("/"));
    let head=h.engine.take_revision().unwrap().unwrap().header;
    let wrong=|session,generation| Acknowledgement::new(session,head.revision,generation);
    assert_eq!(h.engine.acknowledge(wrong(head.session^1,head.generation^1)), Verdict::WrongSession);
    assert_eq!(h.engine.acknowledge(wrong(head.session,head.generation^1)), Verdict::StaleGeneration);
    assert_eq!(h.engine.acknowledge(wrong(head.session,head.generation)), Verdict::Accepted);
}

#[test]
fn acknowledged_batch_is_delivered_once() {
    let plan = contract::compile("component App\n  view\n    text \"Inbox\"\n").unwrap();
    let mut h = crate::failure_tests::Host::new(&plan);
    h.apply(&crate::failure_tests::Op::Open("/"));
    h.engine.window.pending_host_commands.push(state::PendingHostCommand::Blur);
    let head=h.engine.take_revision().unwrap().unwrap().header;
    let ack=Acknowledgement::new(head.session,head.revision,head.generation);
    assert_eq!(h.engine.acknowledge(ack),Verdict::Accepted);
    assert_eq!(h.engine.take_acknowledged_host_commands(ack),[HostCommand::Blur]);
    assert!(h.engine.take_acknowledged_host_commands(ack).is_empty());
}
