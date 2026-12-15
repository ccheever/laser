// Only the generated ABI module contains unsafe declarations.
mod k {
    include!(env!("K_BINDINGS"));
}
pub mod native;
#[cfg(test)]
mod tests;
use exact_module_door::streams::HostClockMode;
use exact_module_doubles::{L1Reducer, ReducerEffect, ReducerInput, ReducerState, StepEnv};
use exact_module_schema::*;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value as Json};
pub const PACKAGE_ID: &str = "@exact/keyboard";
pub fn schema() -> ModuleSchema {
    let mut bytes = vec![0; k::kb_schema(&mut []).unwrap() as usize];
    assert_eq!(k::kb_schema(&mut bytes).unwrap() as usize, bytes.len());
    serde_json::from_slice(&bytes).unwrap()
}

fn text(tag: u32) -> String {
    let mut b = [0; 128];
    let n = k::kb_text(tag, &mut b).unwrap() as usize;
    String::from_utf8(b[..n].to_vec()).unwrap()
}
fn value(tag: u32) -> serde_json::Value {
    serde_json::from_str(&text(tag)).unwrap()
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum KeyboardCurve {
    Linear,
    EaseInOut,
    IosKeyboardSpring,
    AndroidImeDecelerate,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeyboardMetrics {
    pub visible: bool,
    pub height_px: u32,
    pub duration_ms: u32,
    pub curve: KeyboardCurve,
    pub focused_field_id: Option<String>,
}
pub struct KeyboardSession {
    words: [u64; 11],
    focus: Option<String>,
    items: Vec<String>,
}
impl KeyboardSession {
    pub fn new(mode: HostClockMode) -> Self {
        let mut s = Self {
            words: [0; 11],
            focus: None,
            items: vec![],
        };
        s.event(0, mode as u64, 0);
        s
    }
    fn event(&mut self, op: u32, now: u64, count: u32) -> bool {
        k::kb_session(&mut self.words, op, now, false, count, 0, 0, 0).unwrap()
    }
    pub fn push_metrics(&mut self, t: u64, m: KeyboardMetrics) -> bool {
        let ok = k::kb_session(
            &mut self.words,
            1,
            t,
            m.visible,
            m.height_px,
            m.duration_ms,
            m.curve as u32,
            m.focused_field_id.is_some() as u32,
        )
        .unwrap();
        if ok {
            self.focus = m.focused_field_id
        }
        ok
    }
    pub fn set_accessory_items(&mut self, items: Vec<String>) -> bool {
        let Ok(count) = u32::try_from(items.len()) else {
            return false;
        };
        let ok = self.event(3, 0, count);
        if ok {
            self.items = items
        }
        ok
    }
    pub fn accessory_items(&self) -> &[String] {
        &self.items[..usize::try_from(self.words[9]).unwrap()]
    }
    pub fn drain_on_frame(&mut self) -> Option<KeyboardMetrics> {
        if !self.event(2, 0, 0) {
            return None;
        }
        use KeyboardCurve::*;
        let w = self.words;
        Some(KeyboardMetrics {
            visible: w[4] != 0,
            height_px: u32::try_from(w[5]).unwrap(),
            duration_ms: u32::try_from(w[6]).unwrap(),
            curve: [Linear, EaseInOut, IosKeyboardSpring, AndroidImeDecelerate]
                [usize::try_from(w[7]).unwrap()],
            focused_field_id: if w[8] != 0 { self.focus.take() } else { None },
        })
    }
    pub fn destroy(&mut self) {
        if self.event(4, 0, 0) {
            self.focus = None;
            self.items.clear()
        }
    }
}
#[derive(Clone, Default)]
pub struct KeyboardReducer;
impl L1Reducer for KeyboardReducer {
    fn initial_state(&self) -> ReducerState {
        ReducerState {
            session: value(5),
            durable: value(10),
        }
    }
    fn step(
        &self,
        state: &ReducerState,
        input: &ReducerInput,
        _: &StepEnv,
    ) -> (ReducerState, Vec<ReducerEffect>) {
        let mut next = state.clone();
        let (kind, name, id, payload) = match input {
            ReducerInput::Call {
                operation,
                request_id,
                ..
            } => (1, operation.as_str(), *request_id, &Json::Null),
            ReducerInput::Stimulus { kind, payload } => (2, kind.as_str(), 0, payload),
            _ => (0, "", 0, &Json::Null),
        };
        let effect = match k::kb_reduce(kind, name.as_bytes()).unwrap() {
            1 => {
                for (key, v) in value(5).as_object().unwrap() {
                    next.session[key] = v.clone()
                }
                ReducerEffect::Reply {
                    request_id: id,
                    result: Ok(value(9)),
                }
            }
            2 => {
                next.session = payload.clone();
                ReducerEffect::EmitStream {
                    stream_name: text(4),
                    item: payload.clone(),
                }
            }
            _ => return (next, vec![]),
        };
        (next, vec![effect])
    }
}
