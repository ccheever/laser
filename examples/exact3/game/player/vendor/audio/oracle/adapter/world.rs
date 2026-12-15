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
fn scan(s: &mut [u64; 12], looks: &Looks) -> Option<Entity> {
    s[5] = 0;
    for c in looks.changes(0) {
        let e = match c.owner() {
            Owner::Entity(e) => Some(*e),
            _ => None,
        };
        match k::ga_listener(
            s,
            c.look() == Listener::ID && looks.row::<Listener>(c.owner()).is_some(),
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
    (s[5] != 0).then(|| rows::entity(s[6]))
}
fn changed(
    looks: &Looks,
    since: u64,
    read: &Read,
    seed: Option<Fault>,
    inspected: &mut u64,
) -> Vec<AudioCommand> {
    let mut s = [0; 12];
    let mut out = Vec::new();
    let init = k::ga_changes(
        &mut s,
        read.tick().0,
        seed.map_or(0, |x| x as u64 + 1),
        looks.starts_over(since),
    )
    .unwrap();
    if init != 0 {
        out.push(declared(
            init,
            s[0],
            VoiceKey::Instance(0),
            None,
            None,
            read,
        ));
    }
    for c in looks.changes(since) {
        let owner = c.owner();
        let v = if c.look() == Voice::ID {
            looks.row::<Voice>(owner).map(|x| x.0)
        } else {
            None
        };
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
            let at = match owner {
                Owner::Entity(e) if tag != 3 => Some(*e),
                _ => None,
            };
            out.push(declared(tag, s[0], VoiceKey::of(owner), v, at, read));
        }
    }
    if s[2] != 0 {
        let e = scan(&mut s, looks);
        out.insert(
            s[3] as _,
            declared(6, s[0], VoiceKey::Instance(0), None, e, read),
        );
    }
    if s[1] == 2 {
        for (owner, v) in looks.instances::<Voice>() {
            let tag = k::ga_look(&mut s, Voice::ID, Voice::ID, Listener::ID, 1, true).unwrap();
            let at = match owner {
                Owner::Entity(e) => Some(*e),
                _ => None,
            };
            out.push(declared(tag, s[0], VoiceKey::of(owner), Some(v), at, read));
        }
    }
    *inspected = s[4];
    out
}
fn poses(
    looks: &Looks,
    since: Revision,
    read: &Read,
    placed: &[Entity],
    (seed, inspected): (Option<Fault>, &mut u64),
) -> Vec<AudioCommand> {
    let mut s = [0; 12];
    let mut out = Vec::new();
    k::ga_changes(
        &mut s,
        read.tick().0,
        seed.map_or(0, |x| x as u64 + 1),
        false,
    )
    .unwrap();
    for (e, present) in read.poses_marked(since) {
        let v = e.and_then(|e| looks.get::<Voice>(e));
        let listener = e.is_some_and(|e| looks.get::<Listener>(e).is_some());
        let flags = k::ga_pose(&mut s, 0, e.is_some(), present, v.is_some(), listener).unwrap();
        if flags & 4 != 0 {
            scan(&mut s, looks);
        }
        if flags & 1 != 0 {
            out.push(declared(2, s[0], VoiceKey::Entity(e.unwrap()), v, e, read));
        }
        if flags & 2 != 0 {
            out.push(declared(6, s[0], VoiceKey::Instance(0), None, e, read));
        }
    }
    for &e in placed {
        let v = looks.get::<Voice>(e);
        if k::ga_pose(
            &mut s,
            1,
            true,
            read.has::<WorldPose>(e),
            v.is_some(),
            false,
        )
        .unwrap()
            != 0
        {
            out.push(declared(2, s[0], VoiceKey::Entity(e), v, None, read));
        }
    }
    if k::ga_pose(&mut s, 2, false, false, false, false).unwrap() != 0 {
        out.push(declared(6, s[0], VoiceKey::Instance(0), None, None, read));
    }
    *inspected = s[4];
    out
}
