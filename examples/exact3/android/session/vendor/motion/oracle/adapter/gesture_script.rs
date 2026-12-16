// DECLARATIONS
use laser_motion as k;
fn pack(tag: u64, s: PointerSample, h: &[u64]) -> Vec<u64> {
    let mut r = vec![
        tag,
        s.pointer_id as u64,
        s.phase as u64,
        s.x.to_bits(),
        s.y.to_bits(),
        s.time_s.to_bits(),
        s.edge.leading.to_bits(),
        s.edge.trailing.to_bits(),
        h.len() as u64,
    ];
    r.extend(h);
    r
}
fn sample(r: &[u64]) -> PointerSample {
    use PointerPhase::*;
    let s = k::motion_script_sample(r).unwrap();
    PointerSample {
        pointer_id: s.pointer_id,
        phase: [Down, Move, Up, Cancel, LostCapture][s.phase as usize],
        x: s.x,
        y: s.y,
        time_s: s.time_s,
        edge: s.edge.into(),
    }
}
impl GestureScript {
    /// Create an empty script.
    pub fn new() -> Self {
        Self {
            words: vec![0; k::motion_gesture_script_new().unwrap() as usize],
        }
    }
    fn append(mut self, kind: u32, r: &[u64]) -> Self {
        let start = self.words.len();
        let end = k::motion_script_reserve(start as u32, kind, r).unwrap();
        assert_ne!(end, u32::MAX, "script exceeds the K address space");
        self.words.resize(end as usize, 0);
        let dst = &mut self.words[start..];
        let write = [
            k::motion_gesture_script_push,
            k::motion_gesture_script_down_at_edge,
            k::motion_gesture_script_drag,
            k::motion_gesture_script_two_finger,
        ][kind as usize];
        let n = write(r, dst).unwrap();
        assert_eq!(n as usize, dst.len());
        self
    }
    /// Append one action.
    pub fn push(self, action: ScriptAction) -> Self {
        let r = match action {
            ScriptAction::Down {
                sample: s,
                hit_chain,
            } => pack(0, s, &hit_chain),
            ScriptAction::Sample(s) => pack(1, s, &[]),
            ScriptAction::Advance(t) => vec![2, t.to_bits()],
            ScriptAction::DetachNode(node) => vec![3, node],
            ScriptAction::SetNodeEnabled { node, enabled } => vec![4, node, enabled as u64],
            ScriptAction::InterruptAll(t) => vec![5, t.to_bits()],
        };
        self.append(0, &r)
    }
    /// Append a contact with explicit distances from the screen edges.
    pub fn down_at_edge(self, id: u32, h: &[u64], p: [f64; 2], t: f64, e: EdgeDistances) -> Self {
        let mut r = vec![
            id as u64,
            p[0].to_bits(),
            p[1].to_bits(),
            t.to_bits(),
            e.leading.to_bits(),
            e.trailing.to_bits(),
        ];
        r.extend(h);
        self.append(1, &r)
    }
    /// Append a linear drag.
    pub fn drag(
        self,
        id: u32,
        h: &[u64],
        p: [f64; 2],
        q: [f64; 2],
        t0: f64,
        t1: f64,
        steps: usize,
        release: bool,
    ) -> Self {
        let mut r = vec![
            id as u64,
            p[0].to_bits(),
            p[1].to_bits(),
            q[0].to_bits(),
            q[1].to_bits(),
            t0.to_bits(),
            t1.to_bits(),
            steps as u64,
            release as u64,
        ];
        r.extend(h);
        self.append(2, &r)
    }
    /// Append a pinch and rotation.
    pub fn two_finger(
        self,
        p0: u32,
        p1: u32,
        h: &[u64],
        c: [f64; 2],
        r0: f64,
        r1: f64,
        a0: f64,
        a1: f64,
        t0: f64,
        t1: f64,
        steps: usize,
        release: bool,
    ) -> Self {
        let mut r = vec![
            p0 as u64,
            p1 as u64,
            c[0].to_bits(),
            c[1].to_bits(),
            r0.to_bits(),
            r1.to_bits(),
            a0.to_bits(),
            a1.to_bits(),
            t0.to_bits(),
            t1.to_bits(),
            steps as u64,
            release as u64,
        ];
        r.extend(h);
        self.append(3, &r)
    }
    fn execute<T>(
        &self,
        next: impl Fn(&[u64], u32, bool) -> Result<u64, k::LaserError>,
        mut call: impl FnMut(u32, &[u64]) -> Result<Vec<T>, GestureError>,
    ) -> Result<Vec<T>, GestureError> {
        let mut events = Vec::new();
        let mut cursor = 0;
        let mut failed = None;
        loop {
            let req = next(&self.words, cursor, failed.is_some()).unwrap();
            let op = req as u32;
            if op == 0 {
                return Ok(events);
            }
            if op == u32::MAX {
                return Err(failed.expect("malformed script"));
            }
            let end = (req >> 32) as u32;
            match call(op, &self.words[cursor as usize..end as usize]) {
                Ok(batch) => events.extend(batch),
                Err(e) => failed = Some(e),
            }
            cursor = end;
        }
    }
    /// Execute arena requests in order.
    pub fn run_arena(&self, arena: &mut GestureArena) -> Result<Vec<GestureEvent>, GestureError> {
        self.execute(k::motion_gesture_script_run_arena, |op, r| match op {
            1 => arena.step_down(sample(r), &r[9..]),
            2 => arena.step(sample(r)),
            3 => arena.advance(f64::from_bits(r[1])),
            4 => Ok(arena.detach_node(r[1])),
            5 => Ok(arena.set_node_enabled(r[1], r[2] != 0)),
            6 => arena.interrupt_all(f64::from_bits(r[1])),
            _ => unreachable!(),
        })
    }
    /// Execute runtime requests in order.
    pub fn run_runtime(
        &self,
        runtime: &mut GestureRuntime,
        engine: &mut Engine,
    ) -> Result<Vec<GestureProgramEvent>, GestureError> {
        self.execute(k::motion_gesture_script_run_runtime, |op, r| match op {
            1 => runtime.step_down(sample(r), &r[9..], engine),
            2 => runtime.step(sample(r), engine),
            3 => runtime.advance(f64::from_bits(r[1]), engine),
            4 => Ok(runtime.detach_node(r[1], engine)),
            7 => Ok(runtime.cancel_node(r[1], engine)),
            8 => {
                runtime.arena_mut().set_node_enabled(r[1], true);
                Ok(Vec::new())
            }
            9 => {
                runtime.arena_mut().interrupt_all(f64::from_bits(r[1]))?;
                Ok(Vec::new())
            }
            _ => unreachable!(),
        })
    }
}
