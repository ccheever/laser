fn take<E: Engine>(engine: &mut E, held: &mut Snapshot, ack: bool) -> Checked<Option<bool>> {
    let mut revision = None;
    let mut request = k::slice_take(0, false, ack, true).unwrap();
    let mut error = None;
    loop {
        match request {
            0 => return Ok(None),
            1 => match engine.take_revision() {
                Ok(value) => revision = value,
                Err(e) => error = Some(e),
            },
            2 => error = held.apply(revision.as_ref().unwrap()).err(),
            3 => {
                let h = revision.as_ref().unwrap().header;
                let response =
                    engine.acknowledge(Acknowledgement::new(h.session, h.revision, h.generation));
                if response != Verdict::Accepted {
                    error = Some("presentation acknowledgement refused".into());
                }
            }
            4 => return Ok(Some(revision.as_ref().unwrap().header.whole != 0)),
            5 => return Err(error.unwrap()),
            _ => unreachable!(),
        }
        request = k::slice_take(request, revision.is_some(), ack, error.is_none()).unwrap();
    }
}
