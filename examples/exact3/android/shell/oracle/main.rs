mod lifecycle;
mod input;
mod post;
mod view;
mod clock;
fn main() {
    clock::emit(); view::emit(); post::emit(); input::emit(); lifecycle::emit();
}
