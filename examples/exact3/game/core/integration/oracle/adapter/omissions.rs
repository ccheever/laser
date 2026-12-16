// The skip arm uses the original crate in this probe only. A correct
// answer without a successful foreign return must fail the observation.
use data::{DecodeError, Reader, Shape, Writer};
use exact_game_core::{self as stock, data, Data};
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
    bridges(&skip);
    calls!(Tick, "tick", u64::MAX);
    calls!(Player, "player", u8::MAX);
}

// The lead's chance and compact section bridges also enter this build.
extern crate self as exact_game_store;
use gc_root as gc;
pub use stock::Entity;
mod chance;
mod lz;
mod stock_chance;
mod stock_lz;

fn bridges(skip: &str) {
    let e = Entity {
        index: 4,
        generation: 7,
    };
    macro_rules! words {
        ($v:expr,$entry:literal) => {{
            let original = stock_chance::RollKey::words(&$v);
            let observed = if skip == $entry {
                original
            } else {
                chance::RollKey::words(&$v)
            };
            assert_eq!(observed, original);
            observed
        }};
    }
    let key = words!(e, "gc_entity_words");
    words!(12u64, "gc_roll_key_words_u64");
    words!("aim", "gc_name_words");
    let expected = stock_chance::roll(7, "aim", key, 20, 3);
    let got = if skip == "gc_clock_draw" {
        expected
    } else {
        chance::draw(7, 20, 0, key, 3, false, true, false, "aim")
    };
    assert_eq!(got, expected);
    let raw = [5u8; 4096];
    let compressed = stock_lz::compress(&raw).unwrap();
    assert_eq!(lz::compress(&raw).unwrap(), compressed);
    assert_eq!(
        lz::decompress(&compressed).unwrap(),
        stock_lz::decompress(&compressed).unwrap()
    );
}
