use crate::k;

type KeyContact = u64;
type KeyLookup = for<'a> fn(
    &'a mut HashMap<i32, Vec<KeyContact>>,
    i32,
    &mut usize,
) -> Option<&'a mut Vec<KeyContact>>;
type TailMove = fn(&[AndroidEvent], [f32; 2], [f32; 2], bool, &mut usize) -> Option<usize>;

#[cfg(test)]
fn lookup_key<'a>(
    keys: &'a mut HashMap<i32, Vec<KeyContact>>,
    key: i32,
    visits: &mut usize,
) -> Option<&'a mut Vec<KeyContact>> {
    *visits += 1;
    keys.get_mut(&key)
}

#[cfg(test)]
fn replaced_moves(
    pending: &[AndroidEvent],
    anchor: [f32; 2],
    points: [f32; 2],
    full: bool,
    visits: &mut usize,
) -> Option<usize> {
    let mut tail = [k::GaEvent::default(); 2];
    let last = &pending[pending.len().saturating_sub(2)..];
    for (row, event) in tail.iter_mut().zip(last) {
        if let AndroidEvent::Pointer {
            phase: PointerPhase::Move,
            points,
            ..
        } = event
        {
            row.tag = 1;
            [row.x, row.y] = *points;
        }
    }
    let mut n = 0;
    let drop = k::ga_tail(
        &mut tail,
        last.len() as u32,
        anchor[0],
        anchor[1],
        points[0],
        points[1],
        full,
        &mut n,
    )
    .unwrap();
    *visits += n as usize;
    (drop != 3).then_some(drop as usize)
}

pub(crate) fn event(e: &k::GaEvent) -> AndroidEvent {
    let at = HostTime(e.time);
    let device = e.device;
    let down = e.value != 0;
    match e.tag {
        0..=3 => AndroidEvent::Pointer {
            at,
            phase: [
                PointerPhase::Down,
                PointerPhase::Move,
                PointerPhase::Up,
                PointerPhase::Cancel,
            ][e.tag as usize],
            points: [e.x, e.y],
        },
        4 => AndroidEvent::Key {
            at,
            code: crate::KEY_TABLE[e.index as usize].1,
            down,
        },
        5 => AndroidEvent::PadButton {
            at,
            device,
            button: GamepadButton::ALL[e.index as usize],
            down,
        },
        6 => AndroidEvent::PadAxis {
            at,
            device,
            axis: GamepadAxis::ALL[e.index as usize],
            value: f32::from_bits(e.value),
        },
        7 => AndroidEvent::PadRemoved { at, device },
        8 => AndroidEvent::Focus {
            at,
            wall: WallTime(e.wall),
            focused: down,
        },
        _ => unreachable!(),
    }
}

impl k::GaInput {
    fn len(&self) -> usize {
        self.n as usize
    }
}

#[derive(Clone, Debug)]
pub struct AndroidInputAdapter {
    pending: k::GaInput,
    queue: [k::GaEvent; 65],
    pads: [u64; 130],
    heads: [u32; 53],
    contacts: Vec<k::GaContact>,
    #[cfg(test)]
    keys: HashMap<i32, Vec<KeyContact>>,
    pub dropped_downs: u64,
    visits: usize,
}

impl AndroidInputAdapter {
    pub fn new(density: f32) -> Self {
        Self {
            pending: k::ga_input(density).unwrap(),
            queue: [Default::default(); 65],
            pads: [0; 130],
            heads: [0; 53],
            contacts: Vec::new(),
            #[cfg(test)]
            keys: HashMap::new(),
            dropped_downs: 0,
            visits: 0,
        }
    }
    pub fn set_density(&mut self, density: f32) {
        self.pending.density = k::ga_density(self.pending.density, density).unwrap()
    }
    pub fn active_pointer_id(&self) -> Option<i32> {
        (self.pending.active >= 0).then_some(self.pending.active)
    }
    pub fn active_holds(&self) -> usize {
        k::ga_holds(&self.pending).unwrap() as usize
    }
    pub fn derived_focused(&self) -> bool {
        k::ga_derived(&self.pending).unwrap()
    }
    fn focus(&mut self, op: u32, on: bool, time: u64, wall: u64) {
        if k::ga_focus(
            &mut self.pending,
            &mut self.queue,
            &mut self.pads,
            op,
            on,
            time,
            wall,
        )
        .unwrap()
        {
            k::ga_clear(&mut self.heads).unwrap();
            #[cfg(test)]
            self.keys.clear();
        }
    }
    pub fn forget_world_focus(&mut self) {
        self.focus(3, false, 0, 0)
    }
    pub fn set_resumed(&mut self, resumed: bool, at: HostTime, wall: WallTime) {
        self.focus(1, resumed, at.0, wall.0)
    }
    pub fn set_window_focused(&mut self, focused: bool, at: HostTime, wall: WallTime) {
        self.focus(2, focused, at.0, wall.0)
    }
    pub fn has_pending(&self) -> bool {
        self.pending.n != 0
    }
    pub fn waiting(&self) -> usize {
        self.pending.len() + self.pending.waiting as usize
    }
    fn events(&self) -> Vec<AndroidEvent> {
        self.queue[..self.pending.len()].iter().map(event).collect()
    }
    pub(crate) fn batch(
        &mut self,
        carrier: &mut k::GaCarrier,
        index: &mut k::GaDispatch,
        pressure: &mut k::GaPressure,
        rows: &mut [k::GaNotice],
        kind: u32,
        value: i32,
        wall: u64,
    ) -> u32 {
        k::ga_batch(
            carrier, index, pressure, &mut self.pending, &mut self.queue,
            &mut self.pads, rows, kind, value, wall,
        ).unwrap()
    }
    pub fn drain(&mut self) -> Vec<AndroidEvent> {
        let result = self.events();
        self.focus(4, false, 0, 0);
        result
    }
    fn key(
        &mut self,
        code: i32,
        device: i32,
        scan: i32,
        down: bool,
        at: u64,
        _lookup: Option<KeyLookup>,
    ) {
        #[cfg(test)]
        if let Some(lookup) = _lookup {
            return self.injected_key(code, device, scan, down, at, lookup);
        }
        let Some(key) = k::ga_key(code).unwrap().checked_sub(1) else {
            return;
        };
        self.pending.drops = self.dropped_downs;
        loop {
            let requested = k::ga_contact(
                &mut self.pending,
                &mut self.queue,
                &mut self.heads,
                &mut self.contacts,
                key,
                device,
                scan,
                down,
                at,
            )
            .unwrap();
            if requested == 0 {
                break;
            }
            assert!(requested as usize > self.contacts.len());
            self.contacts.resize(requested as usize, Default::default());
        }
        self.visits += self.pending.touches as usize;
        self.dropped_downs = self.pending.drops;
    }
    // The negative control in input_tests.rs supplies a concrete Rust map visitor.
    #[cfg(test)]
    fn injected_key(
        &mut self,
        code: i32,
        device: i32,
        scan: i32,
        down: bool,
        at: u64,
        lookup: KeyLookup,
    ) {
        let Some(key) = k::ga_key(code).unwrap().checked_sub(1) else {
            return;
        };
        let contact = ((device as u64) << 32) | u64::from(scan as u32);
        let mut held = lookup(&mut self.keys, code, &mut self.visits);
        self.pending.drops = self.dropped_downs;
        let action = k::ga_key_event(
            &mut self.pending,
            &mut self.queue,
            held.as_deref_mut().map_or(&mut [][..], Vec::as_mut_slice),
            key,
            contact,
            down,
            at,
        )
        .unwrap();
        self.visits += self.pending.touches as usize;
        self.dropped_downs = self.pending.drops;
        match action {
            0 => {}
            1 => match held {
                Some(list) => list.push(contact),
                None => {
                    self.keys.insert(code, vec![contact]);
                }
            },
            2 => {
                held.unwrap().pop();
            }
            3 => {
                self.keys.remove(&code);
            }
            _ => unreachable!(),
        }
    }
    pub fn on_key_event(&mut self, keycode: i32, action: AndroidKeyAction, timestamp_ns: u64) {
        self.key(
            keycode,
            i32::MIN,
            0,
            action == AndroidKeyAction::Down,
            timestamp_ns,
            None,
        )
    }
    fn touch(
        &mut self,
        history: &[k::GaSample],
        current: &[k::GaSample],
        action: u32,
        index: usize,
        time: u64,
        replacement: u32,
    ) {
        self.pending.drops = self.dropped_downs;
        k::ga_touch(
            &mut self.pending,
            &mut self.queue,
            history,
            current,
            history.len().try_into().unwrap(),
            current.len().try_into().unwrap(),
            action,
            index as u64,
            time,
            replacement,
        )
        .unwrap();
        self.visits += self.pending.touches as usize;
        self.dropped_downs = self.pending.drops;
    }
    pub fn on_touch_batch(&mut self, batch: &AndroidTouchBatch) {
        let (action, index) = match batch.action {
            AndroidMotionAction::Down => (0, 0),
            AndroidMotionAction::Move => (1, 0),
            AndroidMotionAction::Up => (2, 0),
            AndroidMotionAction::Cancel => (3, 0),
            AndroidMotionAction::PointerDown { action_index } => (4, action_index),
            AndroidMotionAction::PointerUp { action_index } => (5, action_index),
        };
        let row = |s: &AndroidMotionSample| k::GaSample {
            time: s.timestamp_ns,
            id: s.pointer_id,
            x: s.x_px,
            y: s.y_px,
        };
        self.touch(
            &batch.history.iter().map(row).collect::<Vec<_>>(),
            &batch.current.iter().map(row).collect::<Vec<_>>(),
            action,
            index,
            batch.timestamp_ns,
            4,
        )
    }
    pub fn on_shell_input(&mut self, input: ShellInput) {
        self.shell(input, None, None)
    }
    #[cfg(test)]
    fn on_shell_input_with(&mut self, input: ShellInput, tail: TailMove, lookup: KeyLookup) {
        self.shell(input, Some(tail), Some(lookup))
    }
    fn shell(&mut self, input: ShellInput, tail: Option<TailMove>, lookup: Option<KeyLookup>) {
        match input {
            ShellInput::Key(s) => self.key(
                s.code,
                s.device,
                s.scan_code,
                s.phase == Phase::Down,
                s.at_ns,
                lookup,
            ),
            ShellInput::Focus {
                focused,
                at_ns,
                wall_ns,
            } => self.focus(0, focused, at_ns, wall_ns),
            ShellInput::Cancel { at_ns } => self.touch(&[], &[], 3, 0, at_ns, 4),
            ShellInput::Pointer(s) => {
                self.set_density(s.density);
                let action = match s.phase {
                    Phase::Down if s.primary => 0,
                    Phase::Down => 4,
                    Phase::Up => 5,
                    Phase::Cancel => 6,
                    Phase::Move => 1,
                };
                let mut replacement = 4;
                // Private injected test callbacks need the public enum representation.
                if let Some(tail) =
                    tail.filter(|_| action == 1 && self.active_pointer_id() == Some(s.id))
                {
                    let d = self.pending.density;
                    replacement = tail(
                        &self.events(),
                        [self.pending.ox, self.pending.oy],
                        [s.x_px / d, s.y_px / d],
                        self.pending.len() + self.active_holds() >= MAX_INPUTS,
                        &mut self.visits,
                    )
                    .unwrap_or(3) as u32;
                }
                self.touch(
                    &[],
                    &[k::GaSample {
                        time: s.at_ns,
                        id: s.id,
                        x: s.x_px,
                        y: s.y_px,
                    }],
                    action,
                    0,
                    s.at_ns,
                    replacement,
                )
            }
            ShellInput::PadButton(s) => k::ga_pad_event(
                &mut self.pending,
                &mut self.queue,
                &mut self.pads,
                0,
                s.device,
                s.button.into(),
                s.down as u32,
                s.at_ns,
            )
            .unwrap(),
            ShellInput::PadAxis(s) => k::ga_pad_event(
                &mut self.pending,
                &mut self.queue,
                &mut self.pads,
                1,
                s.device,
                s.axis.into(),
                s.value.to_bits(),
                s.at_ns,
            )
            .unwrap(),
            ShellInput::PadRemoved { device, at_ns } => k::ga_pad_event(
                &mut self.pending,
                &mut self.queue,
                &mut self.pads,
                2,
                device,
                0,
                0,
                at_ns,
            )
            .unwrap(),
        }
    }
}
