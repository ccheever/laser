mod contacts;
mod moves;
mod windows;
use exact_android_shell::{Input, KeySample, PadAxisSample, PadButtonSample, Phase};
mod clock;
mod events;
mod input;
mod lifecycle;
mod post;
mod view;
fn main() {
    clock::emit();
    view::emit();
    post::emit();
    input::emit();
    lifecycle::emit();
    events::emit();
    windows::emit();
    moves::emit();
    contacts::emit();
}
