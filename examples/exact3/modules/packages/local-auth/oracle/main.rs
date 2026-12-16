use exact_pkg_local_auth::*;
fn main() {
    // The descriptor must remain the first line.
    println!("{}", serde_json::to_string(&schema()).unwrap());
    exercise();
    for bio in [
        BiometricStrength::None,
        BiometricStrength::WeakClass2,
        BiometricStrength::StrongClass3,
    ] {
        for pass in [false, true] {
            for env in [
                EvaluationEnvironment::Device,
                EvaluationEnvironment::Simulator,
            ] {
                let c = LocalAuthCapabilities::evaluate(bio, pass, env);
                println!(
                    "la_capable(strength: {},passcode: {pass},simulator: {})=={}",
                    bio as u32,
                    env == EvaluationEnvironment::Simulator,
                    c.can_protect_secrets
                );
            }
        }
    }
}
use exact_secrets::desktop::{DesktopPlatform, OsStoreProbe, SecretScope};
use std::collections::BTreeMap;
use std::sync::Mutex;

struct MemOsBackend {
    entries: Mutex<BTreeMap<String, String>>,
}

impl MemOsBackend {
    fn new() -> Self {
        Self {
            entries: Mutex::new(BTreeMap::new()),
        }
    }
}

impl OsCredentialBackend for MemOsBackend {
    fn platform(&self) -> DesktopPlatform {
        DesktopPlatform::AppleKeychain
    }

    fn probe(&self) -> OsStoreProbe {
        OsStoreProbe::Available
    }

    fn read_target(&self, target_name: &str) -> Result<Option<String>, SecretStoreError> {
        Ok(self.entries.lock().unwrap().get(target_name).cloned())
    }

    fn write_target(&self, target_name: &str, value: Option<&str>) -> Result<(), SecretStoreError> {
        let mut map = self.entries.lock().unwrap();
        match value {
            Some(v) => {
                map.insert(target_name.into(), v.into());
            }
            None => {
                map.remove(target_name);
            }
        }
        Ok(())
    }
}

struct TestEvaluator {
    caps: LocalAuthCapabilities,
    prompt_ok: bool,
}

impl AuthEvaluator for TestEvaluator {
    fn capabilities(&self) -> LocalAuthCapabilities {
        self.caps.clone()
    }

    fn evaluate_prompt(
        &self,
        _reason: &str,
        _require_strong_for_secret: bool,
        _ctx: &CallContext,
    ) -> Result<(), LocalAuthError> {
        if self.prompt_ok {
            Ok(())
        } else {
            Err(LocalAuthError::UserCancelled)
        }
    }
}

fn fg_user_ctx() -> CallContext {
    CallContext {
        session_id: 1,
        generation: 1,
        owner: 1,
        request_id: 1,
        origin: CallOrigin::UserGesture,
        user_activation: true,
        foreground: true,
        parent_lease: None,
        presentation_id: None,
    }
}

fn memory_store() -> DesktopSecretStore<MemOsBackend> {
    DesktopSecretStore::new(
        SecretScope {
            app_id: "app.example".into(),
            drive_scope: Some("session-1".into()),
            app_group: None,
        },
        MemOsBackend::new(),
        None,
    )
    .unwrap()
}
use exact_module_door::{
    lease::HostCoordinatorRegistry, Binding, CallContext, CallOrigin, DoorError, ModuleDoor,
    PermissionState, SessionGrants,
};
use exact_module_schema::Target;
use exact_secrets::desktop::{DesktopSecretStore, OsCredentialBackend, SecretStoreError};
use native::*;
struct Edge(u32);
impl LocalAuthEdge for Edge {
    fn invalidate(&mut self) {
        self.0 = 4
    }
    fn is_invalidated(&self) -> bool {
        self.0 == 4
    }
}
impl AuthEvaluator for Edge {
    fn capabilities(&self) -> LocalAuthCapabilities {
        LocalAuthCapabilities::evaluate(
            BiometricStrength::StrongClass3,
            true,
            EvaluationEnvironment::Device,
        )
    }
    fn evaluate_prompt(&self, _: &str, _: bool, _: &CallContext) -> Result<(), LocalAuthError> {
        use LocalAuthError::*;
        Err(match self.0 {
            0 => return Ok(()),
            1 => ForegroundRequired,
            2 => UserActivationRequired,
            3 => WeakBiometryRefused,
            4 => UserCancelled,
            5 => BiometryLockedOut,
            6 => SecretUnavailable("x".into()),
            7 => Unavailable("x".into()),
            _ => NotFound,
        })
    }
}
fn exercise() {
    use LocalAuthError::*;
    let mut seed = 37u32;
    for i in 0..28 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut ctx = fg_user_ctx();
        ctx.foreground = i < 4 || seed & 1 != 0;
        ctx.user_activation = i < 4 || seed & 2 != 0;
        if i >= 4 && seed & 4 == 0 {
            ctx.origin = CallOrigin::App
        }
        let capable = i != 1;
        let ok = i != 2;
        let eval = TestEvaluator {
            caps: LocalAuthCapabilities::evaluate(
                if capable {
                    BiometricStrength::StrongClass3
                } else {
                    BiometricStrength::WeakClass2
                },
                capable,
                EvaluationEnvironment::Device,
            ),
            prompt_ok: ok,
        };
        let svc = LocalAuthService::new(eval, memory_store());
        let op = if i == 0 {
            1
        } else if i == 3 {
            3
        } else {
            2
        };
        let res = match op {
            1 => svc.authenticate("Unlock account", &ctx),
            2 => svc.protect_secret("k", "v", "Save", &ctx),
            _ => svc
                .unprotect_secret("refresh-key", "Read key", &ctx)
                .map(drop),
        };
        let tag = match res {
            Ok(()) => 0,
            Err(ForegroundRequired) => 1,
            Err(UserActivationRequired) => 2,
            Err(WeakBiometryRefused) => 3,
            Err(UserCancelled) => 4,
            Err(NotFound) => 8,
            _ => panic!(),
        };
        println!("la_trace(op: {op},fg: {},activation: {},gesture: {},protect: {capable},prompt: {},store: {})=={tag}",ctx.foreground,ctx.user_activation,ctx.origin==CallOrigin::UserGesture,if ok{0}else{4},if op==3{8}else{0});
    }
    for (i, reason) in [
        "Unlock your notes",
        "a",
        " ",
        " a",
        "a ",
        "é",
        "Unlock A",
        "Unlock B",
        "Unlock",
        "",
        "  ",
        "\t",
        "\u{3000}",
    ]
    .iter()
    .enumerate()
    {
        for code in 0..if i == 0 { 9 } else { 1 } {
            let mut grants = SessionGrants::default();
            grants.capabilities.insert("local-auth".into());
            let mut door =
                ModuleDoor::new(2, 1, Target::Ios, vec![schema()], grants, false).unwrap();
            door.bind_package(
                PACKAGE_ID,
                "default",
                Binding::Real,
                ["core".into()].into(),
                true,
                PermissionState::Granted,
            )
            .unwrap();
            let mut c = HostCoordinatorRegistry::default();
            let mut host = LocalAuthNativeHost::new(Edge(code));
            let answer = host.authenticate(&mut door, &mut c, 1, true, true, reason);
            let status = match answer {
                Ok(_) => 0,
                Err(DoorError::InvalidArgument { .. }) => 13,
                Err(DoorError::Custom {
                    code: label,
                    message,
                }) => {
                    println!("la_message(tag: {code},expected: b{message:?})");
                    assert!(message.ends_with(&label));
                    code
                }
                _ => panic!(),
            };
            let bytes = reason
                .as_bytes()
                .iter()
                .map(|b| format!("\\x{b:02x}"))
                .collect::<String>();
            println!(
                "la_attempt(reason: b\"{bytes}\",outcome: {code},count: {})=={status}",
                host.authenticated_count()
            );
        }
    }
    use exact_module_doubles::*;
    let env = StepEnv {
        now_ms: 0,
        target: Target::Ios,
        provider: "default".into(),
        grants: Default::default(),
        binding: Binding::Double,
    };
    let input = ReducerInput::Call {
        request_id: 1,
        operation: "authenticate".into(),
        args: Default::default(),
    };
    for count in [0, u64::MAX - 1, u64::MAX] {
        let mut state = LocalAuthReducer.initial_state();
        state.session["authenticatedCount"] = count.into();
        let result = std::panic::catch_unwind(|| LocalAuthReducer.step(&state, &input, &env));
        let next = match result {
            Ok((value, _)) => value.session["authenticatedCount"].as_u64().unwrap(),
            Err(payload) => {
                assert_eq!(count, u64::MAX);
                let message = payload
                    .downcast_ref::<&str>()
                    .copied()
                    .or_else(|| payload.downcast_ref::<String>().map(String::as_str));
                assert_eq!(message, Some("attempt to add with overflow"));
                0
            }
        };
        assert_eq!(next, count.wrapping_add(1));
        println!("la_increment({count})=={next}");
    }
    for name in ["authenticate", "canAuthenticate", "x"] {
        let state = LocalAuthReducer.initial_state();
        let (next, e) = LocalAuthReducer.step(
            &state,
            &ReducerInput::Call {
                request_id: 2,
                operation: name.into(),
                args: Default::default(),
            },
            &env,
        );
        let tag = if e.is_empty() {
            0
        } else if next == state {
            1
        } else {
            2
        };
        println!("la_reduce(call: true,name: b{name:?})=={tag}");
    }
}
