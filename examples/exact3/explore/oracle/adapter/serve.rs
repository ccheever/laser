fn unpack(row: &[u64], images: &[DurableState]) -> Command {
    let (a, b, c, d, e) = (row[1], row[2], row[3], row[4], row[5]);
    fn answer(tag: u64, n: u64) -> Answer {
        if tag == 0 {
            Answer::Value(n as i64)
        } else {
            Answer::Failed(n as u16)
        }
    }
    match row[0] {
        0 => Command::Call {
            owner: a,
            call: if b == 0 {
                Call::Posted
            } else {
                Call::Sync(SyncCall::ALL[b as usize - 1])
            },
            action: c as _,
        },
        1 => Command::Drain,
        2 => Command::Deliver {
            ticket: a,
            completion: Completion {
                sequence: b,
                answer: answer(c, d),
            },
        },
        3 => Command::ForeignDelivery {
            session: a,
            ticket: b,
            completion: Completion {
                sequence: c,
                answer: answer(d, e),
            },
        },
        4 => Command::Delay,
        5 => Command::Drop(a),
        6 => Command::Retire(a),
        7 => Command::Life {
            owner: a,
            life: [
                Life::Active,
                Life::HiddenKept,
                Life::HiddenPaused,
                Life::Inactive,
                Life::Retired,
            ][b as usize],
        },
        8 => Command::Create {
            parent: a,
            kind: [
                OwnerKind::Session,
                OwnerKind::Visit,
                OwnerKind::Component,
                OwnerKind::Argument,
            ][b as usize],
            key: c,
        },
        9 => Command::Suspend,
        10 => Command::Resume,
        11 => Command::Reload,
        12 => Command::RefuseNext,
        13 => Command::End,
        14 => Command::Restore,
        15 => Command::RestoreFrom(Box::new(images[a as usize].clone())),
        _ => panic!("command {row:?}"),
    }
}
fn encode(c: &Command, images: &mut Vec<DurableState>) -> [u64; 6] {
    let mut w = pack::pack(c);
    if let Command::RestoreFrom(d) = c {
        w[1] = images
            .iter()
            .position(|x| x == d.as_ref())
            .unwrap_or_else(|| {
                images.push(*d.clone());
                images.len() - 1
            }) as _;
    }
    w
}
fn calls<S: DoorSubject>(s: &mut S, rows: &[u64], images: &[DurableState]) -> Vec<u64> {
    let mut reply = vec![];
    for row in rows.chunks_exact(6) {
        let v = s.step(unpack(row, images)).verdict;
        reply.push(v as u64)
    }
    reply
}
fn serve<S: DoorSubject>(
    factory: &impl Fn(PressMode) -> S,
    slots: &mut [Option<S>; 3],
    images: &mut Vec<DurableState>,
    m: &[u64],
    request: u32,
) -> Vec<u64> {
    let slot = &mut slots[m[12] as usize];
    let start = m[13] as usize;
    let rows = &m[start..start + 6 * m[14] as usize];
    if request == 9 {
        let mut fixture = Fixture::from_id(m[2] as u16).unwrap().model();
        calls(&mut fixture, rows, images);
        images.push(fixture.into_durable());
        return vec![(images.len() - 1) as _];
    }
    if request == 1 || request == 2 {
        *slot = Some(factory(if request == 1 {
            PressMode::Posted
        } else {
            PressMode::Synchronous
        }));
        calls(slot.as_mut().unwrap(), rows, images);
        return vec![];
    }
    let s = slot.as_mut().unwrap();
    match request {
        3 => calls(s, rows, images),
        4 => pack::response(&s.step(unpack(rows, images)), images),
        5 | 8 => {
            let o = s.observe();
            let mut v = pack::observation(&o);
            if request == 8 {
                v.extend(request_text(&o.requests).bytes().map(u64::from))
            }
            v
        }
        6 => {
            let records = s.records();
            let mut v = vec![records.len() as u64];
            for r in &records {
                v.extend(encode(&r.input, images))
            }
            v.extend(trace_text(&records).bytes().map(u64::from));
            v
        }
        7 => s.state_key().into_iter().map(u64::from).collect(),
        _ => panic!("unrecognized K request {request}"),
    }
}
