use crate::session::{ActivePointer, PlaytestSession};
use crate::types::{PlaytestAdapter, PlaytestError};
use exact_game_core::{Game, InputEvent, InputKind, Owner, Player, Pointer, PointerPhase, Tick, ViewId};

pub(crate) fn flick_error(status: u32) -> PlaytestError {
    use PlaytestError::*;
    match status {
        1 => InvalidScale("tick_hz must be finite and > 0".into()),
        2 => InvalidJson("specify either steps or duration_ms, not both".into()),
        3 => InvalidScale("duration_ms must be finite and > 0".into()),
        4 => InvalidJson("specify either to or velocity_px_s, not both".into()),
        5 => InvalidJson("flick requires either to ([x, y]) or velocity_px_s ([vx, vy])".into()),
        6 => NonFiniteInput("flick.velocity_px_s"),
        7 => NonFiniteInput("flick.to"),
        _ => unreachable!(),
    }
}

pub(crate) fn plan(
    kind: u32,
    player: Player,
    view: ViewId,
    from: [f32; 2],
    to: [f32; 2],
    steps: u64,
    hold: u64,
    release: bool,
    size: [u32; 2],
    scale: f32,
    now: Tick,
    limit: u64,
) -> Result<(u64, Vec<InputEvent>), PlaytestError> {
    let [x, y] = from.map(f32::to_bits);
    let [a, b] = to.map(f32::to_bits);
    let mut dst = vec![0; 14];
    loop {
        let status = pt::pt_gesture(
            kind,
            x,
            y,
            a,
            b,
            size[0],
            size[1],
            scale.to_bits(),
            now.0,
            steps,
            hold,
            limit,
            release,
            &mut dst,
        )
        .unwrap();
        use PlaytestError::*;
        return Err(match status {
            0 => {
                return Ok((
                    dst[1],
                    dst[2..]
                        .chunks_exact(6)
                        .take(dst[0] as usize)
                        .map(|r| InputEvent {
                            at: Tick(r[0]),
                            player,
                            kind: InputKind::Pointer(Pointer {
                                position: [r[2] as i32, r[3] as i32],
                                view_size: [r[4] as u32, r[5] as u32],
                                view: view.0,
                                phase: [
                                    PointerPhase::Down,
                                    PointerPhase::Move,
                                    PointerPhase::Up,
                                    PointerPhase::Cancel,
                                ][r[1] as usize],
                                ray: None,
                            }),
                        })
                        .collect(),
                ))
            }
            1 => BudgetExceeded {
                requested: dst[0],
                limit,
            },
            2 => NonFiniteInput("pointer"),
            3 => InvalidScale(format!("scale {scale} must be finite and > 0")),
            4 => InvalidCoordinate(format!(
                "pointer ({}, {}) exceeds i32 1/64-pt range",
                f32::from_bits(dst[0] as u32),
                f32::from_bits(dst[1] as u32)
            )),
            5 => InvalidCoordinate(format!("view_size {size:?} exceeds u32 1/64-pt range")),
            8 => {
                dst.resize(2 + 6 * dst[0] as usize, 0);
                continue;
            }
            _ => unreachable!(),
        });
    }
}

impl<G: Game, A: PlaytestAdapter<G>> PlaytestSession<G, A> {
    fn timed(
        &mut self,
        kind: u32,
        player: Player,
        view: ViewId,
        from: [f32; 2],
        to: [f32; 2],
        steps: u64,
        hold: u64,
        release: bool,
        size: [u32; 2],
        scale: f32,
        id: Option<&str>,
    ) -> Result<(), PlaytestError> {
        let gid = self.authorize_gesture(player, id)?;
        let (commit, events) = plan(
            kind,
            player,
            view,
            from,
            to,
            steps,
            hold,
            release,
            size,
            scale,
            self.tick(),
            self.max_step_budget,
        )?;
        self.admit_events(events)?;
        if commit == 0 {
            self.finish_self_completing_gesture(player, gid);
        } else {
            self.pointer_state(
                player,
                gid,
                view,
                ActivePointer {
                    pos_px: to,
                    view_size_px: size,
                    scale,
                },
                PointerPhase::Down,
            );
        }
        Ok(())
    }
    pub fn flick_leased(
        &mut self,
        p: Player,
        v: ViewId,
        a: [f32; 2],
        b: [f32; 2],
        n: u64,
        r: bool,
        s: [u32; 2],
        z: f32,
        id: Option<&str>,
    ) -> Result<(), PlaytestError> {
        self.timed(4, p, v, a, b, n, 0, r, s, z, id)
    }
    pub fn detent_drag_leased(
        &mut self,
        p: Player,
        v: ViewId,
        a: [f32; 2],
        b: [f32; 2],
        n: u64,
        h: u64,
        r: bool,
        s: [u32; 2],
        z: f32,
        id: Option<&str>,
    ) -> Result<(), PlaytestError> {
        self.timed(5, p, v, a, b, n, h, r, s, z, id)
    }
    pub fn longpress_leased(
        &mut self,
        p: Player,
        v: ViewId,
        a: [f32; 2],
        n: u64,
        r: bool,
        s: [u32; 2],
        z: f32,
        id: Option<&str>,
    ) -> Result<(), PlaytestError> {
        self.timed(6, p, v, a, a, n, 0, r, s, z, id)
    }
    pub fn longpress_owner_leased(
        &mut self,
        p: Player,
        owner: &Owner,
        v: ViewId,
        n: u64,
        r: bool,
        id: Option<&str>,
    ) -> Result<[f32; 2], PlaytestError> {
        self.authorize_gesture(p, id)?;
        let snap = self.snapshot_looks(v)?;
        let a = target(&snap, owner)?;
        self.longpress_leased(p, v, a, n, r, snap.view_size_px, snap.view_scale, id)?;
        Ok(a)
    }
}

pub(crate) fn target(snap: &crate::LookSnapshot, owner: &Owner) -> Result<[f32; 2], PlaytestError> {
    let row = crate::actionability::resolve_owner_actionability(snap, owner);
    match pt::pt_target(
        row.is_some(),
        row.as_ref().is_some_and(|r| r.occluded),
        row.as_ref().is_some_and(|r| r.action_point_px.is_some()),
    )
    .unwrap()
    {
        0 => Ok(row.unwrap().action_point_px.unwrap()),
        1 => Err(PlaytestError::OwnerNotVisible(format!("{owner:?}"))),
        2 => Err(PlaytestError::OwnerOccluded {
            occluders: row.unwrap().occluded_by,
        }),
        _ => Err(PlaytestError::OwnerNotVisible(format!("{owner:?} clipped empty"))),
    }
}
