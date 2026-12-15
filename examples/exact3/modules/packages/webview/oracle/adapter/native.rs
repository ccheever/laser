use super::*;
use exact_module_door::lease::{Admission, HostCoordinatorRegistry, LeaseId, WaiterId};
use exact_module_door::{CallOrigin, DoorError, ModuleDoor};
/// Outcome of calling an operation through `ModuleDoor` without discarding queued admissions.
#[derive(Clone, Debug, PartialEq)]
pub enum DoorCallOutcome {
    /// The call ran. The second field holds the calls its release woke that other hosts
    /// queued on the same door; each goes to its own host's `drain_woken`.
    Settled(Json, Woken),
    Queued {
        request_id: u64,
        waiter: WaiterId,
    },
}

/// Calls the door granted a lease to, by request ID, in wake order.
pub type Woken = Vec<(u64, LeaseId)>;

/// Declared refusal message for partition administration on Web (LLP 1209.003 D1 row 8).
pub const WEB_PARTITION_ADMIN_REFUSAL: &str = WEB_PARTITIONED_REFUSAL;

/// Per-view URL navigation allowlist policy enforced before initial load and every redirect.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NavigationPolicy {
    pub allowed_origins: BTreeSet<String>,
    pub allow_https_only: bool,
}

impl NavigationPolicy {
    pub fn origins(origins: impl IntoIterator<Item = impl Into<String>>) -> Self {
        let mut rows = vec![];
        for o in origins {
            add_name(&mut rows, &o.into(), true, true)
        }
        Self {
            allowed_origins: strings(&rows).into_iter().collect(),
            allow_https_only: true,
        }
    }
    fn wire(&self) -> Vec<u8> {
        let mut bytes = vec![self.allow_https_only as u8];
        bytes.extend(frames(&self.allowed_origins));
        bytes
    }
    fn check(policy: &[u8], raw: &str) -> ViewResult<String> {
        let mut dst = loan(4200);
        let n = wv_navigate(policy[0] != 0, &policy[1..], raw.as_bytes(), &mut dst).unwrap();
        assert_ne!(n, -1);
        if n < 0 {
            dst.truncate(usize::try_from(-1 - n).unwrap());
            Err(WebViewError::NavigationBlocked(
                String::from_utf8(dst).unwrap(),
            ))
        } else {
            dst.truncate(usize::try_from(n).unwrap());
            Ok(String::from_utf8(dst).unwrap())
        }
    }
    pub fn validate_url(&self, raw: &str) -> ViewResult<String> {
        Self::check(&self.wire(), raw)
    }
}

#[derive(Default)]
struct Rows(Vec<u8>);
impl Rows {
    fn edit(&mut self, op: u32, id: u64, payload: &[u8]) -> Option<(u64, Vec<u8>)> {
        let mut dst = loan(self.0.len() + 12 + payload.len());
        let r = wv_queue(&self.0, op, id, payload, &mut dst).unwrap();
        assert_ne!(r, u64::MAX);
        dst.truncate(low_word(r) as usize);
        let old = std::mem::replace(&mut self.0, dst);
        let p = usize::try_from(r >> 32).unwrap().checked_sub(1)?;
        let key = u64::from_le_bytes(old[p..p + 8].try_into().unwrap());
        Some((key, frame(&mut &old[p + 8..]).into()))
    }
    fn wakes(&mut self, woken: Woken) {
        for (id, lease) in woken {
            self.edit(1, id, &lease.0.to_le_bytes());
        }
    }
    fn pop(&mut self) -> Option<(u64, Vec<u8>)> {
        self.edit(3, 0, &[])
    }
}

pub struct NativeWebViewHost {
    store: PartitionStore,
    session: WebViewSession,
    queued: Rows,
    resumed: Rows,
}
type Outcome = Result<Json, DoorError>;
fn diagnostic(code: u32, s: &str) -> String {
    let mut dst = loan(64 + 10 * s.len());
    let n = wv_admin_error(code, s.as_bytes(), &mut dst).unwrap();
    assert!(n > 0);
    dst.truncate(usize::try_from(n).unwrap());
    String::from_utf8(dst).unwrap()
}
impl NativeWebViewHost {
    pub fn new(
        app: impl Into<String>,
        sid: u64,
        generation: u64,
        target: Target,
        root: impl AsRef<Path>,
    ) -> Self {
        Self {
            store: PartitionStore::new(root),
            session: WebViewSession::init(app.into(), sid, generation, target == Target::Web),
            queued: Rows::default(),
            resumed: Rows::default(),
        }
    }
    pub fn session_id(&self) -> u64 {
        self.session.info(0)
    }
    pub fn generation(&self) -> u64 {
        self.session.info(1)
    }
    pub fn is_destroyed(&self) -> bool {
        self.session.info(2) != 0
    }
    pub fn live_count(&self) -> usize {
        self.session.live_count()
    }
    pub fn store(&self) -> &PartitionStore {
        &self.store
    }
    pub fn destroy(&mut self) {
        self.session.destroy()
    }
    pub fn current_url(&self, h: WebViewHandle) -> Option<&str> {
        Some(self.session.policy_url(h)?.1)
    }
    fn key(&self, id: &str) -> PartitionKey {
        PartitionKey {
            app_id: self.session.app().into(),
            partition_id: id.into(),
        }
    }
    pub fn mount_persistent(
        &mut self,
        g: &SessionGrants,
        id: &str,
        url: &str,
        policy: NavigationPolicy,
    ) -> ViewResult<WebViewHandle> {
        self.session.gate(true)?;
        let wire = policy.wire();
        let origin = NavigationPolicy::check(&wire, url)?;
        self.store
            .ensure_persistent_for_attach(self.session.app(), g, &self.key(id))?;
        self.session.mount(Some(id), &origin, &wire, url)
    }
    pub fn mount_ephemeral(
        &mut self,
        url: &str,
        policy: NavigationPolicy,
    ) -> ViewResult<(WebViewHandle, PartitionKind)> {
        self.session.gate(false)?;
        let wire = policy.wire();
        let origin = NavigationPolicy::check(&wire, url)?;
        let h = self.session.mount(None, &origin, &wire, url)?;
        Ok((h, self.session.partition_of(h).unwrap().clone()))
    }
    pub fn navigate(&mut self, h: WebViewHandle, url: &str) -> ViewResult<String> {
        self.session.gate(false)?;
        let (policy, _) = self
            .session
            .policy_url(h)
            .ok_or(WebViewError::UnknownHandle(h))?;
        let origin = NavigationPolicy::check(policy, url)?;
        self.session.change(h, 1, 0, &origin, url, &[])?;
        Ok(origin)
    }
    pub fn post_isolated_message(
        &mut self,
        h: WebViewHandle,
        expected: &str,
        channel: &str,
        payload: Json,
    ) -> ViewResult {
        self.session.gate(false)?;
        self.session
            .post_isolated_message(h, expected, channel, payload)
    }
    pub fn messages(&self, h: WebViewHandle) -> Option<&[IsolatedMessage]> {
        self.session.messages(h)
    }
    pub fn clear_partition_on_sign_out(&mut self, g: &SessionGrants, id: &str) -> ViewResult {
        self.session.gate(true)?;
        self.store.clear_partition_data(
            self.session.app(),
            g,
            &PartitionKind::Persistent(self.key(id)),
        )
    }

    fn action(&self, event: u32, flag: bool, op: &str) -> u32 {
        wv_door(&self.session.state, event, flag, op.as_bytes()).unwrap()
    }
    fn destroyed(&self) -> DoorError {
        DoorError::SessionDestroyed {
            session_id: self.session_id(),
        }
    }
    fn execute(&self, g: &SessionGrants, op: &str, args: &[u8]) -> Outcome {
        let app = self.session.app();
        let admin = |e| DoorError::Custom {
            code: GRANT_ADMIN.into(),
            message: match e {
                WebViewError::GrantDenied(grant) => diagnostic(1, grant),
                WebViewError::InvalidIdentifier(s) => diagnostic(2, &s),
                WebViewError::Io(s) => diagnostic(3, &s),
                _ => unreachable!(),
            },
        };
        match self.action(2, false, op) {
            1 => Err(self.destroyed()),
            5 => Err(DoorError::DeclaredRefusal {
                package_id: PACKAGE_ID.into(),
                reason: WEB_PARTITIONED_REFUSAL.into(),
            }),
            6 => {
                let list = self.store.list_partitions(app, g, app).map_err(admin)?;
                let durable = serde_json::to_vec(&json!({"partitions":list})).unwrap();
                let mut dst = loan(durable.len() * 18 + 256);
                let r = wv_reduce(true, false, op.as_bytes(), b"{}", &durable, &mut dst).unwrap();
                assert_eq!(r >> 32, 1);
                Ok(serde_json::from_slice(&dst[..low_word(r) as usize]).unwrap())
            }
            7 => {
                let p = wv_partition(args).unwrap() as usize;
                let id = if p == 0 { "" } else { text(&mut &args[p..]) };
                self.store
                    .delete_partition(app, g, &PartitionKind::Persistent(self.key(id)))
                    .map_err(admin)?;
                Ok(Json::Null)
            }
            8 => Err(DoorError::Custom {
                code: "UnknownOperation".into(),
                message: diagnostic(0, op),
            }),
            _ => unreachable!(),
        }
    }
    pub fn call_through_door(
        &mut self,
        door: &mut ModuleDoor,
        coords: &mut HostCoordinatorRegistry,
        g: &SessionGrants,
        op: &str,
        args: BTreeMap<String, Json>,
        owner: u64,
        origin: CallOrigin,
    ) -> Result<DoorCallOutcome, DoorError> {
        match self.action(0, false, op) {
            1 => return Err(self.destroyed()),
            2 => (),
            _ => unreachable!(),
        }
        let (ctx, admission) = door.admit_call(
            coords, PACKAGE_ID, op, &args, owner, origin, false, true, false, None, None,
        )?;
        let id = ctx.request_id;
        let args = frames(
            args.iter()
                .flat_map(|(k, v)| [k.as_str(), v.as_str().unwrap_or_default()]),
        );
        match self.action(1, matches!(admission, Admission::Queued(_)), op) {
            3 => {
                let Admission::Queued(waiter) = admission else {
                    unreachable!()
                };
                let mut data = frames([op]);
                data.extend(args);
                self.queued.edit(0, id, &data);
                Ok(DoorCallOutcome::Queued {
                    request_id: id,
                    waiter,
                })
            }
            4 => {
                let value = self.execute(g, op, &args);
                let other = self.settle_through_door(door, coords, g, id, &reply(&value))?;
                value.map(|v| DoorCallOutcome::Settled(v, other))
            }
            _ => unreachable!(),
        }
    }
    pub fn settle_through_door(
        &mut self,
        door: &mut ModuleDoor,
        coords: &mut HostCoordinatorRegistry,
        g: &SessionGrants,
        id: u64,
        value: &Result<Json, String>,
    ) -> Result<Woken, DoorError> {
        let wakes = door.deliver_reply(coords, id, value)?;
        Ok(self.drain_woken(door, coords, g, wakes))
    }
    pub fn drain_woken(
        &mut self,
        door: &mut ModuleDoor,
        coords: &mut HostCoordinatorRegistry,
        g: &SessionGrants,
        woken: Woken,
    ) -> Woken {
        self.drive(door, coords, Some(g), woken, 0)
    }
    pub fn take_resumed(&mut self) -> Vec<(u64, Outcome)> {
        let mut results = vec![];
        while let Some((id, bytes)) = self.resumed.pop() {
            results.push((id, serde_json::from_slice(&bytes).unwrap()));
        }
        results
    }
    pub fn cancel_queued(
        &mut self,
        door: &mut ModuleDoor,
        coords: &mut HostCoordinatorRegistry,
        g: &SessionGrants,
        id: u64,
    ) -> Option<Woken> {
        let found = self.queued.edit(2, id, &[]).is_some();
        match self.action(4, found, "") {
            0 => None,
            10 => {
                let w = door.cancel_call(coords, id);
                Some(self.drain_woken(door, coords, g, w))
            }
            _ => unreachable!(),
        }
    }
    pub fn destroy_through_door(
        &mut self,
        door: &mut ModuleDoor,
        coords: &mut HostCoordinatorRegistry,
    ) -> Woken {
        self.drive(door, coords, None, vec![], 1)
    }
    fn drive(
        &mut self,
        door: &mut ModuleDoor,
        coords: &mut HostCoordinatorRegistry,
        g: Option<&SessionGrants>,
        woken: Woken,
        mut mode: u32,
    ) -> Woken {
        let mut pending = Rows::default();
        pending.wakes(woken);
        let mut other = vec![];
        loop {
            match wv_wake(mode, &self.queued.0, &pending.0).unwrap() {
                0 => return other,
                1 => {
                    let (id, _) = self.queued.pop().unwrap();
                    pending.wakes(door.cancel_call(coords, id));
                }
                2 => {
                    self.destroy();
                    mode = 2;
                }
                3 => {
                    let (id, payload) = pending.pop().unwrap();
                    let lease = LeaseId(u64::from_le_bytes(payload.try_into().unwrap()));
                    if self.action(3, door.holds_grant(id, lease), "") == 9 {
                        other.push((id, lease));
                    }
                }
                4 => {
                    let (id, _) = pending.pop().unwrap();
                    let (_, arg) = self.queued.edit(2, id, &[]).unwrap();
                    let mut bytes = &arg[..];
                    let op = text(&mut bytes);
                    let result = self.execute(g.unwrap(), op, bytes);
                    let completion = door.deliver_reply(coords, id, &reply(&result));
                    let resumed = match self.action(5, completion.is_ok(), "") {
                        11 => {
                            pending.wakes(completion.unwrap());
                            result
                        }
                        12 => Err(completion.unwrap_err()),
                        _ => unreachable!(),
                    };
                    self.resumed
                        .edit(1, id, &serde_json::to_vec(&resumed).unwrap());
                }
                _ => unreachable!(),
            }
        }
    }
}
fn reply(v: &Outcome) -> Result<Json, String> {
    v.as_ref().cloned().map_err(|e| format!("{e:?}"))
}
