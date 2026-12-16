// stdlib_round stdlib_min stdlib_max stdlib_parse_number stdlib_range_count stdlib_at_index stdlib_iso_date stdlib_iso_day stdlib_calendar_diff stdlib_wall_ms stdlib_format_time stdlib_space stdlib_length stdlib_trim stdlib_case
use exact_stdlib::{number::*, text::*, time::*};
#[test]
fn check_bindings() {
    assert_eq!(js_round(1.8), 2.);
    assert_eq!(js_max(1., 3.), 3.);
    assert_eq!(js_min(1., 3.), 1.);
    assert_eq!(parse_number("1"), Some(1.));
    assert_eq!(range_count(2.), Ok(2));
    assert_eq!(at_index(4, 2.), Some(2));
    assert_eq!(iso_date("1970-01-01"), Some((1970, 1, 1)));
    assert_eq!(iso_day("1970-01-01"), Some(0));
    assert_eq!(calendar_diff("1970-01-01", "1970-01-01", false), Some(0));
    assert_eq!(iso_day("1970-01-02"), Some(1));
    assert_eq!(calendar_diff("1970-01-01", "1971-01-01", false), Some(1));
    assert_eq!(wall_ms(1., 0.), Some(1.));
    assert_eq!(wall_ms(0., 0.), Some(0.));
    assert!(!format_time(0., 0., true).is_empty());
    assert!(is_js_space(' '));
    assert_eq!(length("x"), 1);
    assert_eq!(trim(" x "), "x");
    assert_eq!(lowercase_bounded("A", 1).as_deref(), Some("a"));
}
