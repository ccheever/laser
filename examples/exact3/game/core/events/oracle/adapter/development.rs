use crate::{data, data::refusal::Fragment, events as k, InputEvent, InputKind};

pub const PREFIX: &str = "exact.dev/";
pub const DELIVERY: bool = !cfg!(any(debug_assertions, exact_game_development));

pub fn topic_reserved(topic: &str) -> bool {
    k::gc_development_topic_reserved(topic.as_bytes()).unwrap()
}
fn parts(event: &InputEvent) -> (u32, &[u8]) {
    match &event.kind {
        InputKind::Message(m) => (5, m.topic.as_bytes()),
        _ => (0, &[]),
    }
}
pub fn reserved(event: &InputEvent) -> bool {
    let (tag, topic) = parts(event);
    k::gc_development_reserved(tag, topic).unwrap()
}
pub fn capsule_input(event: &InputEvent) -> Result<(), Fragment> {
    let (tag, topic) = parts(event);
    match k::gc_development_capsule_input(tag, topic, DELIVERY).unwrap() {
        0 => Ok(()),
        760 => Err(delivery()),
        761 => Err(recording()),
        _ => unreachable!(),
    }
}
// The release wasm32 build carries only the code, as the original does.
// No stage of the check builds the Rust crate for wasm32.
#[cfg(all(target_arch = "wasm32", not(debug_assertions)))]
fn reason(_: u32, name: &'static str) -> Fragment {
    Fragment::delivery(name, vec![])
}
#[cfg(not(all(target_arch = "wasm32", not(debug_assertions))))]
fn reason(code: u32, name: &'static str) -> Fragment {
    let mut buf = [0; 128];
    let len = k::gc_development_reason(code, DELIVERY, &mut buf).unwrap() as usize;
    Fragment::new(
        String::from_utf8(buf[..len].to_vec()).unwrap(),
        name,
        vec![],
    )
}
pub(crate) fn delivery() -> Fragment {
    reason(760, "E0760")
}
pub(crate) fn recording() -> Fragment {
    reason(761, "E0761")
}

#[exact_game_derive::development_only]
pub use data::DevelopmentCommands;

#[exact_game_derive::development_only]
pub fn topic<T: DevelopmentCommands>() -> String {
    let mut bytes = vec![0; PREFIX.len() + T::NAME.len()];
    let n = k::gc_development_topic(T::NAME.as_bytes(), &mut bytes).unwrap();
    assert_eq!(n as usize, bytes.len());
    String::from_utf8(bytes).unwrap()
}

#[exact_game_derive::development_only]
pub fn event<T: DevelopmentCommands>(at: crate::Tick, command: T) -> InputEvent {
    let mut fields = data::Writer::event_fields(|kind, bits, dst| {
        k::gc_development_field(kind, bits, dst).unwrap() as usize
    });
    command.encode(&mut fields);
    let payload = fields.as_bytes();
    let size = k::gc_development_size(
        T::NAME.len().try_into().unwrap(),
        payload.len().try_into().unwrap(),
    )
    .unwrap();
    let mut buf = vec![0; size.try_into().unwrap()];
    let n = k::gc_development_event(at.0, T::NAME.as_bytes(), payload, &mut buf).unwrap();
    data::decode(&buf[..n as usize]).unwrap()
}

#[exact_game_derive::development_only]
impl crate::Input {
    pub fn development<'a, T: DevelopmentCommands + 'a>(
        &'a self,
    ) -> impl Iterator<Item = Result<T, data::DecodeError>> + 'a {
        let messages = self.messages();
        let mut topics = data::Writer::new();
        topics.len(messages.len());
        for m in messages {
            topics.str(&m.topic);
        }
        let mut indices = vec![0; messages.len()];
        let selected =
            k::gc_development_select(topics.as_bytes(), T::NAME.as_bytes(), &mut indices).unwrap();
        assert_eq!(selected.status, 0);
        indices.truncate(selected.length as usize);
        indices
            .into_iter()
            .map(move |i| messages[i as usize].value::<T>())
    }
}
