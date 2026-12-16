use crate::events as k;

/// A held contact: one row of the list K declares and keeps in key order.
#[cfg(exact_game_two_contacts)]
#[repr(transparent)]
#[derive(Clone, Copy, Default, PartialEq)]
pub(crate) struct HeldContact(k::GcEventsHeldRow);

#[cfg(exact_game_two_contacts)]
impl Eq for HeldContact {}

#[cfg(exact_game_two_contacts)]
impl std::fmt::Debug for HeldContact {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        super::row_text(&[], std::slice::from_ref(&self.0), 1, f)
    }
}

#[cfg(exact_game_two_contacts)]
impl HeldContact {
    /// The sample as a row K reads: the pointer's fields and Data tags.
    fn sample(player: Player, slot: ContactSlot, p: &Pointer) -> k::GcEventsHeldRow {
        let (o, d) = p.ray.map_or(([0; 3], [0; 3]), |r| (r.origin, r.direction));
        k::GcEventsHeldRow {
            player: player.0,
            slot: slot as u32,
            x: p.position[0],
            y: p.position[1],
            width: p.view_size[0],
            height: p.view_size[1],
            view: p.view,
            phase: p.phase as u32,
            ray: u8::from(p.ray.is_some()),
            ox: o[0],
            oy: o[1],
            oz: o[2],
            dx: d[0],
            dy: d[1],
            dz: d[2],
            ax: 0,
            ay: 0,
            owned: 0,
        }
    }
}

#[cfg(exact_game_two_contacts)]
#[allow(unsafe_code)]
fn held_rows(rows: &[HeldContact]) -> &[k::GcEventsHeldRow] {
    // SAFETY: HeldContact is repr(transparent) over GcEventsHeldRow.
    unsafe { std::slice::from_raw_parts(rows.as_ptr().cast(), rows.len()) }
}

#[cfg(exact_game_two_contacts)]
#[allow(unsafe_code)]
fn held_rows_mut(rows: &mut [HeldContact]) -> &mut [k::GcEventsHeldRow] {
    // SAFETY: HeldContact is repr(transparent) over GcEventsHeldRow.
    unsafe { std::slice::from_raw_parts_mut(rows.as_mut_ptr().cast(), rows.len()) }
}

/// K writes the Debug text of both lists, as the derived impl would; a
/// pretty row is at most about 750 bytes, so the room is twice that.
impl std::fmt::Debug for Anchors {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let held = self.held();
        let mut dst = vec![0; 64 + 320 * self.primary.len() + 1536 * held.len()];
        let n = k::gc_events_rows_text(
            super::anchor_rows(&self.primary),
            self.primary.len().try_into().unwrap(),
            held,
            held.len().try_into().unwrap(),
            2,
            u32::from(cfg!(exact_game_two_contacts)),
            f.alternate(),
            &mut dst,
        )
        .unwrap();
        f.write_str(std::str::from_utf8(&dst[..n as usize]).unwrap())
    }
}

/// Room for K to write into: the stack for a few rows, as the original's
/// encode allocates nothing for empty lists, otherwise the heap.
fn scratch(size: usize, f: impl FnOnce(&mut [u8])) {
    let mut stack = [0u8; 256];
    if size <= stack.len() {
        f(&mut stack[..size]);
    } else {
        f(&mut vec![0; size]);
    }
}

impl Anchors {
    fn held(&self) -> &[k::GcEventsHeldRow] {
        #[cfg(exact_game_two_contacts)]
        return held_rows(&self.slots);
        #[cfg(not(exact_game_two_contacts))]
        &[]
    }

    /// K writes the rows: mode 0 as a save's tail, 1 as both lists of an
    /// event frame or the move hash.
    pub(super) fn lists(&self, mode: u32, w: &mut Writer) {
        let held = self.held();
        scratch(8 + 13 * self.primary.len() + 63 * held.len(), |dst| {
            let n = k::gc_events_rows_write(
                super::anchor_rows(&self.primary),
                self.primary.len().try_into().unwrap(),
                held,
                held.len().try_into().unwrap(),
                mode,
                dst,
            )
            .unwrap();
            w.raw(&dst[..n as usize]);
        });
    }

    /// The primary list alone, as validation reads it.
    pub(super) fn primary_list(rows: &[ContactAnchor], w: &mut Writer) {
        scratch(4 + 13 * rows.len(), |dst| {
            let n = k::gc_events_rows_write(super::anchor_rows(rows), rows.len().try_into().unwrap(), &[], 0, 2, dst)
                .unwrap();
            w.raw(&dst[..n as usize]);
        });
    }

    /// K reads rows from the lists at `at`: a save's tail, which must end
    /// `src`, or the two lists of an event frame. The refusal is built from
    /// K's status and offset alone; `base` is where `src` starts in the
    /// enclosing reader, as the original reader reports it.
    ///
    /// K reads first into no rows, so empty lists allocate nothing, as
    /// the original's do; on K's capacity refusal (status 9) Rust lends
    /// room for as many rows as the bytes could hold and K reads again.
    pub(super) fn parse(src: &[u8], at: usize, base: usize, lists: bool) -> Result<(Self, usize), DecodeError> {
        let mut primary = Vec::new();
        #[cfg(exact_game_two_contacts)]
        let mut slots = Vec::new();
        let mut ans = k::GcEventsRows { status: 9, at: 0, primary: 0, held: 0 };
        for room in [0, src.len() - at] {
            if ans.status != 9 {
                break;
            }
            primary.resize(room.div_ceil(13), ContactAnchor::default());
            #[cfg(exact_game_two_contacts)]
            slots.resize(room.div_ceil(39), HeldContact::default());
            #[cfg(exact_game_two_contacts)]
            let held = held_rows_mut(&mut slots);
            #[cfg(not(exact_game_two_contacts))]
            let held: &mut [k::GcEventsHeldRow] = &mut [];
            ans = k::gc_events_rows_read(
                src,
                at.try_into().unwrap(),
                cfg!(exact_game_two_contacts),
                lists,
                super::anchor_rows_mut(&mut primary),
                held,
            )
            .unwrap();
        }
        let p = ans.at as usize;
        let tag = |ty: &str| DecodeError::UnknownVariant {
            ty: crate::data::fnv1a(ty.as_bytes()),
            tag: u32::from_le_bytes(src[p..][..4].try_into().unwrap()),
        };
        use crate::data::Named;
        let at = base + p;
        match ans.status {
            0 => {}
            1 => return Err(DecodeError::End { at }),
            2 => return Err(DecodeError::Invalid { at, what: "a count within the bytes" }),
            4 => return Err(DecodeError::Invalid { at, what: "a bool" }),
            5 => return Err(tag(<crate::ContactSlot as Named>::NAME)),
            6 => return Err(tag(<crate::PointerPhase as Named>::NAME)),
            8 => return Err(DecodeError::Invalid { at, what: "the end of the value" }),
            10 => {
                return Err(DecodeError::Invalid {
                    at: 0,
                    what: "held contact slots must be unique, ordered and down",
                })
            }
            status => unreachable!("anchors status {status}"),
        }
        primary.truncate(ans.primary as usize);
        #[cfg(exact_game_two_contacts)]
        slots.truncate(ans.held as usize);
        Ok((
            Self {
                primary,
                #[cfg(exact_game_two_contacts)]
                slots,
            },
            ans.at as usize,
        ))
    }

    pub(super) fn read(reader: &mut Reader<'_>) -> Result<Self, DecodeError> {
        let tail = reader.rest();
        let (anchors, end) = Self::parse(tail, 0, reader.position(), false)?;
        reader.take(end)?;
        Ok(anchors)
    }

    pub(super) fn write(&self, writer: &mut Writer) {
        self.lists(0, writer);
    }

    /// The press anchor of a primary contact.
    pub(super) fn primary_anchor(&self, player: Player, view: u32) -> Option<[i32; 2]> {
        let rows = super::anchor_rows(&self.primary);
        let i = k::gc_events_rows_primary(rows, rows.len().try_into().unwrap(), player.0, view).unwrap();
        (i != u32::MAX).then(|| self.primary[i as usize].at())
    }

    #[cfg(not(exact_game_two_contacts))]
    pub(super) fn slot_anchor(&self, _: Player, _: u32, _: ContactSlot) -> Option<[i32; 2]> {
        None
    }

    #[cfg(exact_game_two_contacts)]
    pub(super) fn slot_anchor(&self, player: Player, view: u32, slot: ContactSlot) -> Option<[i32; 2]> {
        let rows = held_rows(&self.slots);
        let i = k::gc_events_rows_find(rows, rows.len().try_into().unwrap(), player.0, view, slot as u32).unwrap();
        (i != u32::MAX).then(|| [rows[i as usize].ax, rows[i as usize].ay])
    }

    /// K changes one contact in place; Rust lends one spare row for a down.
    #[cfg(exact_game_two_contacts)]
    pub(super) fn admit(&mut self, player: Player, slot: ContactSlot, pointer: Pointer, owned: bool) -> bool {
        let sample = HeldContact::sample(player, slot, &pointer);
        let count = self.slots.len();
        self.slots.push(HeldContact::default());
        let result = k::gc_events_rows_admit(
            held_rows_mut(&mut self.slots),
            count.try_into().unwrap(),
            std::slice::from_ref(&sample),
            owned,
        )
        .unwrap();
        assert_eq!(result.status, 0);
        self.slots.truncate(result.held as usize);
        result.at != 0
    }
}
