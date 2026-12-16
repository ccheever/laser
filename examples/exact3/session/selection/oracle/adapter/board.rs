use super::*;
use exact_studio::api::{Bounds, Op as BoardOp, Studio};
use ses_bindings as k;

fn board_error(action: u32, code: &str, message: &str, fix: &str) -> Refused {
    let mut text = vec![0; 128 + code.len() + message.len() + fix.len()];
    let n = k::ses_studio_error(
        action,
        code.as_bytes(),
        message.as_bytes(),
        fix.as_bytes(),
        &mut text,
    )
    .unwrap();
    text.truncate(n as usize);
    let code = match k::ses_studio_refusal(action).unwrap() {
        8 => Code::EditRefused,
        6 => Code::NoHost,
        4 => Code::NotReproduced,
        2 => Code::Malformed,
        _ => unreachable!(),
    };
    Refused::new(code, String::from_utf8(text).unwrap())
}

fn board_response(action: u32, r: exact_studio::api::Refused) -> Refused {
    let mut code = [0; 16];
    let len = k::ses_studio_quote(r.code as u32, &mut code).unwrap();
    board_error(
        action,
        std::str::from_utf8(&code[..len as usize]).unwrap(),
        &r.message,
        &r.fix,
    )
}

impl<E: crate::Carries + Resolved + Provenance> state::State<E> {
    fn board_job(
        &self,
        op: &BoardOp,
        bounds: Option<Bounds>,
        replay: bool,
        opened: bool,
    ) -> k::SesSelectBoard {
        let tag = match op {
            BoardOp::Declare(_) => 0,
            BoardOp::Select(_) => 1,
            BoardOp::Deselect(_) => 2,
            BoardOp::Input { .. } => 3,
            BoardOp::Edit { .. } => 4,
            BoardOp::Tick { .. } => 5,
            BoardOp::Read => 6,
        };
        let mut b = k::SesSelectBoard::default();
        b.action = k::ses_studio(
            &mut b,
            tag,
            replay,
            opened,
            self.app.is_some(),
            self.board_config.is_some(),
            self.design.is_some(),
            self.kept.is_some(),
            bounds.is_some(),
            bounds.map_or(0, |x| x.live as u64),
            bounds.map_or(0, |x| x.refreshes as u64),
            self.board_generation.get(),
        )
        .unwrap();
        b
    }

    fn construct(&self, b: &mut k::SesSelectBoard) -> Result<exact_studio::Board, Refused> {
        let (dir, hosts) = self.board_config.as_ref().unwrap();
        let generation = self.board_generation.replace(b.generation);
        let made = exact_studio::Board::new(
            self.app.as_ref().unwrap(),
            &dir.join(generation.to_string()),
            Arc::new(hosts.clone()),
            Bounds {
                live: b.live as usize,
                refreshes: b.refreshes as usize,
            },
        );
        let action = k::ses_studio_resume(b, 4, made.is_ok()).unwrap();
        made.map_err(|r| board_response(action, r))
    }

    pub fn studio(&mut self, op: BoardOp, bounds: Option<Bounds>) -> Result<api::Answer, Refused> {
        let mut b = self.board_job(&op, bounds, false, self.board.is_some());
        let (mut before, mut written, mut said) = (None, None, None);
        let mut error = String::new();
        loop {
            let action = b.action;
            let ok = match action {
                1 => {
                    contract::design_path(&self.app.as_ref().unwrap().join("app.contract"))
                        == self.design
                }
                2 => self.check_saved_design().map_err(|e| error = e).is_ok(),
                3 | 6 => match std::fs::read(self.design.as_ref().unwrap()) {
                    Ok(bytes) => {
                        if action == 3 {
                            before = Some(bytes)
                        } else {
                            written = Some(bytes)
                        }
                        true
                    }
                    Err(e) => {
                        error = e.to_string();
                        false
                    }
                },
                4 => {
                    self.board = Some(self.construct(&mut b)?);
                    continue;
                }
                5 => said
                    .insert(self.board.as_mut().unwrap().call(op.clone()))
                    .is_ok(),
                7 | 8 => {
                    let first = if action == 7 {
                        before.take().unwrap()
                    } else {
                        self.kept.take().unwrap().0
                    };
                    self.kept = Some((first, written.take().unwrap()));
                    self.authored = self.app.as_deref().map(crate::authored::Sources::read);
                    true
                }
                9 => {
                    self.journal_call(Op::Studio {
                        op: op.clone(),
                        bounds,
                    });
                    true
                }
                10 => return Ok(api::Answer::Studio(said.unwrap())),
                _ => return Err(board_error(action, "", &error, "")),
            };
            k::ses_studio_resume(&mut b, action, ok).unwrap();
        }
    }

    pub(super) fn replay_board(
        &self,
        cursor: usize,
    ) -> Result<Option<exact_studio::Board>, Refused> {
        let kinds = self.between[..cursor]
            .iter()
            .map(|(_, entry)| u8::from(matches!(entry.call(), Some(Op::Studio { .. }))))
            .collect::<Vec<_>>();
        let mut start = 0;
        let mut board = None;
        loop {
            start = k::ses_studio_replay(&kinds, cursor.try_into().unwrap(), start).unwrap();
            if start == 0 {
                return Ok(board);
            }
            let Some(Op::Studio { op, bounds }) = self.between[start as usize - 1].1.call() else {
                unreachable!()
            };
            let mut b = self.board_job(op, *bounds, true, board.is_some());
            if b.action == 4 {
                board = Some(self.construct(&mut b)?);
            }
            if b.action != 5 {
                return Err(board_error(b.action, "", "", ""));
            }
            let result = board.as_mut().unwrap().call(op.clone());
            let action = k::ses_studio_resume(&mut b, 5, result.is_ok()).unwrap();
            if action == 26 {
                return Err(board_response(action, result.unwrap_err()));
            }
            assert_eq!(action, 11);
        }
    }
}
