use exact_js_intl_catalogue::*;
use exact_js_intl_pack::{pack_base, PackFilter};
use icu_decimal::provider::*;
use icu_experimental::dimension::provider::percent::DecimalPercentV1;
use icu_list::provider::*;
use icu_plurals::provider::*;
use icu_provider::prelude::*;
use std::fmt::Write;

fn lit(bytes: &[u8]) -> String {
    let mut s = String::from("b\"");
    for b in bytes {
        write!(s, "\\x{b:02x}").unwrap();
    }
    s.push('"');
    s
}

fn raw(cat: &IntlCatalogue, info: DataMarkerInfo, locale: &str, attr: &str) -> String {
    let data_locale = locale.parse().unwrap();
    let mut req = DataRequest::default();
    req.id = DataIdentifierBorrowed::for_marker_attributes_and_locale(
        DataMarkerAttributes::try_from_str(attr).unwrap(),
        &data_locale,
    );
    let result = DynamicDataProvider::<BufferMarker>::load_data(cat.provider(), info, req).unwrap();
    lit(result.payload.get())
}

fn start(name: &str) {
    println!("\n@export_abi\npub fn test_intl_{name}() -> bool:\n\tfacets no_gc, fuel");
}
fn writer() {
    println!("\tvar work: FixedArray[u8, 1024]=fixed_new()\n\tvar aux: FixedArray[u8, 1024]=fixed_new()\n\tvar extra: FixedArray[u8, 1024]=fixed_new()\n\tvar dst: FixedArray[u8, 512]=fixed_new()");
}
fn answer(call: String, expected: &str) {
    println!("\tif {call}!={}: return false", expected.len());
    println!(
        "\treturn dst.as_slice().eq_at(0, {})",
        lit(expected.as_bytes())
    );
}

include!("render_parts/formatters.rs");
include!("render_parts/sessions.rs");
include!("render_parts/overrides.rs");
include!("render_parts/opening.rs");
include!("render_parts/dates.rs");
include!("render_parts/calendars.rs");
include!("render_parts/locales.rs");
include!("render_parts/cache.rs");
include!("render_parts/mutated.rs");

// Each family prints its own test functions; this order fixes
// vectors.txt, which check.sh compares byte for byte.
fn main() {
    let blob = pack_base(&PackFilter {
        locales: Some(&[
            "en-US", "fr", "de", "es", "zh", "zh-Hant", "tr", "ja", "ar", "hi", "ru", "pl", "pt-PT",
        ]),
        calendars: Some(&["gregory"]),
    })
    .unwrap();
    std::fs::write("pruned.bin", &blob).unwrap();
    let mut cat = IntlCatalogue::from_postcard(&blob).unwrap();
    formatters(&mut cat);
    sessions(&blob, &mut cat);
    numeric_overrides(&blob);
    opening(&mut cat);
    dates(&blob, &mut cat);
    calendars();
    plural_digits();
    locales();
    small_cache(&blob, &mut cat);
    mutated(&blob);
}
