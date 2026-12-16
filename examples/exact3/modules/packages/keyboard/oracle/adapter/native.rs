use crate::{KeyboardCurve, KeyboardMetrics, KeyboardSession, PACKAGE_ID};
use exact_module_door::lease::{Admission, HostCoordinatorRegistry, LeaseId};
use exact_module_door::streams::HostClockMode;
use exact_module_door::{CallOrigin, DoorError, ModuleDoor};
use serde_json::Value as Json;
use std::collections::BTreeMap;

/// Thin host keyboard edge injected into `KeyboardNativeHost`.
pub trait KeyboardEdge: Send {
    fn dismiss_keyboard(&mut self, now_ms: u64) -> Result<(), String>;
    fn push_metrics(&mut self, now_ms: u64, metrics: KeyboardMetrics) -> bool;
    fn drain_on_frame(&mut self) -> Option<KeyboardMetrics>;
    fn set_accessory_items(&mut self, items: Vec<String>) -> bool;
    fn accessory_items(&self) -> &[String];
    fn destroy(&mut self);
    fn is_destroyed(&self) -> bool;
}
#[derive(Clone, Debug, PartialEq)]
pub enum HostReply {
    Done(Json),
    Pending { request_id: u64 },
}
use super::{k, text, value};
pub struct RealKeyboardEdge(KeyboardSession);
impl RealKeyboardEdge {
    pub fn new(mode: HostClockMode) -> Self {
        Self(KeyboardSession::new(mode))
    }
    pub fn dismiss_count(&self) -> u64 {
        self.0.words[10]
    }
}
impl KeyboardEdge for RealKeyboardEdge {
    fn dismiss_keyboard(&mut self, t: u64) -> Result<(), String> {
        if self.0.event(6, t, 0) {
            self.0.focus = None;
            Ok(())
        } else {
            Err(text(1))
        }
    }
    fn push_metrics(&mut self, t: u64, m: KeyboardMetrics) -> bool {
        self.0.push_metrics(t, m)
    }
    fn drain_on_frame(&mut self) -> Option<KeyboardMetrics> {
        self.0.drain_on_frame()
    }
    fn set_accessory_items(&mut self, v: Vec<String>) -> bool {
        self.0.set_accessory_items(v)
    }
    fn accessory_items(&self) -> &[String] {
        self.0.accessory_items()
    }
    fn destroy(&mut self) {
        self.0.destroy()
    }
    fn is_destroyed(&self) -> bool {
        k::kb_session(&mut self.0.words.clone(), 5, 0, false, 0, 0, 0, 0).unwrap()
    }
}
pub fn keyboard_metrics_json(m: &KeyboardMetrics) -> Json {
    let mut b = [0; 80];
    let n = k::kb_metrics(m.visible, m.height_px, m.duration_ms, &mut b).unwrap();
    serde_json::from_slice(&b[..n as usize]).unwrap()
}
type Reply = Result<Json, DoorError>;
type Wake = Vec<(u64, LeaseId)>;
// The ID slice includes its length and the new slot.
pub(super) fn slot_capacity(count: u64) -> Option<usize> {
    usize::try_from(u32::try_from(count).ok()?.checked_add(2)?).ok()
}
struct Slots<T> {
    ids: Vec<u64>,
    data: Vec<T>,
}
impl<T> Slots<T> {
    fn new() -> Self {
        Self {
            ids: vec![0],
            data: vec![],
        }
    }
    fn put(&mut self, id: u64, v: T) {
        self.ids.resize(
            slot_capacity(self.data.len().try_into().unwrap())
                .expect("keyboard replies exceed K capacity"),
            0,
        );
        let mut change = [0; 2];
        match k::kb_slots(&mut self.ids, id, true, &mut change).unwrap() {
            1 => self.data.push(v),
            2 => self.data[change[1] as usize] = v,
            _ => unreachable!(),
        }
    }
    fn take(&mut self, id: u64) -> Option<T> {
        let mut change = [0; 2];
        match k::kb_slots(&mut self.ids, id, false, &mut change).unwrap() {
            0 => None,
            3 => {
                self.data.swap(change[1] as usize, change[0] as usize - 1);
                self.data.pop()
            }
            _ => unreachable!(),
        }
    }
}
pub struct KeyboardNativeHost<E: KeyboardEdge = RealKeyboardEdge> {
    edge: E,
    host: [u64; 2],
    history: Vec<Json>,
    queued: Vec<u64>,
    resumed: Slots<Reply>,
}
impl KeyboardNativeHost<RealKeyboardEdge> {
    pub fn new_real(mode: HostClockMode) -> Self {
        Self::new(RealKeyboardEdge::new(mode))
    }
}
impl<E: KeyboardEdge> KeyboardNativeHost<E> {
    pub fn new(edge: E) -> Self {
        let mut host = [0; 2];
        k::kb_native(&mut host, 0, 0, false).unwrap();
        Self {
            edge,
            host,
            history: vec![],
            queued: vec![0],
            resumed: Slots::new(),
        }
    }
    pub fn edge(&self) -> &E {
        &self.edge
    }
    pub fn is_destroyed(&self) -> bool {
        self.edge.is_destroyed()
    }
    pub fn emitted_metrics(&self) -> &[Json] {
        &self.history[..usize::try_from(self.host[1]).unwrap()]
    }
    pub fn observe_metrics(&mut self, t: u64, m: KeyboardMetrics) -> bool {
        self.edge
            .push_metrics(k::kb_native(&mut self.host, 1, t, false).unwrap(), m)
    }
    pub fn on_display_frame(&mut self) -> Option<Json> {
        let m = self.edge.drain_on_frame();
        if k::kb_native(&mut self.host, 2, 0, m.is_some()).unwrap() == 0 {
            return None;
        }
        let v = keyboard_metrics_json(&m.unwrap());
        self.history.push(v.clone());
        Some(v)
    }
    pub fn set_accessory_items(&mut self, items: Vec<String>) -> bool {
        self.edge.set_accessory_items(items)
    }
    pub fn take_reply(&mut self, id: u64) -> Option<Reply> {
        self.resumed.take(id)
    }
    pub fn dismiss(
        &mut self,
        d: &mut ModuleDoor,
        c: &mut HostCoordinatorRegistry,
        owner: u64,
        f: bool,
    ) -> Result<HostReply, DoorError> {
        let (ctx, ad) = d.admit_call(
            c,
            PACKAGE_ID,
            &text(2),
            &BTreeMap::new(),
            owner,
            CallOrigin::App,
            false,
            f,
            false,
            None,
            None,
        )?;
        let id = ctx.request_id;
        if k::kb_native(&mut self.host, 3, 0, matches!(ad, Admission::Queued(_))).unwrap() == 2 {
            self.queued.resize(
                slot_capacity(self.queued[0]).expect("keyboard queue exceeds K capacity"),
                0,
            );
            assert_ne!(
                k::kb_slots(&mut self.queued, id, true, &mut [0; 2]).unwrap(),
                0
            );
            return Ok(HostReply::Pending { request_id: id });
        }
        let (r, w) = self.complete(d, c, id);
        for (key, v) in self.resume(d, c, w) {
            self.resumed.put(key, v)
        }
        r.map(HostReply::Done)
    }
    fn complete(
        &mut self,
        d: &mut ModuleDoor,
        c: &mut HostCoordinatorRegistry,
        id: u64,
    ) -> (Reply, Wake) {
        let wire = self.edge.dismiss_keyboard(self.host[0]).map(|_| value(9));
        let (result, w) = d.deliver_reply_waking(c, id, &wire);
        let tag = k::kb_native(&mut self.host, 4, wire.is_err() as u64, result.is_err()).unwrap();
        (
            match tag {
                3 => Err(result.unwrap_err()),
                4 => Err(DoorError::Custom {
                    code: wire.unwrap_err(),
                    message: text(3),
                }),
                5 => Ok(wire.unwrap()),
                _ => unreachable!(),
            },
            w,
        )
    }
    pub fn resume(
        &mut self,
        d: &mut ModuleDoor,
        c: &mut HostCoordinatorRegistry,
        w: Wake,
    ) -> Vec<(u64, Reply)> {
        let mut replies = vec![];
        let mut cursor = [0];
        let mut ids: Vec<_> = w.into_iter().map(|(id, _)| id).collect();
        while let Some(index) = k::kb_wake(&mut self.queued, &ids, &mut cursor)
            .unwrap()
            .checked_sub(1)
        {
            let id = ids[index as usize];
            let (v, more) = self.complete(d, c, id);
            ids.extend(more.into_iter().map(|(id, _)| id));
            replies.push((id, v));
        }
        replies
    }
    pub fn destroy(&mut self, d: &mut ModuleDoor, c: &mut HostCoordinatorRegistry) {
        if k::kb_native(&mut self.host, 5, 0, false).unwrap() == 6 {
            assert!(k::kb_close(&mut self.queued, &mut self.resumed.ids).unwrap());
            self.resumed.data.clear();
            self.edge.destroy();
            d.destroy(c);
        }
    }
    pub fn run_canonical_scenario(
        &mut self,
        d: &mut ModuleDoor,
        c: &mut HostCoordinatorRegistry,
    ) -> Result<(), DoorError> {
        for step in 0..6 {
            match k::kb_scenario(step).unwrap() {
                1 => {
                    self.set_accessory_items(vec![text(6), text(7)]);
                }
                2 => {
                    let mut m = [0; 6];
                    assert!(k::kb_fixture(&mut m).unwrap());
                    self.observe_metrics(
                        m[0].into(),
                        KeyboardMetrics {
                            visible: m[1] != 0,
                            height_px: m[2],
                            duration_ms: m[3],
                            curve: [
                                KeyboardCurve::Linear,
                                KeyboardCurve::EaseInOut,
                                KeyboardCurve::IosKeyboardSpring,
                                KeyboardCurve::AndroidImeDecelerate,
                            ][m[4] as usize],
                            focused_field_id: Some(text(m[5])),
                        },
                    );
                }
                3 => {
                    self.on_display_frame();
                }
                4 => {
                    self.dismiss(d, c, 1, true)?;
                }
                5 => self.destroy(d, c),
                _ => unreachable!(),
            }
        }
        Ok(())
    }
}
