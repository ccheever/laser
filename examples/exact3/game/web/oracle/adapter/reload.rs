//! Translate individual K requests to the typed Session effects.
use crate::{k, Session, WebGame};
use exact_game_core::{ForkBudget, Player};
use exact_game_session::{split_with_content, Origin};

fn room(request: u32, a: usize, b: usize) -> Option<usize> {
    let capacity =
        k::gw_reload_room(request, u32::try_from(a).ok()?, u32::try_from(b).ok()?).unwrap();
    u32::try_from(capacity).ok().map(|n| n as usize)
}
impl Session {
    fn diagnostic(&mut self, code: u32) -> u32 {
        let mut bytes = [0; 64];
        let n = k::gw_diagnostic(code, &mut bytes).unwrap();
        self.message = std::str::from_utf8(&bytes[..n as usize]).unwrap().into();
        static CODE: std::sync::OnceLock<[u8; 5]> = std::sync::OnceLock::new();
        let code = CODE.get_or_init(|| {
            let mut bytes = [0; 5];
            assert_eq!(k::gw_reload_code(&mut bytes).unwrap(), 5);
            bytes
        });
        self.code = std::str::from_utf8(code).unwrap();
        1
    }
    fn adopt_staged_inner<G: WebGame>(&mut self, op: u32, allow_restart: u32) -> u32 {
        let mut parts = [0; 3];
        let (mut step, mut malformed) = (0, 0);
        let mut failed = None;
        let mut content = None;
        let mut len = 0;
        let mut outcome = None;
        let (mut tick, mut hash) = (0, 0);
        loop {
            step = k::gw_reload(op, step, failed.is_some(), malformed != 0, false).unwrap();
            match step {
                0 => return self.code(Ok(())),
                1 => self.reset_queue(2, false),
                2 => {
                    if u32::try_from(self.bytes.len()).is_err() {
                        return self.code(Err(crate::refusal::alloc_failed()));
                    }
                    malformed =
                        k::gw_adopt(&self.bytes, cfg!(target_pointer_width = "32"), &mut parts)
                            .unwrap()
                }
                3 => match split_with_content(&self.bytes[parts[2] as usize..]) {
                    Ok((save, c)) => {
                        len = save.len();
                        content = c;
                    }
                    Err(e) => failed = Some(e),
                },
                4 | 5 => {
                    let at = parts[2] as usize;
                    let args = self.bytes[4..parts[0] as usize].to_vec();
                    let capabilities = self.session.capabilities();
                    let make = match step {
                        4 => Origin::of::<G>,
                        _ => Origin::supplied::<G>,
                    };
                    match self.session.adopt_staged_with(
                        || Ok(make(G::identity(), args, parts[1], G::producers)),
                        |g, t| G::renderer(capabilities, g, t),
                        &self.bytes[at..at + len],
                        content.as_ref(),
                        k::gw_restart(allow_restart).unwrap(),
                    ) {
                        Ok(o) => outcome = Some(o),
                        Err(e) => failed = Some(e),
                    }
                }
                6 => self.inspect = G::inspect,
                7 => tick = self.session.next_tick().map_or(0, |t| t.0),
                8 => match self.session.hash() {
                    Ok(h) => hash = h,
                    Err(e) => failed = Some(e),
                },
                9 => {
                    let o = outcome.take().unwrap();
                    let reason = o.refusal().unwrap_or("");
                    let Some(capacity) = room(step, o.as_str().len(), reason.len()) else {
                        return self.code(Err(crate::refusal::alloc_failed()));
                    };
                    self.output.resize(capacity, 0);
                    let n = k::gw_adopted(
                        &mut self.output,
                        o.as_str().as_bytes(),
                        tick,
                        hash,
                        o.refusal().is_some(),
                        reason.as_bytes(),
                    )
                    .unwrap();
                    self.output.truncate(n as usize);
                }
                21 => return self.code(Err(failed.unwrap())),
                22 => return self.diagnostic(malformed),
                _ => unreachable!(),
            }
        }
    }
    pub fn adopt_staged<G: WebGame>(&mut self, restart: u32) -> u32 {
        self.adopt_staged_inner::<G>(0, restart)
    }
    pub fn adopt_staged_supplied<G: WebGame>(&mut self, restart: u32) -> u32 {
        self.adopt_staged_inner::<G>(1, restart)
    }
    pub fn probe_fork(&mut self) -> u32 {
        self.reload(2)
    }
    pub fn forked_save(&mut self) -> u32 {
        self.reload(3)
    }
    pub fn commit_staged(&mut self) -> u32 {
        self.reload(4)
    }
    pub fn save_with_content(&mut self) -> u32 {
        self.reload(5)
    }
    pub fn reconcile_actions(&mut self) -> u32 {
        self.reload(6)
    }
    pub fn holding_actions(&mut self) -> u32 {
        self.reload(7)
    }

    fn reload(&mut self, op: u32) -> u32 {
        let mut step = 0;
        let mut failed = None;
        let mut probe = None;
        let mut bytes = Vec::new();
        let mut triples = Vec::new();
        let mut n = 0;
        let mut held = Vec::new().into_iter();
        loop {
            step =
                k::gw_reload(op, step, failed.is_some(), n == u32::MAX, held.len() != 0).unwrap();
            match step {
                0 => return self.code(Ok(())),
                10 => match self.session.probe_fork(ForkBudget {
                    ticks: k::gw_budget(true).unwrap(),
                    bytes: k::gw_budget(false).unwrap(),
                }) {
                    Ok(p) => probe = Some(p),
                    Err(e) => failed = Some(e),
                },
                11 => match self.session.take_fork_save() {
                    Ok(b) => bytes = b,
                    Err(e) => failed = Some(e),
                },
                12 => failed = self.session.commit_staged().err(),
                13 => failed = self.flush_queued().err(),
                14 => match self.session.save() {
                    Ok(b) => bytes = b,
                    Err(e) => failed = Some(e),
                },
                15 => bytes = self.session.with_content(&bytes),
                16 => {
                    let Some(capacity) = room(step, self.bytes.len(), 0) else {
                        return self.code(Err(crate::refusal::alloc_failed()));
                    };
                    triples.resize(capacity, 0);
                    n = k::gw_actions(&self.bytes, &mut triples).unwrap();
                }
                17 => {
                    let actions: Vec<_> = triples[..n as usize]
                        .chunks_exact(3)
                        .map(|t| {
                            (
                                Player(u8::try_from(t[0]).unwrap()),
                                std::str::from_utf8(&self.bytes[t[1] as usize..t[2] as usize])
                                    .unwrap()
                                    .to_owned(),
                            )
                        })
                        .collect();
                    failed = self.session.reconcile_actions(&actions).err();
                }
                18 => match self.session.holding_actions() {
                    Ok(v) => held = v.into_iter(),
                    Err(e) => failed = Some(e),
                },
                19 => {
                    let (p, a) = held.next().unwrap();
                    let at = bytes.len();
                    let Some(capacity) = room(step, at, a.len()) else {
                        return self.code(Err(crate::refusal::alloc_failed()));
                    };
                    bytes.resize(capacity, 0);
                    let end =
                        k::gw_holding(&mut bytes, u32::try_from(at).unwrap(), p.0, a.as_bytes())
                            .unwrap();
                    bytes.truncate(end as usize);
                }
                20 => self.output = std::mem::take(&mut bytes),
                21 => return self.code(Err(failed.unwrap())),
                22 => return self.diagnostic(4),
                23 => {
                    let p = probe.take().unwrap();
                    self.output.resize(room(step, 0, 0).unwrap(), 0);
                    let end = k::gw_probe(&mut self.output, p.paused, p.ticks_run, p.hash).unwrap();
                    self.output.truncate(end as usize);
                }
                _ => unreachable!(),
            }
        }
    }
}
