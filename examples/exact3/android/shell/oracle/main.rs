mod moves;
mod windows;
use exact_android_shell::{Input,KeySample,PadButtonSample,PadAxisSample,Phase};
mod events;
mod lifecycle;
mod input;
mod post;
mod view;
mod clock;
fn main() {
    clock::emit(); view::emit(); post::emit(); input::emit(); lifecycle::emit(); events::emit(); windows::emit(); moves::emit();
}
