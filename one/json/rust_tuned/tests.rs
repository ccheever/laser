//! Tests of what `check.py` can't see or says little about: which reason is given, limits, large
//! objects after many changes, and the C boundary.

use std::ptr;

use crate::document::{Document, Reason, ValueId};
use crate::*;

fn parse(text: &str) -> Document {
    Document::parse(text.as_bytes()).unwrap_or_else(|reason| panic!("{reason:?} for {text}"))
}

fn refusal(text: impl AsRef<[u8]>) -> Option<Reason> {
    Document::parse(text.as_ref()).err()
}

fn written(document: &Document, v: ValueId) -> String {
    let mut out = Vec::new();
    document.write(v, &mut out);
    String::from_utf8(out).expect("what is written is UTF-8")
}

/// What `text` looks like after reading and writing.
fn rewritten(text: &str) -> String {
    let document = parse(text);
    written(&document, document.root())
}

#[test]
fn writes_without_spaces_and_keeps_numbers() {
    let text = " { \"a\" : [ 1.50 , -0 , 1E+400 , 123456789012345678901234567890 ] ,\r\n\t\"b\" : { } , \"c\" : [ ] , \"d\" : [ null , true , false ] } ";
    let short = r#"{"a":[1.50,-0,1E+400,123456789012345678901234567890],"b":{},"c":[],"d":[null,true,false]}"#;
    assert_eq!(rewritten(text), short);
}

#[test]
fn decodes_and_encodes_strings() {
    let cases = [
        (r#""\"\\\/\b\f\n\r\t""#, "\"\\\"\\\\/\\b\\f\\n\\r\\t\""),
        (r#""\u0000\u001F\u007f""#, "\"\\u0000\\u001f\x7f\""),
        (r#""x\u00e9y\u540dz\uD83D\uDE00.""#, "\"xéy名z😀.\""),
        (
            r#""\ud7ff\ue000\uffff\udbff\udfff""#,
            "\"\u{d7ff}\u{e000}\u{ffff}\u{10ffff}\"",
        ),
        ("\"é名😀\"", "\"é名😀\""),
    ];
    for (text, expected) in cases {
        assert_eq!(rewritten(text), expected);
    }
    let document = parse(r#""\u00e9\ud83d\ude00\n""#);
    assert_eq!(document.len(document.root()), 2 + 4 + 1);
}

#[test]
fn refuses_with_the_right_reason() {
    use Reason::*;
    let cases: &[(&[u8], Reason)] = &[
        (b"", UnexpectedEnd),
        (b" \n", UnexpectedEnd),
        (b"[1,", UnexpectedEnd),
        (b"{\"a\"", UnexpectedEnd),
        (b"\"abc", UnexpectedEnd),
        (b"\"abc\\", UnexpectedEnd),
        (b"\"\\u12", UnexpectedEnd),
        (b"tru", UnexpectedEnd),
        (b"trux", UnexpectedByte),
        (b"[1,]", UnexpectedByte),
        (b"[,1]", UnexpectedByte),
        (b"[1 2]", UnexpectedByte),
        (b"[1}", UnexpectedByte),
        (b"{\"a\":1,}", UnexpectedByte),
        (b"{1:1}", UnexpectedByte),
        (b"{\"a\" 1}", UnexpectedByte),
        (b"NaN", UnexpectedByte),
        (b"+1", UnexpectedByte),
        (b"\x0b1", UnexpectedByte),
        (b"1 2", TrailingBytes),
        (b"01", TrailingBytes),
        (b"1\0", TrailingBytes),
        (b"-", BadNumber),
        (b"-a", BadNumber),
        (b"1.", BadNumber),
        (b"1.e1", BadNumber),
        (b"1e", BadNumber),
        (b"1e+", BadNumber),
        (b"1e+-1", BadNumber),
        (b"\"\t\"", ControlCharacter),
        (b"\"\\x\"", BadEscape),
        (b"\"\\u12g4\"", BadEscape),
        (b"\"\\u+123\"", BadEscape),
        (b"\"\\ud83d\"", LoneSurrogate),
        (b"\"\\ud83dx\"", LoneSurrogate),
        (b"\"\\ud83d\\n\"", LoneSurrogate),
        (b"\"\\ud83d\\u0041\"", LoneSurrogate),
        (b"\"\\ud83d\\ud83d\\ude00\"", LoneSurrogate),
        (b"\"\\ude00\"", LoneSurrogate),
        // Also where a later member of the same name takes the place of the value.
        (b"{\"a\":\"\\ude00\",\"a\":1}", LoneSurrogate),
        (b"\xef\xbb\xbf1", ByteOrderMark),
        (b"\"\xff\"", NotUtf8),
        (b"\"\xc0\x80\"", NotUtf8),
        (b"\"\xed\xa0\x80\"", NotUtf8),
        (b"\"\xf4\x90\x80\x80\"", NotUtf8),
        (b"\"\xe5\x90", NotUtf8),
    ];
    for &(text, reason) in cases {
        assert_eq!(refusal(text), Some(reason), "{}", text.escape_ascii());
    }
}

#[test]
fn nests_512_deep_and_no_deeper() {
    let nested = |open: &str, close: &str, n| open.repeat(n) + "1" + &close.repeat(n);
    assert_eq!(refusal(nested("[", "]", 512)), None);
    assert_eq!(refusal(nested("[", "]", 513)), Some(Reason::TooDeep));
    assert_eq!(refusal(nested("{\"a\":", "}", 512)), None);
    assert_eq!(refusal(nested("{\"a\":", "}", 513)), Some(Reason::TooDeep));
    assert_eq!(refusal("[".repeat(1_000_000)), Some(Reason::TooDeep));
}

#[test]
fn last_of_a_name_counts_and_stands_first() {
    assert_eq!(
        rewritten(r#"{"a":1,"b":2,"\u0061":3,"c":4,"b":[]}"#),
        r#"{"a":3,"b":[],"c":4}"#
    );
    // The same with an index.
    let twice = (0..200)
        .map(|i| format!("\"{}\":{i}", i % 100))
        .collect::<Vec<_>>()
        .join(",");
    let once = (0..100)
        .map(|i| format!("\"{i}\":{}", i + 100))
        .collect::<Vec<_>>()
        .join(",");
    assert_eq!(rewritten(&format!("{{{twice}}}")), format!("{{{once}}}"));
}

#[test]
fn questions_that_lead_nowhere() {
    let document = parse(r#"[1,"abc",{"a":null}]"#);
    let root = document.root();
    let [number, string, object] = [0, 1, 2].map(|i| document.item(root, i).unwrap());
    assert_eq!([number, string, object].map(|v| document.len(v)), [0, 3, 1]);
    assert_eq!(document.item(root, 3), None);
    assert_eq!(document.item(string, 0), None);
    assert_eq!(document.item(object, 1), None);
    assert_eq!(document.find(root, b"a"), None);
    assert_eq!(document.find(object, b"b"), None);
    assert_eq!(document.find(object, b"\xff"), None);
    assert!(document.value(NONE).is_none());
    assert_eq!(written(&document, NONE), "");
}

#[test]
fn set_replaces_in_place_or_adds_at_the_end() {
    let mut document = parse(r#"{"a":1,"b":{"x":[1,2]},"c":3}"#);
    let root = document.root();
    let c = document.find(root, b"c");
    document.set(root, b"b", br#" "\u00e9" "#).unwrap();
    document.set(root, "né\"w".as_bytes(), b"[true]").unwrap();
    assert_eq!(
        written(&document, root),
        r#"{"a":1,"b":"é","c":3,"né\"w":[true]}"#
    );
    assert_eq!(document.find(root, b"c"), c);

    document.remove(root, b"a").unwrap();
    document.set(root, b"a", b"0").unwrap();
    assert_eq!(
        written(&document, root),
        r#"{"b":"é","c":3,"né\"w":[true],"a":0}"#
    );
}

#[test]
fn refused_changes_change_nothing() {
    let text = r#"{"a":1,"b":[2]}"#;
    let mut document = parse(text);
    let root = document.root();
    let b = document.find(root, b"b").unwrap();
    assert_eq!(
        document.set(root, b"a", br#"[{"x":"\n"},["#),
        Err(Reason::UnexpectedEnd)
    );
    assert_eq!(document.set(root, b"new", b""), Err(Reason::UnexpectedEnd));
    assert_eq!(document.set(root, b"\xff", b"1"), Err(Reason::NotUtf8));
    assert_eq!(document.set(b, b"a", b"1"), Err(Reason::NotAnObject));
    assert_eq!(document.set(NONE, b"a", b"1"), Err(Reason::NotAnObject));
    assert_eq!(document.remove(b, b"a"), Err(Reason::NotAnObject));
    assert_eq!(document.remove(root, b"new"), Err(Reason::NoSuchMember));
    assert_eq!(written(&document, root), text);
}

/// Objects around and beyond the size where the index begins, against a plain list.
#[test]
fn large_objects_stay_right_through_changes() {
    let mut document = parse("{}");
    let root = document.root();
    let mut expected: Vec<(String, String)> = Vec::new();
    let mut random = 1u32;
    for step in 0..20_000 {
        random = random.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        // First mostly growing, then mostly shrinking.
        let adds = (random >> 8) % 8 < if step < 10_000 { 6 } else { 2 };
        let name = format!("name {}", (random >> 16) % 500);
        let place = expected.iter().position(|(other, _)| *other == name);
        if adds {
            let value = step.to_string();
            document
                .set(root, name.as_bytes(), value.as_bytes())
                .unwrap();
            match place {
                Some(at) => expected[at].1 = value,
                None => expected.push((name, value)),
            }
        } else {
            assert_eq!(
                document.remove(root, name.as_bytes()).is_ok(),
                place.is_some()
            );
            place.map(|at| expected.remove(at));
        }
        if step % 100 == 0 {
            assert_eq!(document.len(root) as usize, expected.len());
            for (i, (name, value)) in expected.iter().enumerate() {
                let found = document
                    .find(root, name.as_bytes())
                    .expect("a name that is there");
                assert_eq!(document.item(root, i as u32), Some(found));
                assert_eq!(written(&document, found), *value);
            }
            assert_eq!(document.find(root, b"name 500"), None);
        }
    }
}

/// `set` isn't held to 512, so writing and freeing must not depend on the stack.
#[test]
fn writes_what_changes_have_nested_deeply() {
    let mut document = parse("{}");
    let mut innermost = document.root();
    for _ in 0..200_000 {
        document.set(innermost, b"a", b"{}").unwrap();
        innermost = document.find(innermost, b"a").unwrap();
    }
    let text = written(&document, document.root());
    assert_eq!(
        text,
        "{\"a\":".repeat(200_000) + "{}" + &"}".repeat(200_000)
    );
}

/// 256 bytes at an odd address.
#[repr(C, align(8))]
struct Unaligned(u8, [u8; 256]);

#[test]
fn c_interface() {
    let mut d = Unaligned(0, [0; 256]);
    let mut out = Unaligned(0, [0; 256]);
    let d: *mut Doc = d.1.as_mut_ptr().cast();
    let out: *mut Out = out.1.as_mut_ptr().cast();
    let zeros = |slot: *const u8| unsafe { slice::from_raw_parts(slot, 256) } == [0; 256];
    let parse = |text: &str| unsafe { json_parse(d, text.as_ptr(), text.len() as u32) };
    unsafe {
        // Before anything is read.
        assert_eq!(
            (json_root(d), json_kind(d, 0), json_len(d, 0)),
            (NONE, NONE, 0)
        );
        assert_eq!(
            (json_item(d, 0, 0), json_find(d, 0, ptr::null(), 0)),
            (NONE, NONE)
        );
        assert_ne!(json_set(d, 0, ptr::null(), 0, b"1".as_ptr(), 1), 0);
        assert_ne!(json_remove(d, 0, ptr::null(), 0), 0);
        assert_eq!(json_write(d, 0, out), 0);
        assert_eq!(json_copy(out, ptr::null_mut(), 0), 0);
        assert_eq!(json_parse(d, ptr::null(), 0), Reason::UnexpectedEnd as u32);

        assert_eq!(parse(r#"[null,false,true,0,"",[],{"":7}]"#), 0);
        let root = json_root(d);
        let kinds: Vec<u32> = (0..8)
            .map(|i| json_kind(d, json_item(d, root, i)))
            .collect();
        assert_eq!(kinds, [0, 1, 2, 3, 4, 5, 6, NONE]);
        let object = json_item(d, root, 6);
        assert_eq!(
            json_find(d, object, ptr::null(), 0),
            json_item(d, object, 0)
        );

        assert_eq!(json_write(d, object, out), 6);
        let mut to = [b'.'; 8];
        assert_eq!(json_copy(out, to.as_mut_ptr(), 3), 3);
        assert_eq!(&to, b"{\"\".....");
        assert_eq!(json_copy(out, to.as_mut_ptr(), 8), 6);
        assert_eq!(&to, b"{\"\":7}..");

        // The old document is gone also when the new text is refused.
        assert_ne!(parse("["), 0);
        assert_eq!(json_root(d), NONE);
        assert_eq!(parse("1"), 0);

        for _ in 0..2 {
            json_end(d);
            json_end_out(out);
            assert!(zeros(d.cast()) && zeros(out.cast()));
        }
    }
}
