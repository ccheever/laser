use crate::session::{ActivePointer, PlaytestSession};
use crate::types::{PlaytestAdapter, PlaytestError};
use exact_game_core::{
    Game, InputEvent, InputKind, Owner, Player, Pointer, PointerPhase, Tick, ViewId,
};

pub(crate) fn flick_error(status: u32) -> PlaytestError {
    use PlaytestError::*;
    let mut dst = [0; 96];
    let mut detail = || {
        let n = pt::pt_flick_detail(status, &mut dst).unwrap();
        String::from_utf8(dst[..n as usize].to_vec()).unwrap()
    };
    match status {
        1 | 3 => InvalidScale(detail()),
        2 | 4 | 5 => InvalidJson(detail()),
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
                        .take(usize::try_from(dst[0]).expect("capacity overflow"))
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
                dst.resize(
                    usize::try_from(2 + 6 * dst[0]).expect("capacity overflow"),
                    0,
                );
                continue;
            }
            10 => {
                let cap = steps.saturating_add(if kind == 5 { 2 } else { 1 });
                if cap > (isize::MAX as u64) / std::mem::size_of::<InputEvent>() as u64 {
                    panic!("capacity overflow");
                }
                InputRefused("gesture exceeds K slice capacity".into())
            }
            _ => unreachable!(),
        });
    }
}

impl<G: Game, A: PlaytestAdapter<G>> PlaytestSession<G, A> {
    pub(crate) fn timed(
        &mut self,
        kind: u32,
        player: Player,
        view: ViewId,
        mut from: [f32; 2],
        mut to: [f32; 2],
        steps: u64,
        hold: u64,
        release: bool,
        mut size: [u32; 2],
        mut scale: f32,
        id: Option<&str>,
        owner: Option<&Owner>,
        lookup: u32,
    ) -> Result<[f32; 2], PlaytestError> {
        let mut previous = 0;
        let mut reply = Ok(());
        let mut commit = 0;
        let mut snap = None;
        let mut events = vec![];
        loop {
            previous = pt::pt_timed(previous, lookup, reply.is_ok(), commit).unwrap();
            reply = match previous {
                0 => return Ok(to),
                1 | 5 => self.authorize_gesture(player, id).map(|_| ()),
                2 => pt::pt_budget(steps, self.max_step_budget)
                    .unwrap()
                    .then_some(())
                    .ok_or(PlaytestError::BudgetExceeded {
                        requested: steps,
                        limit: self.max_step_budget,
                    }),
                3 => self.snapshot_looks(view).map(|s| snap = Some(s)),
                4 => {
                    let s = snap.as_ref().unwrap();
                    target(s, owner.unwrap()).map(|point| {
                        from = point;
                        to = point;
                        size = s.view_size_px;
                        scale = s.view_scale;
                    })
                }
                6 => plan(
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
                )
                .map(|pair| (commit, events) = pair),
                7 => self.admit_events(std::mem::take(&mut events)),
                8 => Ok(self.finish_self_completing_gesture(player, id)),
                9 => Ok(self.pointer_state(
                    player,
                    id,
                    view,
                    ActivePointer {
                        pos_px: to,
                        view_size_px: size,
                        scale,
                    },
                    PointerPhase::Down,
                )),
                10 => return Err(reply.unwrap_err()),
                _ => unreachable!(),
            };
        }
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
        self.timed(4, p, v, a, b, n, 0, r, s, z, id, None, 0)
            .map(|_| ())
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
        self.timed(5, p, v, a, b, n, h, r, s, z, id, None, 0)
            .map(|_| ())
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
        self.timed(6, p, v, a, a, n, 0, r, s, z, id, None, 0)
            .map(|_| ())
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
        self.timed(
            6,
            p,
            v,
            [0.; 2],
            [0.; 2],
            n,
            0,
            r,
            [0; 2],
            0.,
            id,
            Some(owner),
            1,
        )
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
        _ => Err(PlaytestError::OwnerNotVisible(format!(
            "{owner:?} clipped empty"
        ))),
    }
}
