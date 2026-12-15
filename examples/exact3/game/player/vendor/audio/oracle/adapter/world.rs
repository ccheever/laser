fn deliver<'a>(delivered: impl IntoIterator<Item = &'a Outbound>) -> Vec<AudioCommand> {
    delivered
        .into_iter()
        .filter_map(|o| {
            let mut row = [0; 32];
            let status = match o {
                Outbound::Message(_) => k::ga_delivery(0, 0, 0, 0, 0, 0, &[], &mut row),
                Outbound::Cue(c) | Outbound::Replayed(c) => k::ga_delivery(
                    1,
                    c.key.tick.0,
                    c.key.kind,
                    c.key.source.is_some() as _,
                    c.key.source.map_or(0, rows::pack),
                    c.key.n as _,
                    &c.payload,
                    &mut row,
                ),
            }
            .unwrap();
            match status {
                0 => None,
                1 => Some(rows::command(&row)),
                _ => raise(refusal::cue_not_play(PLAY.name, row[31])),
            }
        })
        .collect()
}
fn declared(
    tag: u32,
    tick: u64,
    key: VoiceKey,
    voice: Option<&Voice>,
    at: Option<Entity>,
    read: &Read,
) -> AudioCommand {
    let mut row = [0; 32];
    if let Some(v) = voice {
        crate::put_voice(&mut row, v);
    }
    let (owner, id) = match key {
        VoiceKey::Entity(e) => (0, rows::pack(e)),
        VoiceKey::Instance(i) => (1, i),
    };
    let pose = at
        .filter(|_| k::ga_query_place(tag, true).unwrap())
        .and_then(|e| {
            read.get::<WorldPose>(e)
                .map(|p| read.admit_world_pose(e, &p))
        })
        .map(|p| {
            let (t, q) = (p.translation, p.rotation);
            [t.x, t.y, t.z, q.x, q.y, q.z, q.w].map(rows::bits)
        });
    k::ga_declare(
        &mut row,
        tick,
        tag,
        owner,
        id,
        pose.as_ref().map_or(&[][..], |p| p.as_slice()),
    )
    .unwrap();
    rows::command(&row)
}
fn scan(s: &mut [u64; 12], looks: &Looks) {
    for c in looks.changes(0) {
        let e = match c.owner() {
            Owner::Entity(e) => Some(*e),
            _ => None,
        };
        match k::ga_scan_row(
            s,
            c.look(),
            Listener::ID,
            looks.row::<Listener>(c.owner()).is_some(),
            e.is_none(),
            e.map_or(0, rows::pack),
        )
        .unwrap()
        {
            480 => raise(refusal::listener_on_instance()),
            481 => {
                let (a, b) = (rows::entity(s[6]), rows::entity(s[7]));
                raise(refusal::two_listeners(
                    a.index,
                    a.generation,
                    b.index,
                    b.generation,
                ))
            }
            _ => (),
        }
    }
}
fn pull(
    looks: &Looks,
    since: Option<u64>,
    read: &Read,
    revision: Option<Revision>,
    placed: &[Entity],
    seed: Option<Fault>,
) -> (Vec<AudioCommand>, [u64; 2]) {
    let mut s = [0; 12];
    let mut out = Vec::new();
    let init = k::ga_changes(
        &mut s,
        read.tick().0,
        seed.map_or(0, |x| x as u64 + 1),
        since.is_some_and(|n| looks.starts_over(n)),
    )
    .unwrap();
    let none = VoiceKey::Instance(0);
    if init != 0 {
        out.push(declared(init, s[0], none, None, None, read));
    }
    let mut done = 0;
    loop {
        done = k::ga_query_next(&mut s, done, since.is_some(), revision.is_some()).unwrap();
        match done {
            0 => return (out, [s[9], s[4]]),
            1 => {
                for c in looks.changes(since.unwrap()) {
                    let owner = c.owner();
                    let v = looks.row::<Voice>(owner).map(|x| x.0);
                    let tag = k::ga_look(
                        &mut s,
                        c.look(),
                        Voice::ID,
                        Listener::ID,
                        c.change() as _,
                        v.is_some(),
                    )
                    .unwrap();
                    if tag != 0 {
                        out.push(look_command(tag, s[0], owner, v, read))
                    }
                }
            }
            2 => {
                scan(&mut s, looks);
                let mut request = [0; 3];
                let tag = k::ga_query_listener(&s, &mut request).unwrap();
                let at = (request[1] != 0).then(|| rows::entity(request[2]));
                out.insert(request[0] as _, declared(tag, s[0], none, None, at, read));
            }
            3 => {
                for (owner, v) in looks.instances::<Voice>() {
                    let tag =
                        k::ga_look(&mut s, Voice::ID, Voice::ID, Listener::ID, 1, true).unwrap();
                    out.push(look_command(tag, s[0], owner, Some(v), read));
                }
            }
            4 => {
                for (e, present) in read.poses_marked(revision.unwrap()) {
                    let v = e.and_then(|e| looks.get::<Voice>(e));
                    let listener = e.is_some_and(|e| looks.get::<Listener>(e).is_some());
                    let mut tags = k::ga_mark(
                        &mut s,
                        0,
                        e.map_or(0, rows::pack),
                        e.is_some(),
                        present,
                        v.is_some(),
                        listener,
                    )
                    .unwrap();
                    if tags == 7 {
                        scan(&mut s, looks);
                        tags = k::ga_mark(&mut s, 3, 0, false, false, false, false).unwrap();
                    }
                    while tags != 0 {
                        out.push(declared(
                            tags & 255,
                            s[0],
                            VoiceKey::Entity(e.unwrap()),
                            v,
                            e,
                            read,
                        ));
                        tags >>= 8;
                    }
                }
            }
            5 => {
                for &e in placed {
                    let v = looks.get::<Voice>(e);
                    let tag = k::ga_mark(
                        &mut s,
                        1,
                        rows::pack(e),
                        true,
                        read.has::<WorldPose>(e),
                        v.is_some(),
                        false,
                    )
                    .unwrap();
                    if tag != 0 {
                        out.push(declared(tag, s[0], VoiceKey::Entity(e), v, None, read))
                    }
                }
            }
            6 => {
                let tag = k::ga_mark(&mut s, 2, 0, false, false, false, false).unwrap();
                if tag != 0 {
                    out.push(declared(tag, s[0], none, None, None, read))
                }
            }
            _ => unreachable!(),
        }
    }
}
fn look_command(
    tag: u32,
    tick: u64,
    owner: &Owner,
    v: Option<&Voice>,
    read: &Read,
) -> AudioCommand {
    let at = match owner {
        Owner::Entity(e) => Some(*e),
        _ => None,
    };
    declared(tag, tick, VoiceKey::of(owner), v, at, read)
}
