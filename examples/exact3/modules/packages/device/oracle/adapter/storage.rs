// K assigns dense one-based handles. Only the host can move an opaque T.
fn publish<T>(slots: &mut Vec<u64>, replies: &mut Vec<T>, id: u64, result: T) {
    loop {
        let slot = dev_publish(slots, id, false).unwrap();
        if slot == u64::MAX {
            slots.resize(slots.len().saturating_mul(2).min(u32::MAX as usize), 0);
            continue;
        }
        if slot == replies.len() as u64 + 1 {
            replies.push(result);
        } else {
            replies[slot as usize - 1] = result;
        }
        return;
    }
}

fn take<T>(slots: &mut [u64], replies: &mut Vec<T>, id: u64) -> Option<T> {
    let slot = dev_publish(slots, id, true).unwrap();
    (slot != 0).then(|| replies.swap_remove(slot as usize - 1))
}

// Only the two projections emitted by the canonical calls can appear here.
fn pair_input<'a>(a: &'a HostReply, b: &'a HostReply) -> (DevPair, [&'a str; 2], &'a [u8]) {
    let mut p = DevPair::default();
    let fields = match a {
        HostReply::Pending { request_id } => {
            p.wait_info = 1;
            p.info = *request_id;
            ["", ""]
        }
        HostReply::Done(v) => {
            p.cpus = v["logicalCpus"].as_u64().unwrap();
            [v["arch"].as_str().unwrap(), v["os"].as_str().unwrap()]
        }
    };
    let connection = match b {
        HostReply::Pending { request_id } => {
            p.wait_net = 1;
            p.net = *request_id;
            &[][..]
        }
        HostReply::Done(v) => {
            p.reachable = v["isInternetReachable"]
                .as_bool()
                .map_or(0, |x| x as u32 + 1);
            p.save = v["saveData"].as_bool().unwrap() as u32;
            v["connection"].as_str().unwrap().as_bytes()
        }
    };
    (p, fields, connection)
}
