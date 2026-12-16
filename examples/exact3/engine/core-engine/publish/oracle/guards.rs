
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

#[test]
fn published_headers_survive_scroll_and_reset() {
    let mut headers=crate::state::HeaderStore::default();
    let slot=|slot,generation|exact_core::SlotId{slot,generation};
    let next=1u64<<32;
    assert!(headers.is_empty());
    assert_eq!(headers.publish_headers(&[1,0,next,1]),Some((vec![],vec![0,next,1])));
    assert_eq!(headers.publish_headers(&[next,1,0]),None);
    assert!(headers.contains(&slot(0,1)));
    assert!(!headers.contains(&slot(1,1)));
    assert!(headers.remove(&slot(0,1)));
    assert!(!headers.remove(&slot(0,1)));
    assert!(!headers.contains(&slot(0,1)));
    assert_eq!(headers.publish_headers(&[next+1,0]),Some((vec![1],vec![next+1])));
    headers.clear();
    assert!(headers.is_empty());
    assert_eq!(headers.publish_headers(&[0]),Some((vec![],vec![0])));
}
