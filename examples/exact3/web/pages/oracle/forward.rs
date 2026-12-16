// Each witness supplies the Rust-side scalar for a valid call. The
// differential suite checks the full outputs, including edited buffers.
// Here a changed native return must propagate across each Rust binding,
// even when the unperturbed Rust answer would also satisfy the oracle.
use serde_json::json;
fn size(value: serde_json::Value) -> i64 {
    serde_json::to_vec(&value).unwrap().len() as i64
}
pub fn run() -> Vec<&'static str> {
    let mut seen = vec![];
    macro_rules! case {
        ($name:ident,$want:expr,$($arg:expr),* $(,)?)=>{{
            let rust=$want;
            let normal=crate::ffi::$name($($arg),*).unwrap();
            assert_eq!(normal,rust,"{}",stringify!($name));
            let changed=crate::forward_bindings::changed::$name($($arg),*).unwrap();
            assert_eq!(changed,!rust,"{} discarded the native result",stringify!($name));
            let replaced=crate::forward_bindings::replaced::$name(rust,$($arg),*).unwrap();
            assert_eq!(replaced,rust);
            assert_ne!(replaced,changed,"{} accepted the Rust substitution",stringify!($name));
            let skipped=crate::forward_bindings::skipped::$name($($arg),*);
            assert_ne!(skipped.ok(),Some(changed),"{} accepted the early return",stringify!($name));
            seen.push(stringify!($name));
        }}
    }
    case!(web_pages_field, 1, 2, 2, 3, 4);
    case!(web_pages_enabled, [1u8].contains(&1), &[1], 1);
    case!(web_pages_patch_end, true, true, false);
    case!(
        web_head_emit,
        "".len() as i64,
        false,
        false,
        false,
        b"",
        &mut [0; 32]
    );
    case!(
        web_pages_patch,
        "ok".len() as i64,
        false,
        false,
        b"ok/*head.patch-end*/",
        &mut [0; 32]
    );
    case!(web_pages_limit, 512, false, false, 0);
    case!(web_pages_known, 1, &[2, 0]);
    case!(web_pages_populate, 1, true, 2, 2);
    case!(web_pages_entry, 1, b"", &[0], b"/", 0, 1);
    case!(
        web_pages_file,
        format!("head/{}.html", 1).len() as i64,
        1,
        &mut [0; 64]
    );
    case!(
        web_pages_cold,
        "/x#y".split('#').next().unwrap().len() as i64,
        b"/x#y"
    );
    case!(web_pages_path_head, true, false, false, false, b"/");
    case!(web_pages_statuses, 302, true, false, true, 302);
    case!(
        web_pages_admit,
        1,
        b"/",
        &mut [0; 8],
        &mut [0; 2],
        &mut [0, 1],
        &mut [0; 4]
    );
    case!(
        web_pages_overflow,
        format!(
            "Cold document URL closure exceeds {} URLs; reduce its build-time closure",
            3
        )
        .len() as i64,
        3,
        &mut [0; 128]
    );
    case!(web_pages_query_free, 1, false, false, &[], &[]);
    case!(web_pages_frontier, 1, &mut [0; 5], 0, 1, 0, false);
    case!(
        web_pages_prepend,
        size(json!([])),
        b"[]",
        b"",
        &[0],
        0,
        false,
        false,
        &mut [0; 8]
    );
    case!(web_pages_status_map, 0, b"", &[0], &[], &mut [0; 1]);
    case!(web_pages_closure, true, &[], &mut [1]);
    case!(
        web_pages_name,
        crate::authored_name("a#b").len() as i64,
        b"a#b"
    );
    case!(web_pages_candidate, true, true, true, true, b"/", b"");
    case!(web_pages_is_static, true, 0);
    case!(
        web_pages_record,
        16,
        true,
        false,
        false,
        false,
        false,
        true,
        false,
        false,
        b""
    );
    case!(
        web_pages_split,
        true,
        true,
        false,
        false,
        false,
        false,
        false
    );
    case!(web_pages_settle, 2, 0, 0, true, true, true, false);
    case!(web_pages_visible, 2, true, false, false, false);
    case!(web_pages_timer, 1, &[9, 2], &[0, 0], &[1, 1]);
    case!(web_pages_handler, 1, true, false);
    case!(web_pages_probe, -2, false, true, false, &[], 0);
    case!(web_native_route_prove, 0, &[0; 5], &[], &[], false);
    case!(web_pages_pending, 0, &[0], &[]);
    case!(web_pages_affected, 0, &[0], &[1]);
    case!(web_pages_written, true, &[], &[], &[], &[], &[], &mut []);
    case!(web_pages_navigate, 1, &[1], 1, 0, 0, 0, &mut [0; 3]);
    case!(web_pages_destinations, 1, b"a", true, b"", &[0], &mut [0]);
    case!(web_pages_winners, 1, b"aa", &[0, 1, 2], &mut [0; 2]);
    case!(
        web_pages_routes,
        size(json!([])),
        b"[]",
        &mut [0; 32],
        &mut [0; 32]
    );
    case!(web_pages_entries, 1, br#"["/"]"#, &mut [0], &mut [0; 8]);
    case!(
        web_pages_apply,
        0,
        &[],
        &[],
        &[0],
        &[],
        &mut [0; 8],
        &mut [0; 8],
        &mut [0; 8],
        &mut [0; 8]
    );
    case!(
        web_pages_json_error,
        serde_json::from_str::<serde_json::Value>("[")
            .unwrap_err()
            .to_string()
            .len() as i64,
        b"[",
        &mut [0; 128]
    );
    case!(web_pages_valid_root, true, b"app");
    case!(
        web_pages_route_table,
        size(json!({"routes":[]})),
        b"",
        &[0],
        &[],
        &mut [0; 32]
    );
    case!(
        web_pages_issue,
        "Unknown web_host capability".len() as i64,
        0,
        b"",
        b"",
        b"",
        0,
        false,
        &mut [0],
        &mut [0; 128]
    );
    case!(
        web_pages_row,
        size(json!({"url":"/","document":"x"})),
        0,
        b"/",
        b"x",
        false,
        &mut [0; 64]
    );
    case!(web_pages_literal, true, false, b"/x");
    case!(
        web_pages_removed,
        "Previously published static URL \x60/x\x60 was removed without a redirect".len() as i64,
        b"/x",
        b"",
        1,
        false,
        &mut [0; 128]
    );
    case!(
        web_pages_request,
        size(json!({"arg":"/","op":"canonical"})),
        false,
        b"",
        b"",
        b"/",
        &mut [0; 64]
    );
    case!(web_pages_answer, 1, br#""/""#, &mut [0], &mut [0; 8]);
    case!(web_pages_static, true, true, b"@static");
    case!(web_pages_any, [0, 1].contains(&1), &[0, 1]);
    case!(
        web_pages_scalar,
        true,
        true,
        true,
        true,
        false,
        false,
        false,
        false,
        true,
        &[]
    );
    case!(web_pages_arms, true, true, false, false, false, true);
    case!(web_pages_markup, 1, true, false, false, false, false, false);
    case!(web_pages_host, 1, true, b"exact-path");
    case!(web_pages_redirect, "/%61".len() as i64, b"/a", &mut [0; 8]);
    case!(
        web_static_pages_read,
        "x/index.html".len() as i64,
        b"/x",
        &mut [0; 64]
    );
    case!(web_pages_enumerate, 1, b"aa", &[0, 1, 2], &mut [0; 2]);
    case!(web_pages_push, 1, b"aa", &[0, 1, 2], 0);
    case!(web_pages_continuity, 1, b"/", &[0, 1], 1, 1, &mut [0]);
    case!(
        web_pages_external,
        format!("Route {} {}", "/", "bad").len() as i64,
        b"/",
        b"bad",
        &mut [0; 32]
    );
    case!(web_pages_segments, 0, b"@static", &[6, 0, 0, 0, 0], &mut []);
    case!(
        web_pages_resolve,
        1,
        b"a",
        &[0, 1],
        &[16, 0, 1],
        0,
        0,
        false,
        &mut [0],
        &mut [0],
        &mut [0]
    );
    case!(
        web_pages_reason_json,
        size(json!({"kind":"boot_failed"})),
        11,
        0,
        0,
        0,
        0,
        b"",
        b"",
        b"",
        &mut [0; 64]
    );
    seen.sort_unstable();
    seen
}
