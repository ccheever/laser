fn scheduled(
    &mut self,
    kind: u32,
    player: Player,
    id: Option<&str>,
    names: &[String],
    points: &[(ViewId, ActivePointer)],
    value: [f32; 2],
    hold: u64,
    mut payload: Option<Vec<u8>>,
) -> Result<(), PlaytestError> {
    let overflow = || PlaytestError::InputRefused("input batch exceeds K slice capacity".into());
    let pointers = u32::try_from(points.len()).map_err(|_| overflow())?;
    let actions = u32::try_from(names.len()).map_err(|_| overflow())?;
    let mut d = vec![0; 10];
    loop {
        match pt::pt_schedule(
            kind,
            player.0.into(),
            self.tick().0,
            hold,
            self.max_step_budget,
            value[0].to_bits(),
            value[1].to_bits(),
            pointers,
            actions,
            &mut d,
        )
        .unwrap()
        {
            0 => break,
            1 => {
                return Err(PlaytestError::BudgetExceeded {
                    requested: hold,
                    limit: self.max_step_budget,
                })
            }
            2 => return Err(PlaytestError::NonFiniteInput("axis")),
            8 => d.resize(usize::try_from(2 + 4 * d[0]).map_err(|_| overflow())?, 0),
            10 => return Err(overflow()),
            _ => unreachable!(),
        }
    }
    let count = usize::try_from(d[0]).map_err(|_| overflow())?;
    let mut events = Vec::with_capacity(count);
    for row in d[2..].chunks_exact(4).take(count) {
        let i = row[2] as usize;
        let kind = match row[0] {
            0 => InputKind::Pressed(names[i].clone()),
            1 => InputKind::Released(names[i].clone()),
            3 => {
                let (view, ap) = points[i];
                InputKind::Pointer(make_pointer(
                    view,
                    PointerPhase::Cancel,
                    ap.pos_px[0],
                    ap.pos_px[1],
                    ap.view_size_px,
                    ap.scale,
                )?)
            }
            5 => InputKind::Axis(names[i].clone(), value),
            6 => InputKind::Message(Inbound {
                topic: names[i].clone(),
                payload: payload.take().unwrap(),
            }),
            7 => InputKind::Arguments(payload.take().unwrap()),
            _ => unreachable!(),
        };
        events.push(InputEvent {
            at: Tick(row[1]),
            player: Player(row[3] as u8),
            kind,
        });
    }
    let result = self.admit_events(events);
    match pt::pt_commit(d[1] as u32, result.is_ok()).unwrap() {
        9 => return result,
        8 => (),
        op if op & 16 != 0 => self.commit_input(op & 15, player, id, names[0].as_bytes()),
        op => self.commit_input(op, player, id, &[]),
    }
    Ok(())
}
