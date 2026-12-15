pub mod native;
#[cfg(all(test, target_os = "macos"))]
mod swift_tests;
#[cfg(test)]
mod tests;

use exact_module_doubles::{L1Reducer, ReducerEffect, ReducerInput, ReducerState, StepEnv};
use exact_module_schema::*;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value as Json};
use std::collections::BTreeMap;

pub const PACKAGE_ID: &str = "@exact/notifications";

/// The `local` slice's Android library manifest, declaring the receiver that posts a
/// delayed reminder when its alarm fires. An app linking `local` merges it into its
/// application manifest (`exact_module_schema::android::assemble_android_manifest`).
pub const ANDROID_MANIFEST_PATH: &str = "android/AndroidManifest.xml";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ApnsEnvironment {
    Sandbox,
    Production,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChannelConfig {
    pub id: String,
    pub name: String,
    pub importance: u8,
    pub sound: Option<String>,
    /// Indicates custom native hatches applied AFTER platform defaults.
    pub custom_hatches_applied: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum LocalTrigger {
    Immediate,
    AfterDelayMs { delay_ms: u64, repeats: bool },
    Calendar { hour: u8, minute: u8, repeats: bool },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LocalNotification {
    pub id: String,
    pub channel_id: String,
    pub title: String,
    pub body: String,
    pub trigger: LocalTrigger,
    pub attachment_uri: Option<String>,
    pub data: Json,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NotificationActionEvent {
    pub notification_id: String,
    pub action_id: String,
    pub foreground: bool,
    pub navigate: Option<String>,
    pub data: Json,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RemotePushPayload {
    pub id: String,
    pub content_available: bool,
    pub title: Option<String>,
    pub navigate: Option<String>,
    pub data: Json,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PushSubscription {
    pub token: String,
    pub apns_environment: Option<ApnsEnvironment>,
    pub vapid_public_key: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NotificationError {
    Destroyed,
    InvalidTrigger(String),
    InvalidChannel(String),
    PermissionDenied(String),
    InvalidTapUrl(String),
    InvalidVapidKey,
    NotSubscribed,
}

/// Cooperative delegate hook descriptor registered alongside embedder delegates
/// without replacing `UIApplication.delegate` or calling `class_addMethod` (LLP 1172.017 E2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CooperativeDelegateHook {
    pub hook_name: &'static str,
    pub cooperative_only: bool,
}

pub const COOPERATIVE_HOOKS: &[CooperativeDelegateHook] = &[
    CooperativeDelegateHook {
        hook_name: "userNotificationCenter:willPresentNotification",
        cooperative_only: true,
    },
    CooperativeDelegateHook {
        hook_name: "userNotificationCenter:didReceiveNotificationResponse",
        cooperative_only: true,
    },
    CooperativeDelegateHook {
        hook_name: "application:didReceiveRemoteNotification:fetchCompletionHandler",
        cooperative_only: true,
    },
];
#[derive(Clone, Default)]
pub struct NotificationsReducer;
mod k;
mod store;
use store::{bytes, Indexed, Stream};
fn json_bytes(x: &impl Serialize) -> Vec<u8> {
    serde_json::to_vec(x).unwrap()
}
fn check(
    op: u32,
    dead: bool,
    a: &str,
    b: &str,
    x: u64,
    y: u64,
    flag: bool,
) -> Result<(), NotificationError> {
    use NotificationError::*;
    Err(
        match k::nt_check(op, dead, a.as_bytes(), b.as_bytes(), x, y, flag).unwrap() {
            0 => return Ok(()),
            1 => Destroyed,
            2 => InvalidChannel("channel requires non-empty id/name and importance 0..=5".into()),
            3 => InvalidChannel(format!("unknown channel {b}")),
            4 => InvalidTrigger("repeating delay trigger must be >= 60_000 ms".into()),
            5 => InvalidTrigger("calendar trigger hour/minute out of range".into()),
            6 => InvalidVapidKey,
            7 => NotSubscribed,
            8 => InvalidTrigger("reminder id must be 1..=128 non-empty bytes".into()),
            _ => unreachable!(),
        },
    )
}
pub struct NotificationCenterCore {
    destroyed: bool,
    channels: Indexed<ChannelConfig>,
    delivered: Indexed<LocalNotification>,
    subscription: Indexed<PushSubscription>,
    actions: Stream,
    wakes: Stream,
}
impl Default for NotificationCenterCore {
    fn default() -> Self {
        let mut c = Self {
            destroyed: false,
            channels: Default::default(),
            delivered: Default::default(),
            subscription: Default::default(),
            actions: Default::default(),
            wakes: Default::default(),
        };
        c.upsert_channel("default", "Default", 3, None, false)
            .unwrap();
        c
    }
}
impl NotificationCenterCore {
    pub fn upsert_channel(
        &mut self,
        id: &str,
        name: &str,
        importance: u8,
        sound: Option<String>,
        apply_hatch: bool,
    ) -> Result<&ChannelConfig, NotificationError> {
        check(1, self.destroyed, id, name, importance.into(), 0, false)?;
        let c = ChannelConfig {
            id: id.into(),
            name: name.into(),
            importance,
            sound,
            custom_hatches_applied: apply_hatch,
        };
        Ok(self.channels.put(id.as_bytes(), c))
    }
    pub fn schedule_local(&mut self, n: LocalNotification) -> Result<(), NotificationError> {
        let (kind, x, y) = match n.trigger {
            LocalTrigger::Immediate => ("", 0, 0),
            LocalTrigger::AfterDelayMs { delay_ms, repeats } => {
                (if repeats { "repeat" } else { "delay" }, delay_ms, 0)
            }
            LocalTrigger::Calendar { hour, minute, .. } => ("calendar", hour.into(), minute.into()),
        };
        check(
            2,
            self.destroyed,
            kind,
            &n.channel_id,
            x,
            y,
            self.channels.get(n.channel_id.as_bytes()).is_some(),
        )?;
        self.delivered.put(n.id.clone().as_bytes(), n);
        Ok(())
    }
    pub fn delivered_ids(&self) -> Vec<String> {
        self.delivered
            .keys()
            .into_iter()
            .map(|x| String::from_utf8(x).unwrap())
            .collect()
    }
    pub fn clear_delivered(&mut self, id: &str) -> bool {
        self.delivered.remove(id.as_bytes()).is_some()
    }
    pub fn subscribe_push(
        &mut self,
        token: &str,
        apns_environment: Option<ApnsEnvironment>,
        vapid_public_key: Option<String>,
    ) -> Result<PushSubscription, NotificationError> {
        check(
            3,
            self.destroyed,
            vapid_public_key.as_deref().unwrap_or_default(),
            "",
            0,
            0,
            vapid_public_key.is_some(),
        )?;
        let sub = PushSubscription {
            token: token.into(),
            apns_environment,
            vapid_public_key,
        };
        Ok(self.subscription.put(&[], sub).clone())
    }
    pub fn unsubscribe_push(&mut self) -> Result<(), NotificationError> {
        check(
            4,
            self.destroyed,
            "",
            "",
            0,
            0,
            self.subscription.remove(&[]).is_some(),
        )
    }
    pub fn handle_tap_or_action(
        &mut self,
        event: NotificationActionEvent,
    ) -> Result<(), NotificationError> {
        check(0, self.destroyed, "", "", 0, 0, false)?;
        self.actions.push(action_stream_item(&event));
        Ok(())
    }
    pub fn receive_remote_push(&mut self, p: RemotePushPayload) -> Result<bool, NotificationError> {
        check(0, self.destroyed, "", "", 0, 0, false)?;
        let route = k::nt_transition(1, p.content_available, false).unwrap();
        if route == 1 {
            let keys = bytes(|d| k::nt_layout(1, d).unwrap());
            let data = [
                Json::from(p.id),
                Json::from(p.content_available),
                Json::from(p.title),
                Json::from(p.navigate),
                p.data,
            ];
            self.wakes.push(Json::Object(
                store::fields(&keys)
                    .map(|s| std::str::from_utf8(s).unwrap().to_string())
                    .zip(data)
                    .collect(),
            ));
        } else {
            let local = LocalNotification {
                id: p.id,
                channel_id: "default".into(),
                title: p.title.unwrap_or_default(),
                body: String::new(),
                trigger: LocalTrigger::Immediate,
                attachment_uri: None,
                data: p.data,
            };
            self.delivered.put(local.id.clone().as_bytes(), local);
        }
        Ok(route == 1)
    }
    pub fn drain_actions(&mut self) -> Vec<Json> {
        self.actions.drain()
    }
    pub fn drain_silent_wakes(&mut self) -> Vec<Json> {
        self.wakes.drain()
    }
    pub fn destroy(&mut self) {
        let mask = k::nt_transition(3, false, false).unwrap();
        self.destroyed = mask & 16 != 0;
        if mask & 32 != 0 {
            self.subscription.clear();
            self.actions.close();
            self.wakes.close();
        }
    }
}
pub fn action_stream_item(e: &NotificationActionEvent) -> Json {
    let data = json_bytes(&e.data);
    let result = bytes(|d| {
        k::nt_action(
            e.notification_id.as_bytes(),
            e.action_id.as_bytes(),
            e.foreground,
            e.navigate.is_some(),
            e.navigate.as_deref().unwrap_or_default().as_bytes(),
            &data,
            d,
        )
        .unwrap()
    });
    Json::String(String::from_utf8(result).unwrap())
}
pub fn schema() -> ModuleSchema {
    serde_json::from_slice(&bytes(|d| k::nt_schema(d).unwrap())).unwrap()
}
fn reduce(code: u32, state: &[u8], id: &[u8]) -> Json {
    serde_json::from_slice(&bytes(|d| k::nt_reduce(code, state, id, d).unwrap())).unwrap()
}
impl L1Reducer for NotificationsReducer {
    fn initial_state(&self) -> ReducerState {
        let mut v = reduce(0, &[], &[]);
        ReducerState {
            session: v[0].take(),
            durable: v[1].take(),
        }
    }
    fn step(
        &self,
        state: &ReducerState,
        input: &ReducerInput,
        _: &StepEnv,
    ) -> (ReducerState, Vec<ReducerEffect>) {
        let mut next = state.clone();
        let mut effects = vec![];
        match input {
            ReducerInput::Call {
                request_id,
                operation,
                args,
            } => {
                let op = k::nt_operation(operation.as_bytes(), false, false).unwrap();
                if op == 1 {
                    if let (Some(arr), Some(id)) =
                        (next.durable["scheduled"].as_array_mut(), args.get("id"))
                    {
                        let mut index = [0, u64::try_from(arr.len()).unwrap()];
                        let slot = k::nt_fifo(&mut index, 1).unwrap();
                        arr.insert(usize::try_from(slot).unwrap() - 1, id.clone());
                    }
                    effects.push(ReducerEffect::Reply {
                        request_id: *request_id,
                        result: Ok(Json::Null),
                    });
                } else if op != 0 {
                    let mut v = reduce(op, &[], &[]);
                    next.session["subscribed"] = v[0].take();
                    effects.push(ReducerEffect::Reply {
                        request_id: *request_id,
                        result: Ok(v[1].take()),
                    });
                }
            }
            ReducerInput::Stimulus { kind, payload }
                if k::nt_operation(kind.as_bytes(), false, true).unwrap() == 4 =>
            {
                if let Some(e) = action_record(payload) {
                    effects.push(ReducerEffect::EmitStream {
                        stream_name: kind.clone(),
                        item: action_stream_item(&e),
                    });
                }
            }
            _ => {}
        }
        (next, effects)
    }
}

fn action_record(v: &Json) -> Option<NotificationActionEvent> {
    let keys = bytes(|d| k::nt_layout(2, d).unwrap());
    let loan = store::fields(&keys)
        .enumerate()
        .map(|(i, key)| match v {
            Json::Array(a) => a.get(i),
            _ => v.get(std::str::from_utf8(key).unwrap()),
        })
        .collect::<Vec<_>>();
    let tags = loan
        .iter()
        .map(|x| match x {
            None => 0,
            Some(Json::Null) => 1,
            Some(Json::String(_)) => 2,
            Some(Json::Bool(_)) => 3,
            _ => 4,
        })
        .collect::<Vec<_>>();
    if !k::nt_payload(
        &tags,
        v.is_array(),
        v.as_array().map_or(0, |a| u64::try_from(a.len()).unwrap()),
    )
    .unwrap()
    {
        return None;
    }
    Some(NotificationActionEvent {
        notification_id: loan[0]?.as_str()?.into(),
        action_id: loan[1]?.as_str()?.into(),
        foreground: loan[2]?.as_bool()?,
        navigate: loan[3].and_then(Json::as_str).map(String::from),
        data: loan[4]?.clone(),
    })
}
