"""Generate the session adapter's window.rs from the unmodified source with
asserted replacements: K owns the state, queues, members and each seek's plan.
Arguments as make.py's: the unmodified src directory, then where to write."""
import sys
from pathlib import Path
src=(Path(sys.argv[1]) / "window.rs").read_text()
OUT=Path(sys.argv[2] if len(sys.argv) > 2 else sys.argv[1]) / "window.rs"
def rep(old,new):
    global src
    assert src.count(old)==1, old
    src=src.replace(old,new)
rep("""//! range differences, retaining the identities of their intersection.
""","""//! range differences, retaining the identities of their intersection.
//! Adapter: the window's state, request queues, members and each seek's plan
//! are K's (session/window.lsrk); Rust keeps their words and makes the nodes.
""")
a=src.index("#[derive(Default, Clone)]\nstruct RequestQueue {")
b=src.index("impl CoreSession {\n    pub fn window(")
src=src[:a]+'''fn pack(id: SlotId) -> u64 {
    id.bits() + 1
}
fn unpack(word: u64) -> Option<SlotId> {
    let bits = word.checked_sub(1)?;
    Some(SlotId {
        slot: bits as u32,
        generation: (bits >> 32) as u32,
    })
}
fn status(code: u32) -> Result<(), CoreFault> {
    match code {
        0 => Ok(()),
        10 => Err(CoreFault::OutOfBounds),
        11 => Err(CoreFault::AllocationRefused),
        12 => Err(CoreFault::ResourceExhausted),
        17 => Err(CoreFault::StaleSlot),
        _ => panic!("K window status {code}"),
    }
}
/// K's window state, each request kind's ring and the members' ring.
#[derive(Clone)]
pub struct Window {
    k: [u64; 10],
    rings: [Vec<u64>; 3],
    members: Vec<u64>,
}
impl Window {
    fn new(len: u32) -> Self {
        let mut k = [0; 10];
        status(core_k::core_window_new(&mut k, len).unwrap()).unwrap();
        Self {
            k,
            rings: Default::default(),
            members: alloc::vec![0; core_k::core_window_member_words(0).unwrap() as usize],
        }
    }
    pub fn visible(&self) -> Range<u32> {
        let word = |w| core_k::core_window_word(&self.k, w).unwrap() as u32;
        word(1)..word(2)
    }
    pub fn member(&self, index: u32) -> Option<SlotId> {
        unpack(core_k::core_window_member(&self.k, &self.members, index).unwrap())
    }
    pub fn queued(&self, kind: WindowRequest, offset: u64) -> Option<Range<u32>> {
        let mut res = [0u64; 2];
        let ring = &self.rings[kind as usize];
        core_k::core_window_queued(&self.k, ring, kind as u32, offset, &mut res)
            .unwrap()
            .then(|| res[0] as u32..res[1] as u32)
    }
    pub fn version(&self) -> u64 {
        core_k::core_window_word(&self.k, 3).unwrap()
    }
    pub fn pending(&self, kind: WindowRequest) -> Option<Range<u32>> {
        self.queued(kind, 0)
    }
    fn push(&mut self, kind: WindowRequest, range: Range<u32>) -> Result<(), CoreFault> {
        loop {
            let ring = &mut self.rings[kind as usize];
            let code = core_k::core_window_queue(&mut self.k, ring, kind as u32, range.start, range.end).unwrap();
            if code != 11 {
                return status(code);
            }
            // A full ring: grow it (two words a request) and ask again.
            let mut grown = Vec::new();
            grown.try_reserve_exact(ring.len().max(2) * 2)?;
            grown.resize(ring.len().max(2) * 2, 0);
            status(core_k::core_window_queue_grow(&self.k, kind as u32, ring, &mut grown).unwrap())?;
            *ring = grown;
        }
    }
}
'''+src[b:]
rep("""            s.keyed.windows.put(
                root.bits(),
                Window {
                    len,
                    visible: 0..0,
                    version: 0,
                    pending: Default::default(),
                    members: Default::default(),
                },
            );""","""            s.keyed.windows.put(root.bits(), Window::new(len));""")
rep("""            let window = s.edit_window(root)?;
            if range.start > range.end || range.end > window.len {
                return Err(CoreFault::OutOfBounds);
            }
            window.pending[kind as usize].push(range)""","""            s.edit_window(root)?.push(kind, range)""")
rep("""fn difference(a: Range<u32>, b: &Range<u32>) -> impl Iterator<Item = u32> {
    (a.start..a.end.min(b.start)).chain(a.start.max(b.end)..a.end)
}""","""fn difference(a: Range<u32>, b: &Range<u32>) -> impl Iterator<Item = u32> {
    let mut res = [0u64; 4];
    status(core_k::core_window_difference(a.start, a.end, b.start, b.end, &mut res).unwrap()).unwrap();
    (res[0] as u32..res[1] as u32).chain(res[2] as u32..res[3] as u32)
}""")
rep("""        let w = self.turn.session.edit_window(root)?;
        let Some(next) = w.pending[kind as usize].pop() else {
            return Ok(());
        };
        let previous = w.visible();
        if next == previous {
            return Ok(());
        }
        let version = w
            .version
            .checked_add(1)
            .ok_or(CoreFault::ResourceExhausted)?;
        let first = previous.start.max(next.start);
        let anchor = if first < previous.end.min(next.end) {
            w.member(first).ok_or(CoreFault::StaleSlot)?
        } else {
            WINDOW_END
        };""","""        let w = self.turn.session.edit_window(root)?;
        let mut taken = [0u64; 2];
        let ring = &w.rings[kind as usize];
        if !core_k::core_window_take(&mut w.k, ring, kind as u32, &mut taken).unwrap() {
            return Ok(());
        }
        let next = taken[0] as u32..taken[1] as u32;
        let previous = w.visible();
        let mut plan = [0u64; 3];
        let first = match core_k::core_window_plan(&w.k, &w.members, next.start, next.end, &mut plan).unwrap() {
            1 => return Ok(()),
            code => {
                status(code)?;
                plan[0] as u32
            }
        };
        let version = plan[2];
        let anchor = unpack(plan[1]).unwrap_or(WINDOW_END);""")
rep("""            let w = s.edit_window(root)?;
            let id = w.member(index).ok_or(CoreFault::StaleSlot)?;
            w.members.remove(index.into());""","""            let w = s.edit_window(root)?;
            let id = unpack(core_k::core_window_depart(&w.k, &mut w.members, index).unwrap())
                .ok_or(CoreFault::StaleSlot)?;""")
rep("""        for index in difference(next.clone(), &previous) {""","""        // The members' ring covers the next range before any arrives.
        let w = self.turn.session.edit_window(root)?;
        let words = core_k::core_window_member_words(next.len() as u32).unwrap() as usize;
        if w.members.len() < words {
            let mut grown = Vec::new();
            grown.try_reserve_exact(words)?;
            grown.resize(words, 0);
            status(core_k::core_window_members_grow(&w.k, &w.members, &mut grown).unwrap())?;
            w.members = grown;
        }
        for index in difference(next.clone(), &previous) {""")
rep("""            self.turn
                .session
                .edit_window(root)?
                .members
                .put(index.into(), id);""","""            let w = self.turn.session.edit_window(root)?;
            status(core_k::core_window_arrive(&mut w.members, index, pack(id)).unwrap())?;""")
rep("""        let w = self.turn.session.edit_window(root)?;
        w.visible = next;
        w.version = version;
        Ok(())""","""        let w = self.turn.session.edit_window(root)?;
        status(core_k::core_window_settle(&mut w.k, next.start, next.end, version).unwrap())""")
rep("use crate::{\n    directory::Directory,\n","use crate::{\n")
OUT.write_text(src)
import subprocess
OUT.write_text(subprocess.run(["rustfmt","--edition","2021","--emit","stdout"],input=OUT.read_text(),capture_output=True,text=True,check=True).stdout)
print("ok")
