impl Frame {
    fn view(&self) -> k::GrFrameView {
        let (kind, player) = match self {
            Self::Arguments { .. } => (4, 0),
            Self::Messages { .. } => (5, 0),
            Self::Player { player, .. } => (0, player.0),
        };
        k::gr_frame_view(
            self.tick().0,
            self.ordinal(),
            kind,
            player,
            0,
            grbindings::width(self.events().len()),
        )
        .unwrap()
    }
    pub(crate) fn tag(&self) -> u16 {
        self.view().tag as u16
    }
    pub(crate) fn name(&self) -> Fragment {
        let f = self.view();
        match f.name {
            925 => refusal::frame_arguments().0,
            926 => refusal::frame_messages().0,
            927 => refusal::frame_player(f.tag as u8).0,
            _ => unreachable!(),
        }
    }
    pub(crate) fn bytes(&self) -> Vec<u8> {
        let f = self.view();
        let mut w = Writer::new();
        for e in self.events() {
            w.raw(&crate::codec::event_bytes(e));
        }
        let mut dst = vec![0; w.as_bytes().len() + 12];
        let n = k::gr_frame_bytes(&mut dst, f.ordinal, f.count, w.as_bytes()).unwrap();
        assert_eq!(n as usize, dst.len());
        dst
    }
    pub(crate) fn validate(&self) -> Result<(), Error> {
        let f = self.view();
        if f.code == 913 {
            return Err(refusal::empty_frame(self.name()));
        }
        for e in self.events() {
            if k::gr_frame_validate(f.tick, f.tag, e.at.0, crate::events::category(e) as u32)
                .unwrap()
                != 0
            {
                return Err(refusal::invalid_frame(self.name(), f.tick));
            }
        }
        Ok(())
    }
}
pub(crate) fn schema(d: &Description) -> Vec<u8> {
    let mut args = Writer::new();
    d.arguments.encode(&mut args);
    let [cols, res] = [&d.columns, &d.resources].map(|entries| {
        let mut w = Writer::new();
        for (id, shape) in entries {
            w.u64(*id);
            shape.encode(&mut w);
        }
        w.into_bytes()
    });
    let ids: Vec<_> = d.content.iter().flat_map(|id| id.to_le_bytes()).collect();
    let mut dst = vec![0; args.as_bytes().len() + cols.len() + res.len() + ids.len() + 12];
    let size = k::gr_schema(
        &mut dst,
        args.as_bytes(),
        &cols,
        &res,
        &ids,
        grbindings::width(d.columns.len()),
        grbindings::width(d.resources.len()),
        grbindings::width(d.content.len()),
    )
    .unwrap();
    assert!(size as usize <= dst.len());
    dst.truncate(size as usize);
    dst
}
