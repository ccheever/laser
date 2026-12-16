use super::*;
use exact_auth_door::{AccountDoor, DoorCapability};
use exact_engine_api::Call;
use exact_secrets::LeasedBackend;
use exact_store_api::StoreDirectory;
use std::path::PathBuf;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Scope {
    pub door: u128,
    pub generation: u64,
    pub login: u64,
}
impl Scope {
    fn words(id: u128, generation: u64, login: u64) -> [u64; 4] {
        let mut dst = [0; 4];
        assert!(jc_scope((id >> 64) as u64, id as u64, generation, login, &mut dst).unwrap());
        dst
    }
    fn from_words(s: &[u64]) -> Self {
        Self {
            door: ((s[0] as u128) << 64) | s[1] as u128,
            generation: s[2],
            login: s[3],
        }
    }
    fn read<B: LeasedBackend + 'static, D: StoreDirectory + 'static>(
        door: &AccountDoor<'_, B, D>,
    ) -> [u64; 4] {
        Self::words(door.id(), door.generation(), door.snapshot().generation)
    }
    pub fn of<B: LeasedBackend + 'static, D: StoreDirectory + 'static>(
        door: &AccountDoor<'_, B, D>,
    ) -> Self {
        Self::from_words(&Self::read(door))
    }
}
struct HostRuntime {
    answers: mpsc::Receiver<Heard>,
    worker: Carrier,
    caps: Vec<DoorCapability>,
}
pub struct AccountJsCarrier {
    app: PathBuf,
    plan: Vec<u8>,
    options: Options,
    compiled: Shared,
    wake: Arc<dyn Fn() + Send + Sync>,
    runtime: Option<HostRuntime>,
    retired: Vec<JoinHandle<()>>,
    state: [u64; 7],
    keys: Vec<u64>,
}
impl AccountJsCarrier {
    pub fn new(
        app: &Path,
        plan: &Plan,
        options: Options,
        wake: Arc<dyn Fn() + Send + Sync>,
    ) -> Result<Self, String> {
        options.admit()?;
        Ok(Self {
            app: app.to_owned(),
            plan: plan.encode(),
            options,
            compiled: Shared::default(),
            wake,
            runtime: None,
            retired: vec![],
            state: [0; 7],
            keys: vec![],
        })
    }
    fn query(&self, event: u32) -> u64 {
        jc_account(&mut self.state.clone(), event, &[], &[]).unwrap()
    }
    pub fn scope(&self) -> Option<Scope> {
        (self.query(0) != 0).then(|| Scope::from_words(&self.state[3..]))
    }
    pub fn settled(&self) -> bool {
        self.query(1) != 0
    }
    pub fn follow<B: LeasedBackend + 'static, D: StoreDirectory + 'static>(
        &mut self,
        door: &AccountDoor<'_, B, D>,
    ) {
        if self.query(0) != 0
            && jc_account(&mut self.state, 2, &Scope::read(door), &[]).unwrap() == 1
        {
            self.retire()
        }
    }
    pub fn pump<B: LeasedBackend + 'static, D: StoreDirectory + 'static>(
        &mut self,
        door: &mut AccountDoor<'_, B, D>,
    ) -> bool {
        self.drive(door, None)
    }
    pub fn ask<B: LeasedBackend + 'static, D: StoreDirectory + 'static>(
        &mut self,
        door: &mut AccountDoor<'_, B, D>,
        call: Call<DoorCapability>,
    ) {
        self.drive(door, Some(call));
    }
    fn drive<B: LeasedBackend + 'static, D: StoreDirectory + 'static>(
        &mut self,
        door: &mut AccountDoor<'_, B, D>,
        mut call: Option<Call<DoorCapability>>,
    ) -> bool {
        let single = call.is_some();
        let mut moved = [0];
        let mut calls = Vec::new().into_iter();
        let mut heard = None;
        let mut op = jc_pump(&mut moved, 0, 0, single).unwrap();
        loop {
            let mut status = 0;
            match op {
                0 => return moved[0] != 0,
                1 => {
                    door.pump();
                }
                2 | 6 | 8 => self.follow(door),
                3 => {
                    heard = self
                        .runtime
                        .as_ref()
                        .and_then(|r| r.answers.try_recv().ok());
                    status = match &heard {
                        None => 0,
                        Some(Heard::Answered(_)) => 1,
                        Some(_) => 2,
                    };
                }
                4 => {
                    let Some(Heard::Answered(a)) = heard.take() else {
                        unreachable!()
                    };
                    let index = jc_owed(&mut self.state, &mut self.keys, false, a.key).unwrap();
                    if index != 0 {
                        let cap = self
                            .runtime
                            .as_mut()
                            .unwrap()
                            .caps
                            .remove(index as usize - 1);
                        door.deliver(&cap, a.reply);
                    }
                }
                5 => {
                    let Some(Heard::Ended(why) | Heard::WriteFailed(why)) = heard.take() else {
                        unreachable!()
                    };
                    self.lose(door, why)
                }
                7 => calls = door.take_calls().into_iter(),
                9 => {
                    call = calls.next();
                    status = call.is_some().into();
                }
                10 | 12 => self.dispatch(door, call.take().unwrap()),
                11 => self.reap(false),
                _ => unreachable!(),
            }
            op = jc_pump(&mut moved, op, status, single).unwrap();
        }
    }
    fn dispatch<B: LeasedBackend + 'static, D: StoreDirectory + 'static>(
        &mut self,
        door: &mut AccountDoor<'_, B, D>,
        call: Call<DoorCapability>,
    ) {
        self.follow(door);
        let scope = Scope::read(door);
        let c = call.capability;
        let cap = Scope::words(c.door_id(), c.generation(), c.login());
        match jc_account(&mut self.state, 3, &scope, &cap).unwrap() {
            0 => return self.options.counts.add(4, 1),
            1 => match self.start() {
                Ok(r) => {
                    assert_eq!(jc_account(&mut self.state, 4, &scope, &[]).unwrap(), 1);
                    self.runtime = Some(r)
                }
                Err(e) => {
                    door.deliver(&c, unavailable(&e));
                    return;
                }
            },
            2 => {}
            _ => unreachable!(),
        }
        let key = jc_account(&mut self.state, 6, &[], &[]).unwrap();
        assert_ne!(key, 0);
        let r = self.runtime.as_mut().unwrap();
        let sent = r.worker.ask(Asked {
            key,
            source: call.source,
            args: call.args,
        });
        self.keys.resize(r.caps.len() + 1, 0);
        let slot = jc_owed(&mut self.state, &mut self.keys, true, key).unwrap();
        r.caps.insert(slot as usize - 1, c);
        if let Err(why) = sent {
            self.lose(door, why)
        }
    }
    fn start(&self) -> Result<HostRuntime, String> {
        let (send, answers) = mpsc::channel();
        let lost = send.clone();
        let wake = self.wake.clone();
        let wake_lost = wake.clone();
        let worker = Carrier::spawn(
            &self.app,
            self.plan.clone(),
            self.options.clone(),
            self.compiled.clone(),
            Arc::new(move |msg| {
                if jc_wake(send.send(msg).is_ok()).unwrap() {
                    wake()
                }
            }),
            move |e| {
                if jc_wake(lost.send(Heard::Ended(e)).is_ok()).unwrap() {
                    wake_lost()
                }
            },
        )?;
        Ok(HostRuntime {
            worker,
            answers,
            caps: Vec::new(),
        })
    }
    fn lose<B: LeasedBackend + 'static, D: StoreDirectory + 'static>(
        &mut self,
        door: &mut AccountDoor<'_, B, D>,
        why: String,
    ) {
        let n = jc_lose(&mut self.state).unwrap();
        let caps = std::mem::take(&mut self.runtime.as_mut().unwrap().caps);
        self.retire();
        assert_eq!(caps.len() as u64, n);
        for cap in caps {
            door.deliver(&cap, unavailable(&why));
        }
    }
    fn retire(&mut self) {
        if self.query(0) != 0 {
            let mut r = self.runtime.take().unwrap();
            self.options
                .counts
                .add(4, jc_account(&mut self.state, 5, &[], &[]).unwrap());
            self.retired.extend(r.worker.close());
            self.keys = Vec::new();
        }
    }
    fn reap(&mut self, wait: bool) {
        let mut ready = Vec::new();
        for t in std::mem::take(&mut self.retired) {
            if jc_reap(wait, false).unwrap() == 2 || jc_reap(wait, t.is_finished()).unwrap() == 1 {
                ready.push(t)
            } else {
                self.retired.push(t)
            }
        }
        for t in ready {
            let _ = t.join();
            self.options.counts.add(1, 1)
        }
    }
    pub fn join_retired(&mut self) {
        self.reap(true)
    }
}
impl Drop for AccountJsCarrier {
    fn drop(&mut self) {
        self.retire();
        self.join_retired()
    }
}
fn unavailable(why: &str) -> Reply {
    fail(
        CallFailureKind::Unavailable,
        message(13, "", why, Duration::ZERO),
    )
}
