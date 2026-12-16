use super::*;
use crate::fh_calls::*;

pub(super) struct Resolution {
    pub newest: usize,
    pub oldest: usize,
    pub layout: Layout,
}

const ABSENT: u32 = 4;
const REMEDY: &str = "resolve the native head class before writing a head";

impl Volume {
    fn spare_head(&self, durable: u32, keep: u32) -> u32 {
        let [a, b, c, d] = self.heads;
        fh_head_slot(
            self.first_head.unwrap_or(4) as u32, durable, keep,
            a.is_some(), b.is_some(), c.is_some(), d.is_some(),
            a.map_or(0, |h| h.generation), b.map_or(0, |h| h.generation),
            c.map_or(0, |h| h.generation), d.map_or(0, |h| h.generation),
        )
    }

    pub(super) fn head_slot(&self) -> usize {
        let durable = fh_head_protect(
            self.durable_head.unwrap_or(4) as u32, self.seeded("HeadOverSynced"),
        );
        self.spare_head(durable, ABSENT) as usize
    }

    pub(super) fn require_resolved_heads(&self) -> io::Result<()> {
        let resolved = fh_head_resolved(self.head_resolution.is_some());
        debug_assert!(resolved, "{REMEDY}");
        match resolved {
            true => Ok(()),
            false => Err(io::Error::new(io::ErrorKind::InvalidData, REMEDY)),
        }
    }

    pub(super) fn require_head_pair(&self) -> io::Result<()> {
        match fh_head_generation(self.head_generation, 2) {
            u64::MAX => Err(io::ErrorKind::StorageFull.into()),
            _ => Ok(()),
        }
    }

    pub(super) fn durable_covers(&self, ends: [u64; 2]) -> bool {
        let h = self.durable_head.and_then(|i| self.heads[i]);
        fh_durable_covers(
            h.map_or(0, |h| h.root), self.root.generation,
            h.map_or(0, |h| h.ends[0]), h.map_or(0, |h| h.ends[1]),
            ends[0], ends[1], h.is_some(),
        )
    }

    pub(super) fn write_head(&mut self, slot: usize) -> io::Result<()> {
        self.head_io(0, slot as u32, None)
    }

    pub(super) fn sync_head(&mut self, slot: usize) -> io::Result<()> {
        self.head_io(1, slot as u32, None)
    }

    pub(super) fn resolve_heads(&mut self) -> io::Result<()> {
        let class = self.head_resolution.take();
        let newest = class.as_ref().map_or(ABSENT, |c| c.newest as u32);
        let oldest = class.as_ref().map_or(ABSENT, |c| c.oldest as u32);
        let spare = self.spare_head(self.durable_head.unwrap_or(4) as u32, oldest);
        let slot = fh_resolve_slot(newest, oldest, spare, self.seeded("RestsOnFirstHead"));
        self.head_io(2, slot, class)
    }

    fn head_io(&mut self, mode: u32, target: u32, class: Option<Resolution>) -> io::Result<()> {
        let mut head = self.root;
        let mut slot = target as usize;
        let mut completed = 0;
        let mut reply: io::Result<()> = Ok(());
        loop {
            let op = fh_head_action(
                mode, completed, reply.is_err(), self.head_generation,
                self.head_resolution.is_some(), target,
            );
            reply = match op {
                0 => return Ok(()),
                1 => return reply,
                2 => return Err(io::ErrorKind::StorageFull.into()),
                3 => return self.require_resolved_heads(),
                4 => {
                    self.head_resolution = class;
                    return Err(io::ErrorKind::StorageFull.into());
                }
                5 => {
                    self.head_resolution = class;
                    return reply;
                }
                6 => self.ends().map(|ends| {
                    head.root = self.root.generation;
                    head.ends = ends;
                }),
                7 | 8 => self.send_head(slot, &mut head, op == 8, None),
                12 => {
                    let c = class.as_ref().unwrap();
                    head = self.heads[c.newest].expect("the decoder found a class");
                    self.send_head(slot, &mut head, true, Some(c))
                }
                9 => {
                    (self.head_generation, self.heads[slot]) = (head.generation, Some(head));
                    self.names.barrier(&self.slots)
                }
                10 => {
                    let former = self.durable_head.replace(slot);
                    let spare = self.spare_head(target, ABSENT);
                    slot = fh_head_witness(
                        former.unwrap_or(4) as u32, self.first_head.unwrap_or(4) as u32, spare,
                    ) as usize;
                    self.send_head(slot, &mut head, false, class.as_ref())
                }
                11 => {
                    (self.head_generation, self.heads[slot]) = (head.generation, Some(head));
                    return Ok(());
                }
                _ => unreachable!("unknown head request {op}"),
            };
            completed += 1;
        }
    }

    fn send_head(
        &mut self, slot: usize, head: &mut Slot, synced: bool, class: Option<&Resolution>,
    ) -> io::Result<()> {
        head.generation = fh_head_generation(self.head_generation, 1);
        head.synced = synced;
        head.durable = self.durable_head.map_or(0, |i| self.heads[i].unwrap().generation);
        let layout = class.map_or(&self.layout, |c| &c.layout);
        let bytes = layout_slot_bytes(*head, true, layout);
        self.names.arm();
        self.names.put(&self.slots, fh_head_offset(slot as u32), &bytes)
    }
}
