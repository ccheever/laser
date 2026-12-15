mod post;
mod view;
mod clock;
fn main() {
    clock::emit(); view::emit(); post::emit();
}
