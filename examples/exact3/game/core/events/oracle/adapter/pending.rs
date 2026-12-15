impl Pending {
    pub(crate) fn read(
        bytes: &[u8],
        version: u32,
    ) -> Result<(Self, Vec<InputEvent>, Anchors), DecodeError> {
        let mut inline = [0; 512];
        let mut extra;
        let dst = if bytes.len() <= inline.len() - 8 {
            &mut inline[..]
        } else {
            extra = vec![0; bytes.len() + 8];
            &mut extra[..]
        };
        let res = k::gc_events_pending(bytes, version, cfg!(exact_game_two_contacts), false, dst)
            .unwrap();
        if res.status != 0 {
            // Recover Data's concrete wire diagnostics including type ids.
            let r = &mut Reader::new(bytes);
            if version == 3 {
                Vec::<Held>::decode(r)?;
                Vec::<InputEvent>::decode(r)?;
            } else {
                Self::decode(r)?;
            }
            if !r.is_empty() {
                Vec::<InputEvent>::decode(r)?;
            }
            Anchors::read(r)?;
            r.finish()?;
            return Err(DecodeError::Invalid {
                at: res.at as usize,
                what: "invalid input",
            });
        }
        let r = &mut Reader::new(&dst[..res.length as usize]);
        let pending = Self::decode(r)?;
        let moves = if r.is_empty() {
            vec![]
        } else {
            Vec::decode(r)?
        };
        let anchors = Anchors::read(r)?;
        r.finish()?;
        Ok((pending, moves, anchors))
    }

    pub(crate) fn write(&self, moves: &Vec<InputEvent>, anchors: &Anchors, w: &mut Writer) {
        let mut data = Writer::new();
        self.encode(&mut data);
        moves.encode(&mut data);
        anchors.write(&mut data);
        let mut dst = vec![0; data.as_bytes().len()];
        let res = k::gc_events_pending(
            data.as_bytes(),
            5,
            cfg!(exact_game_two_contacts),
            false,
            &mut dst,
        )
        .unwrap();
        assert_eq!(res.status, 0);
        w.raw(&dst[..res.length as usize]);
    }

    pub(crate) fn validate(
        &self,
        now: Tick,
        moves: &[InputEvent],
        anchors: &[ContactAnchor],
    ) -> Result<(), DecodeError> {
        let mut data = Writer::new();
        self.encode(&mut data);
        data.len(moves.len());
        for e in moves {
            e.encode(&mut data);
        }
        data.len(anchors.len());
        for a in anchors {
            a.encode(&mut data);
        }
        let what=match k::gc_events_validate(data.as_bytes(),now.0,cfg!(exact_game_two_contacts)).unwrap(){
            0=>return Ok(()),
            11=>"pending ticks in ascending order, none before the saved tick; queue through Sim::input",
            12=>"at most 256 buffered or queued actions per player; consume or reduce pending presses",
            13=>"held pointer moves for an unrun tick; queue other input through Sim::input",
            14=>"press anchor for a contact that is not held; queue pointer input through Sim::input",
            15=>"duplicate press anchor for one contact; queue pointer input through Sim::input",
            _=>unreachable!(),
        };
        Err(DecodeError::Invalid { at: 0, what })
    }

    pub(crate) fn hash_encode(&self, w: &mut Writer) {
        let src = encode(self);
        let mut dst = vec![0; src.len()];
        let res =
            k::gc_events_pending(&src, 5, cfg!(exact_game_two_contacts), true, &mut dst).unwrap();
        assert_eq!(res.status, 0);
        w.raw(&dst[..res.length as usize]);
    }
}

impl Input {
    pub(crate) fn hash_moves(&self, hash: &mut crate::data::Hasher, scratch: &mut Writer) {
        scratch.clear();
        self.moves.encode(scratch);
        self.anchors.primary.encode(scratch);
        #[cfg(exact_game_two_contacts)]
        self.anchors.slots.encode(scratch);
        #[cfg(not(exact_game_two_contacts))]
        scratch.len(0);
        let src = scratch.as_bytes();
        let mut indices = vec![0; src.len() / 13 + 1];
        let mut dst = vec![0; src.len() + 26];
        let n =
            k::gc_events_hash_moves(src, self.event_fault() == 13, &mut indices, &mut dst).unwrap();
        hash.raw(&dst[..n as usize]);
    }
}
impl crate::Sim {
    pub fn holding(&self) -> Vec<InputEvent> {
        let src = self.input.event_frame(false);
        let mut dst = vec![0; src.len() * 7 + 16];
        let mut rows = vec![0; src.len() * 2 + 16];
        let n = k::gc_sim_holding(&src, self.tick().0, &mut rows, &mut dst).unwrap();
        crate::data::decode(&dst[..n as usize]).unwrap()
    }

    #[cfg(exact_game_two_contacts)]
    pub fn contact_cancellations(&self) -> Vec<InputEvent> {
        let mut w = Writer::new();
        self.input.pending.contacts.encode(&mut w);
        self.input.anchors.primary.encode(&mut w);
        self.input.anchors.slots.encode(&mut w);
        self.input.pending.queue.encode(&mut w);
        self.input.moves.encode(&mut w);
        let src = w.as_bytes();
        let mut rows = vec![0; src.len() * 2 + 16];
        let mut dst = vec![0; src.len() * 2 + 16];
        let n = k::gc_sim_contact_cancellations(src, self.tick().0, &mut rows, &mut dst).unwrap();
        crate::data::decode(&dst[..n as usize]).unwrap()
    }
}
