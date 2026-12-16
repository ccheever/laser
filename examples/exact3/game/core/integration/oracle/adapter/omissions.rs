// The skip arm uses the original crate in this probe only. A correct
// answer without a successful foreign return must fail the observation.
use exact_game_core::{self as stock, data, Data};
use data::{DecodeError, Reader, Shape, Writer};
include!("adapter.rs");

fn main() {
    let skip = std::env::args().nth(1).unwrap_or_default();
    macro_rules! calls {
        ($name:ident, $id:literal, $n:expr) => {{
            let x = $name($n);
            let original = stock::$name($n);
            let shown = if skip == "gc_integration_debug" {
                format!("{original:?}")
            } else {
                format!("{x:?}")
            };
            assert_eq!(shown, format!("{original:?}"));
            let expected = data::encode(&original);
            let bytes = if skip == concat!("gc_data_encode_", $id) {
                data::encode(&original)
            } else {
                data::encode(&x)
            };
            assert_eq!(bytes, expected);
            let mut r = Reader::new(&bytes);
            let word = if skip == concat!("gc_data_decode_", $id) {
                stock::$name::decode(&mut r).unwrap().0
            } else {
                $name::decode(&mut r).unwrap().0
            };
            assert_eq!(word, original.0);
            assert!(r.is_empty());
            let shape = if skip == concat!("gc_data_shape_", $id) {
                stock::$name::shape()
            } else {
                $name::shape()
            };
            assert!(shape == stock::$name::shape());
            let z = if skip == concat!("gc_integration_default_", $id) {
                stock::$name::default().0
            } else {
                $name::default().0
            };
            assert_eq!(z, stock::$name::default().0);
            let order = if skip == concat!("gc_integration_cmp_", $id) {
                original.cmp(&stock::$name(z))
            } else {
                x.cmp(&$name(z))
            };
            assert_eq!(order, original.cmp(&stock::$name(z)));
        }};
    }
    calls!(Tick, "tick", u64::MAX);
    calls!(Player, "player", u8::MAX);
}
