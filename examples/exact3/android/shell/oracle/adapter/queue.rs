#[derive(Clone)]
struct InputQueue {
    state: [u32; 2],
    pins: [Option<Arc<InputRecord>>; 64],
}
impl Default for InputQueue {
    fn default() -> Self {
        Self {
            state: [0; 2],
            pins: std::array::from_fn(|_| None),
        }
    }
}
struct InputRecord {
    row: ash::AshEvent,
    moves_before: Option<Arc<Moves>>,
}
impl InputQueue {
    fn push(&mut self, input: Input, moves_before: Option<Arc<Moves>>) {
        let count = moves_before.as_ref().map_or(0, |m| m.len);
        let (tag, id, stamp, wall, phase, a, b, c, flag) = match input {
            Input::Pointer(v) => (
                0,
                v.id,
                v.at_ns,
                0,
                v.phase as u32,
                v.x_px.to_bits(),
                v.y_px.to_bits(),
                v.density.to_bits(),
                v.primary as u32,
            ),
            Input::Key(v) => (
                1,
                v.device,
                v.at_ns,
                0,
                v.phase as u32,
                v.code as u32,
                v.scan_code as u32,
                v.repeat_count as u32,
                0,
            ),
            Input::PadButton(v) => (
                2,
                v.device,
                v.at_ns,
                0,
                0,
                v.button.into(),
                0,
                0,
                v.down as u32,
            ),
            Input::PadAxis(v) => (
                3,
                v.device,
                v.at_ns,
                0,
                0,
                v.axis.into(),
                v.value.to_bits(),
                0,
                0,
            ),
            Input::PadRemoved { device, at_ns } => (4, device, at_ns, 0, 0, 0, 0, 0, 0),
            Input::Cancel { at_ns } => (5, 0, at_ns, 0, 0, 0, 0, 0, 0),
            Input::Focus {
                focused,
                at_ns,
                wall_ns,
            } => (6, 0, at_ns, wall_ns, 0, 0, 0, 0, focused as u32),
        };
        let mut row = ash::AshEvent::default();
        let slot = ash::ash_packet(
            &mut self.state,
            count.try_into().unwrap(),
            &mut row,
            tag,
            id,
            stamp,
            wall,
            phase,
            a,
            b,
            c,
            flag,
        )
        .unwrap();
        assert_ne!(slot, 64);
        self.pins[slot as usize] = Some(Arc::new(InputRecord { row, moves_before }));
    }
    fn records(&self) -> impl Iterator<Item = &InputRecord> + '_ {
        (0..self.state[0]).map(|i| {
            let index = ash::ash_record(&self.state, i).unwrap() as usize;
            self.pins[index].as_deref().unwrap()
        })
    }
    fn newest_first(&self) -> impl Iterator<Item = Input> + '_ {
        self.records().flat_map(|r| {
            std::iter::once(r.input()).chain(r.moves_before.iter().flat_map(|m| m.newest_first()))
        })
    }
}

impl InputRecord {
    fn input(&self) -> Input {
        let r = self.row;
        let device = r.id;
        let at_ns = r.at_ns;
        let phase = || [Phase::Down, Phase::Move, Phase::Up, Phase::Cancel][r.phase as usize];
        match r.tag {
            0 => Input::Pointer(PointerSample {
                id: r.id,
                phase: phase(),
                at_ns,
                x_px: f32::from_bits(r.a),
                y_px: f32::from_bits(r.b),
                density: f32::from_bits(r.c),
                primary: r.flag != 0,
            }),
            1 => Input::Key(KeySample {
                device,
                code: r.a as i32,
                scan_code: r.b as i32,
                phase: phase(),
                at_ns,
                repeat_count: r.c as i32,
            }),
            2 => Input::PadButton(PadButtonSample {
                device,
                button: r.a as u8,
                down: r.flag != 0,
                at_ns,
            }),
            3 => Input::PadAxis(PadAxisSample {
                device,
                axis: r.a as u8,
                value: f32::from_bits(r.b),
                at_ns,
            }),
            4 => Input::PadRemoved { device, at_ns },
            5 => Input::Cancel { at_ns },
            6 => Input::Focus {
                focused: r.flag != 0,
                at_ns,
                wall_ns: r.wall_ns,
            },
            _ => unreachable!(),
        }
    }
}
