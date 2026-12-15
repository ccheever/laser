use crate::events as k;
impl Anchors {
    fn transport(&self) -> Vec<u8> {
        let mut w = Writer::new();
        self.primary.encode(&mut w);
        #[cfg(exact_game_two_contacts)]
        self.slots.encode(&mut w);
        w.into_bytes()
    }

    fn unpack(bytes: &[u8]) -> Result<Self, DecodeError> {
        let r = &mut Reader::new(bytes);
        let primary = if r.is_empty() {
            vec![]
        } else {
            Vec::decode(r)?
        };
        #[cfg(exact_game_two_contacts)]
        let slots = if r.is_empty() {
            vec![]
        } else {
            Vec::decode(r)?
        };
        r.finish()?;
        Ok(Self {
            primary,
            #[cfg(exact_game_two_contacts)]
            slots,
        })
    }

    /// K validates and canonicalizes the section. A refusal is rebuilt
    /// from K's status and offset alone; `base` is the section's offset in
    /// the enclosing reader, as the original reader reports it.
    fn canonical(bytes: &[u8], base: usize) -> Result<Vec<u8>, DecodeError> {
        let mut dst = vec![0; bytes.len()];
        let ans = k::gc_events_anchors(bytes, cfg!(exact_game_two_contacts), &mut dst).unwrap();
        let at = base + ans.at as usize;
        let tag = |ty: &str| DecodeError::UnknownVariant {
            ty: crate::data::fnv1a(ty.as_bytes()),
            tag: u32::from_le_bytes(bytes[ans.at as usize..][..4].try_into().unwrap()),
        };
        use crate::data::Named;
        match ans.status {
            0 => {
                dst.truncate(ans.length as usize);
                Ok(dst)
            }
            1 => Err(DecodeError::End { at }),
            2 => Err(DecodeError::Invalid { at, what: "a count within the bytes" }),
            4 => Err(DecodeError::Invalid { at, what: "a bool" }),
            5 => Err(tag(<crate::ContactSlot as Named>::NAME)),
            6 => Err(tag(<crate::PointerPhase as Named>::NAME)),
            8 => Err(DecodeError::Invalid { at, what: "the end of the value" }),
            10 => Err(DecodeError::Invalid {
                at: 0,
                what: "held contact slots must be unique, ordered and down",
            }),
            status => unreachable!("anchors status {status}"),
        }
    }

    pub(super) fn read(reader: &mut Reader<'_>) -> Result<Self, DecodeError> {
        let tail = reader.rest();
        let data = Self::canonical(tail, reader.position())?;
        reader.take(tail.len())?;
        Self::unpack(&data)
    }

    pub(super) fn is_empty(&self) -> bool {
        Self::canonical(&self.transport(), 0).unwrap().is_empty()
    }

    pub(super) fn write(&self, writer: &mut Writer) {
        writer.raw(&Self::canonical(&self.transport(), 0).unwrap());
    }

    pub(super) fn slot_anchor(
        &self,
        player: Player,
        view: u32,
        slot: ContactSlot,
    ) -> Option<[i32; 2]> {
        let bytes = self.transport();
        let at = k::gc_events_slot_anchor(&bytes, player.0, view, slot as u32).unwrap();
        if at == u32::MAX {
            return None;
        }
        Some(crate::data::decode(&bytes[at as usize..][..8]).unwrap())
    }

    #[cfg(exact_game_two_contacts)]
    pub(super) fn admit(
        &mut self,
        player: Player,
        slot: ContactSlot,
        pointer: Pointer,
        owned: bool,
    ) -> bool {
        let bytes = self.transport();
        let mut dst = vec![0; bytes.len() + 64];
        let result = k::gc_events_contact_admit(
            &bytes,
            &crate::data::encode(&pointer),
            player.0,
            slot as u32,
            owned,
            &mut dst,
        )
        .unwrap();
        assert_eq!(result.status, 0);
        *self = Self::unpack(&dst[..result.length as usize]).unwrap();
        result.at != 0
    }
}
