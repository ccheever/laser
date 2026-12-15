impl Painter {
    fn apply_words(&mut self, s: &[u64]) {
        self.base = s[0] as u32;
        self.next = s[1];
        if s[2] == 0 {
            self.resources = None;
        }
        self.peak = s[3];
        let pair = |i: usize| (s[i] != 0).then_some(SubmissionId(s[i + 1]));
        self.slots = [pair(4), pair(6)];
        self.creating = pair(8);
        self.trimming = s[10] != 0;
        self.retiring = pair(11);
        self.fatal = s[13] != 0;
        if s[14] == 0 {
            self.fault = None;
        }
        self.pipelines = s[15];
        self.scratch = s[16] & 1 != 0;
        self.glyph_ready = s[16] & 2 != 0;
        self.blur_ready = s[16] & 4 != 0;
        self.making.clear();
        for row in s[18..].chunks_exact(3).take(s[17] as usize) {
            self.making.push((
                SubmissionId(row[0]),
                Created {
                    pipelines: row[1],
                    scratch: row[2] & 1 != 0,
                    glyph: row[2] & 2 != 0,
                    blur: row[2] & 4 != 0,
                },
            ));
        }
    }

    fn forward_reply(&mut self, reply: Reply, embedded: bool) {
        let (kind, tag) = match &reply.body {
            ReplyBody::Committed => (1, 0),
            ReplyBody::Refused(_) => (2, 0),
            ReplyBody::Readback { id, .. } => (3, *id),
            ReplyBody::DeviceLost { .. } => (4, 0),
            ReplyBody::Fault { .. } => (5, 0),
            _ => (0, 0),
        };
        let mut s = self.state_words();
        let action =
            gp_engine::gp_observe(&mut s, kind, reply.submission.0, tag, embedded).unwrap();
        assert!(action < 8);
        self.apply_words(&s);
        if action & 2 != 0 {
            self.glyph_cache.clear();
        }
        if action & 4 != 0 {
            self.fault = Some(match &reply.body {
                ReplyBody::DeviceLost { .. } => "device lost; rebuild the painter".into(),
                ReplyBody::Refused(e) => e.reason.clone(),
                ReplyBody::Fault { reason, .. } => reason.clone(),
                _ => unreachable!(),
            });
        }
        if action & 1 != 0 {
            self.other.push(reply);
        }
    }
}
