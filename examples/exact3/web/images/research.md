# Image port study

GIF borrows input synchronously and returns a packed optional pair.
The first replay takes the original private decoder and its fixture
constructors straight from img_dims.rs. It checks GIF prefixes and
rejects the one-byte offset mutation. The other formats and policy
remain Rust at this checkpoint. The benchmark will cover the full decoder.
