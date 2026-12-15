impl PackKey for ScopeKey {
    fn pack(self) -> u64 {
        k::rc_scope_pack(true, self.0.is_some(), self.0.map_or(0, |v| v.0)).unwrap()
    }
    fn unpack(raw: u64) -> Self {
        let address = k::rc_scope_unpack(true, raw).unwrap();
        Self((address >> 32 != 0).then_some(ViewId(address as u32)))
    }
}
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct ViewKey(pub ViewId);
impl PackKey for ViewKey {
    fn pack(self) -> u64 {
        k::rc_scope_pack(false, true, self.0 .0).unwrap()
    }
    fn unpack(raw: u64) -> Self {
        Self(ViewId(k::rc_scope_unpack(false, raw).unwrap() as u32))
    }
}
impl Range {
    fn copy_between(&mut self, dst: usize, start: u32, count: u32) -> u64 {
        let loan = k::rc_pose_copy(dst.try_into().unwrap(), start, count).unwrap();
        assert_ne!(loan, u64::MAX);
        let (a, b) = self.generations.split_at_mut(1);
        let (to, from) = if loan >> 63 == 1 {
            (&mut a[0], &b[0])
        } else {
            (&mut b[0], &a[0])
        };
        let lo = (loan >> 32) as u32 & 0x7fff_ffff;
        to.set_slice(lo, from.bytes(lo, loan as u32))
    }
}
impl Poses {
    pub fn write(&mut self, slot: u32, pose: &Pose, breaks: bool) -> u64 {
        match k::rc_pose_route(slot, false).unwrap() {
            0 => self.entities.write(slot, pose, breaks),
            1 => self.instances.write(slot, pose, breaks),
            _ => unreachable!(),
        }
    }
    pub fn latest(&self, slot: u32) -> Pose {
        match k::rc_pose_route(slot, true).unwrap() {
            0 => self.entities.latest(slot),
            2 if self.instances.data.fresh.contains(slot) => {
                self.instances.data.resolve(slot, false, false, true)
            }
            2 => self.instances.data.latest(slot),
            _ => unreachable!(),
        }
    }
    pub fn pair(&self, slot: u32) -> (Pose, Pose) {
        match k::rc_pose_route(slot, false).unwrap() {
            0 => self.entities.pair(slot),
            1 => self.instances.data.pair(slot),
            _ => unreachable!(),
        }
    }
}
