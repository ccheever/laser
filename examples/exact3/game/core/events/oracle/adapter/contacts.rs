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

    fn canonical(bytes: &[u8]) -> Result<Vec<u8>, DecodeError> {
        let mut dst = vec![0; bytes.len()];
        let ans = k::gc_events_anchors(bytes, cfg!(exact_game_two_contacts), &mut dst).unwrap();
        if ans.status != 0 {
            if ans.status == 10 {
                return Err(DecodeError::Invalid {
                    at: 0,
                    what: "held contact slots must be unique, ordered and down",
                });
            }
            // Translate the data reader's wire errors into the original enum.
            Self::unpack(bytes)?;
            return Err(DecodeError::Invalid {
                at: ans.at as usize,
                what: "invalid contacts",
            });
        }
        dst.truncate(ans.length as usize);
        Ok(dst)
    }

    pub(super) fn read(reader: &mut Reader<'_>) -> Result<Self, DecodeError> {
        let tail = reader.rest();
        let data = Self::canonical(tail)?;
        reader.take(tail.len())?;
        Self::unpack(&data)
    }

    pub(super) fn is_empty(&self) -> bool {
        Self::canonical(&self.transport()).unwrap().is_empty()
    }

    pub(super) fn write(&self, writer: &mut Writer) {
        writer.raw(&Self::canonical(&self.transport()).unwrap());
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
