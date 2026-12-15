#[allow(dead_code)]
mod dependency;
#[allow(dead_code)]
mod native;
mod rows;
use exact_module_schema::*;
use rows::Loan;
use store::reason;
mod reply;
mod schema;
mod store;
mod values;
use store::{Borrowed, Store};
#[cfg(test)]
use values::validate_json_value;

impl CallOrigin {
    pub fn allows_interactive_auth(self) -> bool {
        native::door_interactive(self as u32).unwrap()
    }
}
impl AvailabilityState {
    pub fn is_callable(&self) -> bool {
        native::door_callable(
            matches!(
                self.declared_support,
                DeclaredSupportStatus::Supported { .. }
            ),
            self.linked,
            self.granted,
            self.runtime_ready,
            self.permission as u32,
        )
        .unwrap()
    }
}
impl SessionGrants {
    pub fn allow_capability(&mut self, name: impl Into<String>) {
        let k = Store::default();
        for cap in &self.capabilities {
            k.call(128, &[k.name(cap)]);
        }
        k.call(128, &[k.name(&name.into())]);
        self.capabilities = k.rows(128).map(|p| k.text(k.get(p, 0))).collect();
    }
    fn append<T>(map: &mut BTreeMap<String, Vec<T>>, name: String, kind: u64, value: T) {
        let k = Store::default();
        let symbol = k.name(&name);
        let mut loans = map
            .remove(&name)
            .unwrap_or_default()
            .into_iter()
            .chain(std::iter::once(value))
            .map(Some)
            .collect::<Vec<_>>();
        for i in 0..loans.len() {
            k.call(128, &[symbol, kind, i as u64]);
        }
        let items = k
            .rows(128)
            .map(|p| loans[usize::try_from(k.get(p, 2)).unwrap()].take().unwrap())
            .collect();
        map.insert(k.text(symbol), items);
    }
    pub fn allow_path_prefix(&mut self, name: impl Into<String>, p: PathPrefix) {
        Self::append(&mut self.path_prefixes, name.into(), 1, p);
    }
    pub fn allow_url_origin(&mut self, name: impl Into<String>, o: Origin) {
        Self::append(&mut self.url_origins, name.into(), 2, o);
    }
    fn load(&self, k: &Store) {
        for (cap, prefixes) in &self.path_prefixes {
            for prefix in prefixes {
                let parts = prefix.components();
                let mut path = parts.join("/");
                if parts.len() == 1 {
                    path.push('/');
                }
                k.call(120, &[k.name(cap), k.name(&path)]);
            }
        }
        for (cap, origins) in &self.url_origins {
            for o in origins {
                k.call(
                    121,
                    &[
                        k.name(cap),
                        k.name(&o.scheme),
                        k.name(&o.host),
                        o.port.into(),
                    ],
                );
            }
        }

        for name in &self.capabilities {
            k.call(87, &[k.name(name)]);
        }
    }
    pub fn check_spec(
        &self,
        spec: &GrantSpec,
        args: &BTreeMap<String, Json>,
    ) -> Result<(), DoorError> {
        let k = Store::default();
        self.load(&k);
        let [_, cap, kind, arg] = k.spec(0, spec);
        let data = k.arguments(args, &[]);
        let code = k.call(117, &[0, cap, kind, arg, data]);
        if code == 0 {
            return Ok(());
        }
        Err(grant_error(&k, cap, kind, arg, args, code))
    }
}
fn grant_error(
    k: &Store,
    cap: u64,
    kind: u64,
    arg: u64,
    args: &BTreeMap<String, Json>,
    code: u64,
) -> DoorError {
    let capability = k.text(cap);
    if kind == 0 {
        return DoorError::GrantDenied { capability };
    }
    let field = k.text(arg);
    if code == 1 {
        return DoorError::InvalidArgument {
            field,
            reason: reason(41 + kind, 0, 0, "", "", ""),
        };
    }
    let raw = args[&field].as_str().unwrap().into();
    if kind == 1 {
        DoorError::PathScopeDenied {
            capability,
            path: raw,
        }
    } else {
        DoorError::UrlScopeDenied {
            capability,
            url: raw,
        }
    }
}
fn permission(v: u64) -> PermissionState {
    [
        PermissionState::Prompt,
        PermissionState::Granted,
        PermissionState::Denied,
        PermissionState::Restricted,
    ][usize::try_from(v).unwrap()]
}
fn binding(v: u64) -> Binding {
    [Binding::Double, Binding::Fixture, Binding::Real][usize::try_from(v).unwrap()]
}
pub struct ModuleDoor {
    pub session_id: u64,
    pub generation: u64,
    pub target: Target,
    pub active_prewarm: bool,
    pub leases: LeaseManager,
    session: Store,
    pub views: ViewCommandGate,
    pub snapshots: PublishedSnapshots,
    pub handles: HandleTable,
    // These are reference-returning Rust views of K rows.
    bindings: Borrowed<PackageSessionBinding>,
    calls: Borrowed<PendingCall>,
    completions: Borrowed<DurableCompletion>,
    events: std::cell::OnceCell<Vec<DoorTraceEvent>>,
    #[cfg(test)]
    pub(crate) seed_allow_double_widen_support: bool,
}
impl ModuleDoor {
    pub fn new(
        session_id: u64,
        generation: u64,
        target: Target,
        schemas: Vec<ModuleSchema>,
        grants: SessionGrants,
        active_prewarm: bool,
    ) -> Result<Self, String> {
        let leases = LeaseManager::default();
        let session = Store::default();
        let k = &session;
        k.call(
            80,
            &[session_id, generation, target as u64, active_prewarm as u64],
        );
        k.support_table(&schemas)?;
        grants.load(k);
        for s in &schemas {
            k.schema(s);
        }
        k.call(131, &[]);
        Ok(Self {
            session_id,
            generation,
            target,
            active_prewarm,
            leases,
            session,
            views: Default::default(),
            snapshots: Default::default(),
            handles: Default::default(),
            bindings: Default::default(),
            calls: Default::default(),
            completions: Default::default(),
            events: Default::default(),
            #[cfg(test)]
            seed_allow_double_widen_support: false,
        })
    }
    // Mirror public fields, including direct writes by the caller.
    fn import_fields(&self) {
        self.session.call(
            129,
            &[
                self.session_id,
                self.generation,
                self.target as u64,
                self.active_prewarm as u64,
            ],
        );
    }
    fn seed(&self) -> u64 {
        #[cfg(test)]
        {
            self.seed_allow_double_widen_support as u64
        }
        #[cfg(not(test))]
        {
            0
        }
    }
    pub fn bind_package(
        &mut self,
        package_id: &str,
        provider: &str,
        binding: Binding,
        linked_slices: BTreeSet<String>,
        runtime_ready: bool,
        permission: PermissionState,
    ) -> Result<(), DoorError> {
        self.import_fields();
        let k = &self.session;
        let pkg = k.name(package_id);
        for name in &linked_slices {
            k.call(84, &[pkg, k.name(name)]);
        }
        let reason = match k.call(
            85,
            &[
                pkg,
                k.name(provider),
                binding as u64,
                runtime_ready as u64,
                permission as u64,
            ],
        ) {
            0 => {
                self.bindings.reset();
                return Ok(());
            }
            1 => reason(44, 0, 0, "", "", ""),
            2 => reason(45, 0, 0, self.target.as_str(), "", ""),
            3 => reason(
                46,
                0,
                0,
                &store::debug_string(&k.text(k.answer(1))),
                &store::debug_string(provider),
                "",
            ),
            _ => unreachable!(),
        };
        assert_eq!(k.call(130, &[]), 1);
        Err(DoorError::ProviderFallbackRefused {
            package_id: package_id.into(),
            reason,
        })
    }
    pub fn binding_of(&self, package_id: &str) -> Option<&PackageSessionBinding> {
        let k = &self.session;
        let pkg = k.name(package_id);
        self.bindings.get(k, 85, pkg, |p| PackageSessionBinding {
            provider: k.text(k.get(p, 1)),
            binding: binding(k.get(p, 2)),
            linked_slices: k
                .members(116, pkg, 0)
                .map(|i| k.text(k.get(i, 1)))
                .collect(),
            runtime_ready: k.get(p, 3) != 0,
            permission: permission(k.get(p, 4)),
        })
    }
    pub fn availability(
        &self,
        pkg: &str,
        slice: &str,
        options: &BTreeMap<String, String>,
    ) -> AvailabilityState {
        self.import_fields();
        let k = &self.session;

        let bound = k.call(86, &[k.name(pkg), k.name(slice), 0, self.seed()]);
        let declared_support = if bound == 0 {
            DeclaredSupportStatus::DeclaredRefusal {
                reason: reason(53, 0, 0, "", "", ""),
            }
        } else if k.answer(5) != 0 {
            DeclaredSupportStatus::Supported {
                binding: reason(54, 0, 0, "", "", ""),
            }
        } else {
            self.support(k.answer(0), pkg, &k.text(k.answer(6)), slice, options)
        };
        AvailabilityState {
            declared_support,
            linked: k.answer(1) != 0,
            granted: k.answer(2) != 0,
            runtime_ready: k.answer(3) != 0,
            permission: if bound == 0 {
                PermissionState::Denied
            } else {
                permission(k.answer(4))
            },
        }
    }
    pub fn admit_call(
        &mut self,
        reg: &mut HostCoordinatorRegistry,
        pkg: &str,
        name: &str,
        args: &BTreeMap<String, Json>,
        owner: u64,
        origin: CallOrigin,
        user: bool,
        fg: bool,
        sync: bool,
        parent: Option<LeaseId>,
        presentation: Option<u64>,
    ) -> Result<(CallContext, Admission), DoorError> {
        self.admit(
            reg,
            pkg,
            name,
            args,
            None,
            owner,
            origin,
            user,
            fg,
            sync,
            parent,
            presentation,
        )
    }
    pub fn admit_call_with_bytes(
        &mut self,
        reg: &mut HostCoordinatorRegistry,
        pkg: &str,
        name: &str,
        args: &BTreeMap<String, Json>,
        bytes: &ByteArgs,
        owner: u64,
        origin: CallOrigin,
        user: bool,
        fg: bool,
    ) -> Result<(CallContext, Admission), DoorError> {
        self.admit(
            reg,
            pkg,
            name,
            args,
            Some(bytes),
            owner,
            origin,
            user,
            fg,
            false,
            None,
            None,
        )
    }
    fn admit(
        &mut self,
        reg: &mut HostCoordinatorRegistry,
        pkg: &str,
        name: &str,
        args: &BTreeMap<String, Json>,
        bytes: Option<&ByteArgs>,
        owner: u64,
        origin: CallOrigin,
        user: bool,
        fg: bool,
        sync: bool,
        parent: Option<LeaseId>,
        presentation: Option<u64>,
    ) -> Result<(CallContext, Admission), DoorError> {
        self.import_fields();
        let k = &self.session;
        let input = k.arguments(args, bytes.unwrap_or(&[]));
        let code = self.lease_transaction(
            reg,
            if bytes.is_some() { 119 } else { 91 },
            &[
                k.name(pkg),
                k.name(name),
                input,
                owner,
                origin as u64,
                user as u64,
                fg as u64,
                sync as u64,
                parent.map_or(0, |l| l.0),
                presentation.unwrap_or(0),
                parent.is_some() as u64 + 2 * presentation.is_some() as u64,
                self.seed(),
            ],
        );
        let req = k.get(1, 5);
        let package_id = pkg.to_string();
        let operation = name.to_string();
        let result = match code {
            1..=9 => k.admission(code, req, name, parent),
            10 => Err(DoorError::SessionDestroyed {
                session_id: self.session_id,
            }),
            11 => Err(DoorError::Unlinked {
                package_id,
                slice: "*".into(),
            }),
            12 => Err(DoorError::InvalidArgument {
                field: "operation".into(),
                reason: reason(47, 0, 0, &store::debug_string(name), pkg, ""),
            }),
            13 => Err(DoorError::SyncMainCallRefused { operation }),
            14 => Err(DoorError::Unlinked {
                package_id,
                slice: k.text(k.answer(2)),
            }),
            15 => {
                let DeclaredSupportStatus::DeclaredRefusal { reason } = self.support(
                    k.answer(0),
                    pkg,
                    &k.text(k.answer(1)),
                    &k.text(k.answer(2)),
                    &BTreeMap::new(),
                ) else {
                    unreachable!()
                };
                Err(DoorError::DeclaredRefusal { package_id, reason })
            }
            16 | 17 => Err(grant_error(
                k,
                k.answer(1),
                k.answer(2),
                k.answer(3),
                args,
                code - 15,
            )),
            18 => Err(DoorError::UserActivationRequired { operation }),
            19 => Err(DoorError::ForegroundRequired { operation }),
            _ => Err(k.invalid(code - 100)),
        };
        let result = result.map(|adm| {
            let p = k.first(92, req);
            (self.context(p), adm)
        });
        self.sync_events(result.as_ref().err().map(schema::trace_error));
        result
    }
    pub fn run_opted_in_activations(&mut self, roots: &[(String, String)]) {
        self.import_fields();
        let k = &self.session;
        for (pkg, name) in roots {
            k.call(97, &[k.name(pkg), k.name(name)]);
        }
        self.sync_events(None);
    }
    pub fn end_prewarm(&mut self) -> Vec<(String, String)> {
        self.import_fields();
        let k = &self.session;
        k.call(100, &[]);
        self.active_prewarm = k.get(1, 3) != 0;
        let result = k
            .rows(100)
            .map(|p| (k.text(k.get(p, 0)), k.text(k.get(p, 1))))
            .collect();
        self.sync_events(None);
        result
    }
    pub fn is_activation_started(&self, pkg: &str, name: &str) -> bool {
        let k = &self.session;
        k.call(99, &[k.name(pkg), k.name(name)]) != 0
    }
    pub fn begin_busy(&mut self, label: impl Into<String>) -> u64 {
        let k = &self.session;
        let token = k.call(101, &[k.name(&label.into())]);
        self.sync_events(None);
        token
    }
    pub fn end_busy(&mut self, token: u64) -> bool {
        let ok = self.session.call(102, &[token]) != 0;
        self.sync_events(None);
        ok
    }
    pub fn has_runnable_busy_work(&self) -> bool {
        self.session.call(103, &[]) != 0
    }
    pub fn settle_durable(
        &mut self,
        id: u64,
        key: impl Into<String>,
        completion: DurableCompletion,
    ) {
        let k = &self.session;
        let (payload, kind) = match &completion.outcome {
            Ok(b) => (k.save(b), 0),
            Err(e) => (k.save(e.message.as_bytes()), e.kind as u64),
        };
        let key = k.name(&key.into());
        k.call(
            104,
            &[
                key,
                payload + 1,
                id,
                completion.outcome.is_ok() as u64,
                completion.operation,
                completion.attempt,
                completion.recovery as u64,
                kind,
            ],
        );
        assert_eq!(k.call(135, &[]), 1);
        self.completions.reset();
        self.sync_events(None);
    }
    pub fn lookup_durable(&self, key: &str) -> Option<&DurableCompletion> {
        use exact_engine_api::{DurableFailure, DurableFailureKind};
        let k = &self.session;
        self.completions.get(k, 104, k.name(key), |p| {
            let data = k.load(k.get(p, 1) - 1);
            let outcome = if k.get(p, 3) != 0 {
                Ok(data)
            } else {
                let kind = [
                    DurableFailureKind::Unavailable,
                    DurableFailureKind::Refused,
                    DurableFailureKind::Aborted,
                    DurableFailureKind::RecoveryRequired,
                ][usize::try_from(k.get(p, 7)).unwrap()];
                Err(DurableFailure {
                    kind,
                    message: String::from_utf8(data).unwrap(),
                })
            };
            DurableCompletion {
                operation: k.get(p, 4),
                attempt: k.get(p, 5),
                recovery: [Recovery::Idempotent, Recovery::Unknown]
                    [usize::try_from(k.get(p, 6)).unwrap()],
                outcome,
            }
        })
    }
    pub fn issue_callback_authority(&self, request_id: u64) -> Option<CallbackAuthority> {
        self.import_fields();
        self.leases.0.transfer(&self.session, true);
        let k = &self.session;
        let found = k.call(109, &[request_id]) != 0;
        let lease = k.answer(6);
        let result = found.then(|| CallbackAuthority {
            session_id: k.answer(0),
            generation: k.answer(1),
            owner: k.answer(2),
            request_id,
            lease_id: (lease != 0).then_some(LeaseId(lease)),
        });
        assert_eq!(k.call(130, &[]), 1);
        result
    }
    pub fn deliver_callback(
        &mut self,
        authority: CallbackAuthority,
        name: &str,
    ) -> Result<(), DoorError> {
        self.import_fields();
        self.leases.0.transfer(&self.session, true);
        let k = &self.session;
        let valid = k.call(
            110,
            &[
                authority.request_id,
                authority.session_id,
                authority.generation,
                k.name(name),
                authority.owner,
                authority.lease_id.map_or(0, |v| v.0),
                authority.lease_id.is_some() as u64,
            ],
        );
        self.sync_events(None);
        if valid == 1 {
            Ok(())
        } else {
            Err(DoorError::CallbackStale { authority })
        }
    }
    pub fn publish_value(&mut self, pkg: &str, name: &str, value: Json) {
        self.snapshots.publish(pkg, name, value);
        let k = &self.session;
        k.call(118, &[7, 0, k.name(pkg), k.name(name)]);
        self.sync_events(None);
    }
    fn view_event(&mut self, tag: u64, id: u64, name: &str) {
        let k = &self.session;
        k.call(118, &[tag, id, 0, k.name(name)]);
        self.sync_events(None);
    }
    pub fn record_view_command(
        &mut self,
        ok: bool,
        t: ViewIncarnation,
        rev: u64,
        name: &str,
        payload: Json,
        replay: ViewReplayPolicy,
    ) -> Option<ViewCommandIntent> {
        let value = self
            .views
            .record_on_commit(ok, t, rev, name, payload, replay)?;
        self.view_event(8, value.command_seq, &value.command_name);
        Some(value)
    }
    pub fn acknowledge_view_mount(
        &mut self,
        t: ViewIncarnation,
        rev: u64,
    ) -> Vec<ViewCommandIntent> {
        let items = self.views.acknowledge_mount_revision(t, rev);
        for v in &items {
            self.view_event(9, v.command_seq, &v.command_name);
        }
        items
    }
    pub fn retire_view(&mut self, t: ViewIncarnation) -> Vec<DiscardedViewCommand> {
        let items = self.views.retire_incarnation(t);
        for v in &items {
            self.view_event(10, v.command_seq, &v.command_name);
        }
        items
    }
    pub fn advance_generation(&mut self) {
        self.import_fields();
        let next = self
            .session
            .call(107, &[u64::from(!cfg!(debug_assertions))]);
        if cfg!(debug_assertions) && next == 0 {
            panic!("attempt to add with overflow");
        }
        self.generation = next;
    }
    pub fn destroy(&mut self, reg: &mut HostCoordinatorRegistry) -> Vec<HandleId> {
        self.import_fields();
        self.lease_transaction(reg, 108, &[self.session_id]);
        let ids = self.handles.destroy_session(self.session_id);
        self.sync_events(None);
        ids
    }
    pub fn is_destroyed(&self) -> bool {
        self.session.get(1, 4) != 0
    }
    pub fn pending_call_count(&self) -> usize {
        self.session.count(92)
    }
    fn context(&self, p: u64) -> CallContext {
        let k = &self.session;
        let ctx = k.get(p, 4);
        let flags = k.get(ctx, 3);
        use CallOrigin::*;
        CallContext {
            session_id: k.get(ctx, 0),
            generation: k.get(ctx, 1),
            owner: k.get(ctx, 2),
            request_id: k.get(p, 0),
            origin: [App, UserGesture, Tool, SystemWake, Internal][(flags & 7) as usize],
            user_activation: k.get(ctx, 4) != 0,
            foreground: k.get(ctx, 5) != 0,
            parent_lease: (flags & 8 != 0).then(|| LeaseId(k.get(ctx, 6))),
            presentation_id: (flags & 16 != 0).then(|| k.get(ctx, 7)),
        }
    }
    pub fn pending_call(&self, req: u64) -> Option<&PendingCall> {
        let k = &self.session;
        self.calls.get(k, 92, req, |p| {
            let pkg = k.get(p, 6);
            let lease = k.get(p, 3);
            let durable = k.get(p, 5);
            PendingCall {
                context: self.context(p),
                package_id: k.text(pkg),
                provider: k.text(k.get(k.first(85, pkg), 1)),
                operation: k.text(k.get(p, 7)),
                args: k.arguments_at(p),
                lease: (lease != 0).then_some(LeaseId(lease)),
                durable_op_id: (durable != 0).then_some(durable),
            }
        })
    }
    pub fn holds_grant(&self, req: u64, lease: LeaseId) -> bool {
        self.session.call(111, &[req, lease.0]) != 0
    }
    fn sync_events(&mut self, error: Option<String>) {
        let k = &self.session;
        let detail = error.as_deref().map_or(0, |s| k.name(s));
        assert_eq!(k.call(130, &[detail]), 1);
        self.calls.reset();
        self.events.take();
    }
    pub fn trace(&self) -> &[DoorTraceEvent] {
        let k = &self.session;
        let count = k.call(132, &[]);
        self.events
            .get_or_init(|| (0..count).map(|p| self.trace_entry(p)).collect())
    }
    fn trace_entry(&self, p: u64) -> DoorTraceEvent {
        use DoorTraceEvent::*;
        let k = &self.session;
        let field = |c| k.call(138, &[p, c]);
        let id = field(1);
        let pkg = || k.text(field(2));
        let name = || k.text(field(3));
        let extra = field(4);
        let authority = || CallbackAuthority {
            session_id: field(2),
            generation: extra,
            owner: field(5),
            request_id: id,
            lease_id: (field(7) != 0).then(|| LeaseId(field(6))),
        };
        match field(0) {
            1 => CallAdmitted {
                request_id: id,
                package_id: pkg(),
                operation: name(),
                binding: binding(extra & 3),
                inherited_lease: extra & 4 != 0,
            },
            2 => CallRefused {
                request_id: id,
                package_id: pkg(),
                operation: name(),
                error: k.text(field(5)),
            },
            3 => CallCompleted {
                request_id: id,
                package_id: pkg(),
                operation: name(),
            },
            4 => CallCancelled { request_id: id },
            5 => CallbackInvoked {
                authority: authority(),
                callback_name: name(),
            },
            6 => CallbackDroppedStale {
                authority: authority(),
                callback_name: name(),
            },
            7 => Published {
                package_id: pkg(),
                name: name(),
            },
            8 => ViewCommandRecorded {
                command_seq: id,
                command_name: name(),
            },
            9 => ViewCommandDelivered {
                command_seq: id,
                command_name: name(),
            },
            10 => ViewCommandDiscarded {
                command_seq: id,
                command_name: name(),
            },
            11 => DurableIssued {
                operation_id: id,
                idempotency_key: reason(27, field(5), 0, &pkg(), &name(), ""),
                recovery: if extra == 1 {
                    Recovery::Idempotent
                } else {
                    Recovery::Unknown
                },
            },
            12 => DurableSettled {
                operation_id: id,
                ok: extra != 0,
            },
            13 => ActivationDeferredPrewarm {
                package_id: pkg(),
                root_id: name(),
            },
            14 => ActivationStarted {
                package_id: pkg(),
                root_id: name(),
            },
            15 => BusyStarted {
                token: id,
                label: name(),
            },
            16 => BusyEnded { token: id },
            17 => SessionDestroyed { session_id: id },
            _ => unreachable!(),
        }
    }
}
