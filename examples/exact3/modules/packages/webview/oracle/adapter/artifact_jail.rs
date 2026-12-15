use super::{add_name, frames, k::*, loan, low_word, strings};

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub const MAX_ARTIFACT_EVENT_BYTES: usize = 4_096;
pub const MAX_VIEWPORT_HEIGHT_FRACTION: f32 = 0.60;
pub const MIN_RESIZE_INTERVAL_MS: u64 = 100;
pub const MAX_EVENTS_PER_WINDOW: u32 = 10;

pub const ARTIFACT_SANDBOX_CSP: &str = "default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; img-src data:image/png data:image/jpeg data:image/webp data:image/gif; font-src data:; connect-src 'none'; frame-src 'none'; object-src 'none'; base-uri 'none'; form-action 'none'";

pub const IOS_WK_BLOCK_ALL_RULE_LIST_JSON: &str =
    r#"[{"trigger":{"url-filter":".*"},"action":{"type":"block"}}]"#;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SheetDetent {
    Medium,
    Large,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ArtifactJailError {
    InvalidSandboxOrigin,
    SameOriginRefused,
    ForbiddenSandboxToken(String),
    NavigationRefused(String),
    NetworkEgressBlocked(String),
    NonMainFrameRefused,
    SpoofedMessageSource,
    MissingUserGesture,
    PayloadTooLarge,
    RateLimited,
    DisallowedAction(String),
    UnsafeFormaCssVar(String),
    ResizeLoopSuppressed,
    QuarantinedAfterCrash,
    InlineRowWebViewForbidden,
    AndroidUnsafeApiEnabled(&'static str),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WebIframeJailConfig {
    pub parent_origin: String,
    pub sandbox_origin: String,
    pub sandbox_attr: String,
    pub referrer_policy: String,
    pub allow_attr: String,
    pub csp: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IosWkWebViewJail {
    pub non_persistent_data_store: bool,
    pub base_url_is_nil: bool,
    pub injected_meta_csp: String,
    pub content_rule_list_json: String,
    pub js_can_open_windows: bool,
    pub allows_link_preview: bool,
    pub inline_media_enabled: bool,
    pub quarantined: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AndroidWebViewJail {
    pub synthetic_origin: String,
    pub document_url: String,
    pub renderer_priority_bound: bool,
    pub allow_file_access: bool,
    pub allow_content_access: bool,
    pub dom_storage_enabled: bool,
    pub database_enabled: bool,
    pub geolocation_enabled: bool,
    pub support_multiple_windows: bool,
    pub javascript_interface_count: usize,
    pub web_message_allowed_origins: Vec<String>,
    pub quarantined: bool,
}

#[derive(Clone, Debug)]
pub struct ArtifactSessionController {
    pub allowed_actions: BTreeSet<String>,
    pub active_sheet_artifact_id: Option<String>,
    pub active_detent: Option<SheetDetent>,
    pub viewport_height_px: f32,
    pub last_resize_ms: Option<u64>,
    pub clamped_height_px: f32,
    pub events_in_window: u32,
    pub forma_vars: BTreeMap<String, String>,
    pub attribution_label: String,
}

use ArtifactJailError::*;
type Jail<T = ()> = Result<T, ArtifactJailError>;
fn default_str(i: u32) -> String {
    let mut dst = loan(512);
    let n = wv_defaults(i, &mut dst).unwrap();
    assert!(n > 0);
    dst.truncate(usize::try_from(n).unwrap());
    String::from_utf8(dst).unwrap()
}
fn status(code: u32, arg: &str) -> Jail {
    Err(match code {
        0 => return Ok(()),
        1 => InvalidSandboxOrigin,
        2 => SameOriginRefused,
        3 => ForbiddenSandboxToken(arg.into()),
        4 => NavigationRefused(arg.into()),
        5 => NetworkEgressBlocked(arg.into()),
        6 => NonMainFrameRefused,
        7 => SpoofedMessageSource,
        8 => MissingUserGesture,
        9 => PayloadTooLarge,
        10 => RateLimited,
        11 => DisallowedAction(arg.into()),
        12 => UnsafeFormaCssVar(arg.into()),
        13 => ResizeLoopSuppressed,
        14 => QuarantinedAfterCrash,
        15 => InlineRowWebViewForbidden,
        17 => ForbiddenSandboxToken("referrerpolicy/allow".into()),
        20..=27 => AndroidUnsafeApiEnabled(
            [
                "renderer_priority_bound",
                "allowFileAccess",
                "allowContentAccess",
                "domStorageEnabled",
                "databaseEnabled",
                "geolocationEnabled",
                "supportMultipleWindows",
                "@JavascriptInterface",
            ][(code - 20) as usize],
        ),
        254 => panic!("invalid resize clamp interval"),
        _ => panic!("invalid jail ABI code {code}"),
    })
}
impl WebIframeJailConfig {
    pub fn hardened(parent_origin: &str, sandbox_origin: &str) -> Jail<Self> {
        let cfg = Self {
            parent_origin: parent_origin.into(),
            sandbox_origin: sandbox_origin.into(),
            sandbox_attr: default_str(2),
            referrer_policy: default_str(3),
            allow_attr: String::new(),
            csp: default_str(0),
        };
        cfg.validate()?;
        Ok(cfg)
    }
    pub fn validate(&self) -> Jail {
        let code = wv_iframe(
            self.parent_origin.as_bytes(),
            self.sandbox_origin.as_bytes(),
            self.sandbox_attr.as_bytes(),
            self.referrer_policy.as_bytes(),
            self.allow_attr.as_bytes(),
            self.csp.as_bytes(),
        )
        .unwrap();
        status(
            code,
            if code == 5 {
                "weak csp"
            } else {
                &self.sandbox_attr
            },
        )
    }
    pub fn verify_post_message(&self, source: bool) -> Jail {
        status(wv_source(source).unwrap(), "")
    }
}

impl IosWkWebViewJail {
    pub fn hardened() -> Self {
        let f = wv_defaults(5, &mut []).unwrap();
        Self {
            non_persistent_data_store: f & 1 != 0,
            base_url_is_nil: f & 2 != 0,
            injected_meta_csp: default_str(0),
            content_rule_list_json: default_str(1),
            js_can_open_windows: f & 4 != 0,
            allows_link_preview: f & 8 != 0,
            inline_media_enabled: f & 16 != 0,
            quarantined: f & 32 != 0,
        }
    }
    pub fn decide_policy_for_navigation(&self, url: &str) -> Jail {
        status(
            wv_ios(0, self.quarantined, false, url.as_bytes()).unwrap(),
            url,
        )
    }
    pub fn allow_subresource(&self, url: &str) -> Jail {
        status(
            wv_ios(1, self.quarantined, false, url.as_bytes()).unwrap(),
            url,
        )
    }
    pub fn verify_script_message(&self, main: bool) -> Jail {
        status(wv_ios(2, self.quarantined, main, &[]).unwrap(), "")
    }
    pub fn on_web_content_process_terminated(&mut self) {
        self.quarantined = wv_ios(3, self.quarantined, false, &[]).unwrap() != 0;
    }
}
impl AndroidWebViewJail {
    pub fn hardened(nonce: &str) -> Jail<Self> {
        let mut buf = loan(nonce.len() + 48);
        let r = wv_android(nonce.as_bytes(), &mut buf).unwrap();
        if r < 0 {
            return Err(InvalidSandboxOrigin);
        }
        buf.truncate(low_word(r) as usize);
        let document_url = String::from_utf8(buf).unwrap();
        let synthetic_origin = document_url[..(r >> 32) as usize].to_owned();
        let f = wv_defaults(6, &mut []).unwrap();
        Ok(Self {
            web_message_allowed_origins: vec![synthetic_origin.clone()],
            synthetic_origin,
            document_url,
            renderer_priority_bound: f & 1 != 0,
            allow_file_access: f & 2 != 0,
            allow_content_access: f & 4 != 0,
            dom_storage_enabled: f & 8 != 0,
            database_enabled: f & 16 != 0,
            geolocation_enabled: f & 32 != 0,
            support_multiple_windows: f & 64 != 0,
            javascript_interface_count: (f >> 8) as usize,
            quarantined: f & 128 != 0,
        })
    }
    pub fn validate_settings(&self) -> Jail {
        let f = [
            self.renderer_priority_bound,
            self.allow_file_access,
            self.allow_content_access,
            self.dom_storage_enabled,
            self.database_enabled,
            self.geolocation_enabled,
            self.support_multiple_windows,
        ]
        .into_iter()
        .enumerate()
        .fold(0, |v, (i, b)| v | ((b as u32) << i));
        status(
            wv_settings(
                f,
                u64::try_from(self.javascript_interface_count).unwrap(),
                self.synthetic_origin.as_bytes(),
                &frames(&self.web_message_allowed_origins),
            )
            .unwrap(),
            "",
        )
    }
    pub fn should_intercept_request(&self, url: &str) -> u16 {
        wv_intercept(
            0,
            self.quarantined,
            self.document_url.as_bytes(),
            url.as_bytes(),
        )
        .unwrap()
        .try_into()
        .unwrap()
    }
    pub fn should_override_url_loading(&self, url: &str) -> bool {
        wv_intercept(1, self.quarantined, &[], url.as_bytes()).unwrap() != 0
    }
    pub fn verify_web_message_origin(&self, origin: &str) -> Jail {
        status(
            wv_intercept(
                2,
                self.quarantined,
                self.synthetic_origin.as_bytes(),
                origin.as_bytes(),
            )
            .unwrap(),
            "",
        )
    }
    pub fn on_render_process_gone(&mut self) {
        self.quarantined = wv_intercept(3, self.quarantined, &[], &[]).unwrap() != 0;
    }
}

impl ArtifactSessionController {
    fn state(&self) -> [u64; 6] {
        [
            self.viewport_height_px.to_bits() as u64,
            self.clamped_height_px.to_bits() as u64,
            self.active_detent.map_or(0, |v| v as u64 + 1),
            self.last_resize_ms.is_some() as u64,
            self.last_resize_ms.unwrap_or(0),
            self.events_in_window as u64,
        ]
    }
    pub fn new(height: f32, allowed: impl IntoIterator<Item = String>) -> Self {
        let mut s = [0; 6];
        status(wv_sheet(0, 0, height, &mut s).unwrap(), "").unwrap();
        let mut actions = vec![];
        for name in allowed {
            add_name(&mut actions, &name, true, false)
        }
        Self {
            allowed_actions: strings(&actions).into_iter().collect(),
            active_sheet_artifact_id: None,
            active_detent: None,
            viewport_height_px: f32::from_bits(u32::try_from(s[0]).unwrap()),
            last_resize_ms: None,
            clamped_height_px: f32::from_bits(u32::try_from(s[1]).unwrap()),
            events_in_window: u32::try_from(s[5]).unwrap(),
            forma_vars: BTreeMap::new(),
            attribution_label: default_str(4),
        }
    }
    pub fn live_in_row_webviews(&self) -> usize {
        wv_sheet(3, 0, 0.0, &mut []).unwrap() as usize
    }
    pub fn attempt_mount_in_chat_row(&self) -> Jail {
        status(wv_sheet(4, 0, 0.0, &mut []).unwrap(), "")
    }
    fn sheet(&mut self, op: u32, id: Option<String>, detent: u32) {
        let mut s = self.state();
        status(wv_sheet(op, detent, 0.0, &mut s).unwrap(), "").unwrap();
        let id = id.as_deref().unwrap_or_default();
        let mut dst = loan(id.len() + 4);
        let n = wv_sheet_id(u32::try_from(s[2]).unwrap(), id.as_bytes(), &mut dst).unwrap();
        self.active_sheet_artifact_id = strings(&dst[..usize::try_from(n).unwrap()]).pop();
        self.active_detent = match s[2] {
            0 => None,
            1 => Some(SheetDetent::Medium),
            2 => Some(SheetDetent::Large),
            _ => unreachable!(),
        };
        self.last_resize_ms = (s[3] != 0).then_some(s[4]);
        self.events_in_window = u32::try_from(s[5]).unwrap();
    }
    pub fn open_detent_sheet(&mut self, id: impl Into<String>, detent: SheetDetent) {
        self.sheet(1, Some(id.into()), detent as u32 + 1)
    }
    pub fn dismiss_sheet(&mut self) {
        self.sheet(2, None, 0)
    }
    pub fn inject_forma_css_var(&mut self, name: &str, value: &str) -> Jail {
        let rows = frames(self.forma_vars.iter().flat_map(|(k, v)| [k, v]));
        let mut dst = loan(rows.len() + name.len() + value.len() + 8);
        let n = wv_style(&rows, name.as_bytes(), value.as_bytes(), &mut dst).unwrap();
        assert_ne!(n, -1);
        if n < 0 {
            dst.truncate(usize::try_from(-1 - n).unwrap());
            return Err(UnsafeFormaCssVar(String::from_utf8(dst).unwrap()));
        }
        self.forma_vars = strings(&dst[..usize::try_from(n).unwrap()])
            .chunks_exact(2)
            .map(|r| (r[0].clone(), r[1].clone()))
            .collect();
        Ok(())
    }
    pub fn handle_resize_request(&mut self, height: f32, now: u64) -> Jail<f32> {
        let mut s = self.state();
        status(wv_resize(height, now, &mut s).unwrap(), "")?;
        self.clamped_height_px = f32::from_bits(u32::try_from(s[1]).unwrap());
        self.last_resize_ms = (s[3] != 0).then_some(s[4]);
        Ok(self.clamped_height_px)
    }
    pub fn receive_widget_event(&mut self, action: &str, payload: &str, gesture: bool) -> Jail {
        let r = wv_event(
            &frames(&self.allowed_actions),
            action.as_bytes(),
            u64::try_from(payload.len()).unwrap(),
            gesture,
            self.events_in_window,
        )
        .unwrap();
        status(low_word(r), action)?;
        self.events_in_window = u32::try_from(r >> 32).unwrap();
        Ok(())
    }
}
