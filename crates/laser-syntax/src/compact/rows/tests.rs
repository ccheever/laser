//! @ref LLP 0049.018.000#revision — exercise real K lowering, including
//! source origins, directive placement, selection metadata and formatting.
use super::super::{Layout, format, lower_mapped, lower_native_selection, lower_with_asm};

const TWICE: &str = "fn twice(x:u64)->u64:
  unsafe asm arm64 block inline: // implementation
    inputs x:x8
    output x8

// not a dedent
    add    x8 , x8,  x8  @0x8B080108 // pin
  facets no_gc, fuel
  certify no_alloc
  return x+%x
";

fn roundtrip(src: &str) {
    let expected = lower_with_asm(src).unwrap();
    for mode in [Layout::Compact, Layout::Spaces, Layout::Readable] {
        let printed = format(src, mode).unwrap();
        assert_eq!(format(&printed, mode).unwrap(), printed);
        assert_eq!(lower_with_asm(&printed).unwrap(), expected);
        assert_eq!(src.lines().count(), printed.lines().count());
        let comments = |s: &str| {
            s.lines()
                .filter_map(|l| l.split_once("//").map(|(_, c)| c.to_string()))
                .collect::<Vec<_>>()
        };
        assert_eq!(comments(src), comments(&printed));
    }
}

fn refused(src: &str, at: &str) {
    let err = lower_with_asm(src).unwrap_err();
    assert!(err.contains(at), "{err}\n{src}");
    assert!(format(src, Layout::Compact).is_err());
}

#[test]
fn spelling_is_local_and_physical_origins_survive() {
    let old = "fn twice(x:u64)->u64:
  unsafe asm arm64 block inline inputs x8 output x8 \"add x8, x8, x8\" words 0x8b080108
  facets no_gc, fuel
  certify no_alloc
  return x+%x
";
    assert_eq!(lower_with_asm(TWICE), lower_with_asm(old));
    let (beam, choices, map) = lower_mapped(TWICE).unwrap();
    assert_eq!(choices[0].line(), 2);
    assert_eq!(map.line(7).unwrap().parent, Some(2));
    assert_eq!(map.line(10).unwrap().parent, Some(1));
    assert!(!map.generated_lines(&beam, 10).is_empty());
    roundtrip(TWICE);
    roundtrip(old);
    let short = format(TWICE, Layout::Compact).unwrap();
    assert!(short.contains("\tunsafe asm arm64 block inline:  // implementation\n"));
    assert!(short.contains("\t\tadd x8,x8,x8 @0x8B080108  // pin\n"));
    assert!(
        format(TWICE, Layout::Spaces)
            .unwrap()
            .contains("    add x8,x8,x8 @")
    );
    assert!(
        format(TWICE, Layout::Readable)
            .unwrap()
            .contains("    add x8, x8, x8 @")
    );
    assert!(
        format(old, Layout::Compact)
            .unwrap()
            .contains("\"add x8, x8, x8\"")
    );
    for change in [
        "add x8,x7,x8",
        "add x8,x8,x8 @0x8B080109",
        "add x8,x8,x8 @0x8B080108 @0x8B080108",
        "add x8,x8,x8@0x8B080108",
        "add x8,x8,x8 @0x123",
        "add x8,x8,x8; ret",
        "add x8,x8,x8,",
        "add x8,x8,,x8",
        "add x8,x8,x 8",
        "add\tx8,x8,x8",
        "again:",
        "\"add x8,x8,x8\"",
        "add x8,x8,x8\\",
        "  add x8,x8,x8",
    ] {
        refused(
            &TWICE.replace("add    x8 , x8,  x8  @0x8B080108", change),
            "K line 7:",
        );
    }
    for bad in [
        "inline \"add x8,x8,x8\":",
        "inline inputs x8 output x8:",
        "inline: add x8,x8,x8",
    ] {
        refused(&TWICE.replace("inline:", bad), "K line 2:");
    }
    refused(&TWICE.replace("    add", "\t\tadd"), "mixed indentation");
    refused(
        &TWICE.replace("    add", "  add"),
        "expected an indented instruction",
    );
    refused(&TWICE.replace("arm64", "x86_64"), "K line");
    refused(
        &TWICE.replace("inline:", "inline:\n  facets fuel"),
        "expected an indented instruction",
    );
}

#[test]
fn fixed_ret_counts_and_every_pin_is_checked() {
    let build = |n, pin| {
        let add = if pin {
            "    add x0,x0,x0 @0x8b000000\n"
        } else {
            "    add x0,x0,x0\n"
        };
        let ret = if pin {
            "    ret @0xD65F03C0"
        } else {
            "    ret"
        };
        format!(
            "fn twice(x:u64)->u64:\n  unsafe asm arm64 fixed:\n{}{ret}\n  return x+%x\n",
            add.repeat(n)
        )
    };
    for pin in [true, false] {
        roundtrip(&build(63, pin));
        refused(&build(64, pin), "K line 67:");
    }
    let src = build(1, true);
    refused(
        &src.replace("    ret @0xD65F03C0\n", ""),
        "end a fixed suite with ret",
    );
    refused(&src.replace("0xD65F03C0", "0xD65F03C1"), "K line 4:");
    refused(&src.replace(" @0x8b000000", ""), "K line 3:");
    refused(&src.replace(" @0xD65F03C0", ""), "K line 4:");
    refused(
        &src.replace("fixed:", "fixed:\n    inputs x:x0\n    output x0"),
        "implicit register",
    );
    refused(&src.replace("fixed:", "block:"), "K line 4:");
    refused(&src.replace("ret @", "reet @"), "K line 4:");
    refused(&src.replace("ret @", "ret x8 @"), "K line 4:");
    refused(
        &src.replace("    add", "    ret @0xD65F03C0\n    add"),
        "K line 3:",
    );
}

#[test]
fn named_interface_catches_stale_signature_not_wrong_register_intent() {
    let src = "fn dot(a,b,c,d:u64)->u64:
  unsafe asm arm64 block:
    inputs a:x0,b:x2,c:x4,d:x6
    output x0
    mul x0,x0,x2
    mul x4,x4,x6
    add x0,x0,x4
  return (a*%b)+%(c*%d)
";
    roundtrip(src);
    use super::super::MachineLocation::X;
    let swapped = src.replace("b:x2,c:x4", "b:x4,c:x2");
    roundtrip(&swapped);
    for (text, mapping, slots) in [
        (src, "x0 x2 x4 x6", [X(0), X(2), X(4), X(6)]),
        (swapped.as_str(), "x0 x4 x2 x6", [X(0), X(4), X(2), X(6)]),
    ] {
        let old = format!("fn dot(a,b,c,d:u64)->u64:
  unsafe asm arm64 block inputs {mapping} output x0 \"mul x0,x0,x2\" \"mul x4,x4,x6\" \"add x0,x0,x4\"
  return (a*%b)+%(c*%d)
");
        let parsed = lower_with_asm(text).unwrap();
        assert_eq!(parsed.1[0].fixed().unwrap().input_registers(), slots);
        assert_eq!(parsed, lower_with_asm(&old).unwrap());
    }
    refused(&src.replace("a,b,c,d", "a,c,b,d"), "K line 3:");
    for bad in [
        "a:x0,c:x4,b:x2,d:x6",
        "a:x0,b:x2,b:x4,d:x6",
        "a:x0,b:x2,z:x4,d:x6",
        "a:x0,b:x2,c:x4",
        "x0,x2,x4,x6",
        "a:x0,b:x2,x4,d:x6",
        "a:x0,b:x2,c:x2,d:x6",
    ] {
        refused(&src.replace("a:x0,b:x2,c:x4,d:x6", bad), "K line 3:");
    }
    refused(&src.replace("    output x0\n", ""), "after inputs");
    refused(&src.replace("output x0", "output x0,x2"), "one X register");
    refused(
        &src.replace("output x0", "output x0\n    output x0"),
        "K line 5:",
    );
    roundtrip(
        &TWICE
            .replace("(x:", "(x0:")
            .replace("inputs x:", "inputs x0:")
            .replace("x+%x", "x0+%x0"),
    );
}

#[test]
fn paired_lanes_named_results_and_stores() {
    let src = "record Pair:
  lo:u64
  words:u64
fn pair(x,y:u64)->Pair:
  unsafe asm arm64 block inline:
    inputs x:v0.d[0], y:v0.d[1]
    outputs words:v0.d[1],lo:v0.d[0]
    add v0.2d,v0.2d,v0.2d
  return Pair(lo:x+%x,words:y+%y)
";
    roundtrip(src);
    let (_, variants) = lower_with_asm(src).unwrap();
    let word = variants[0].fixed().unwrap().code()[0].1;
    roundtrip(&src.replace(
        "v0.2d,v0.2d,v0.2d",
        &format!("v0.2d,v0.2d,v0.2d @0x{word:08x}"),
    ));
    refused(&src.replace("words:v0.d[1]", "words:v0.d[0]"), "K line 7:");
    refused(&src.replace("y:v0.d[1]", "y:v1.d[1]"), "both D lanes");
    refused(
        &src.replace("words:v0.d[1]", "lo:v0.d[1]"),
        "repeated result field",
    );
    let store = src
        .replace("outputs words:v0.d[1],lo:v0.d[0]", "stores x4")
        .replace("  return", "    str q0,[x4]\n  return");
    roundtrip(&store);
    refused(&store.replace("[x4]", "[x3]"), "K line 9:");
    refused(
        &store.replace("x:v0.d[0], y:v0.d[1]", "x:x4,y:x5"),
        "distinct",
    );
}

#[test]
fn sibling_binds_use_the_same_original_after_dedent() {
    let src = TWICE.replace("  facets", "  // sibling\n  unsafe asm arm64 bind left(x8=x3)\n  unsafe asm arm64 bind right(x8=x5)\n  facets");
    refused(&src, "unpinned inline");
    let src = src.replace("  @0x8B080108", "");
    roundtrip(&src);
    let legacy = format!(
        "fn twice(x:u64)->u64:
  unsafe asm arm64 block inline inputs x8 output x8 \"add x8, x8, x8\"\n\n\n\n\n\n{}",
        src.lines().skip(7).collect::<Vec<_>>().join("\n")
    );
    let (beam, choices) = lower_with_asm(&src).unwrap();
    let (body, quoted) = lower_with_asm(&legacy).unwrap();
    assert_eq!(body, beam);
    assert_eq!(quoted, choices);
    assert_eq!(beam.matches("certify: no_alloc").count(), 3);
    assert_eq!(
        choices.iter().map(|v| v.line()).collect::<Vec<_>>(),
        [2, 9, 10]
    );
    for (choice, r) in choices.iter().zip([8, 3, 5]) {
        assert_eq!(
            choice.fixed().unwrap().code()[0].0,
            format!("add x{r}, x{r}, x{r}")
        );
    }
}

#[test]
fn machine_addresses_and_lane_atoms_are_indivisible() {
    let src = "fn first(x:Slice[u32])->u64:
  unsafe asm arm64 block:
    ldp q16,q17,[x0,#32]
    ldp q0,q1,[x0]
    umov x0,v16.d[0]
  return as_u64(x[8])
";
    roundtrip(src);
    roundtrip(&src.replace("q16,", "q16 ,"));
    for bad in ["q1 6", "q 16", "q1\t6"] {
        refused(&src.replace("q16,", &format!("{bad},")), "K line 3:");
    }
    for bad in [
        "[ x0,#32]",
        "[x0,#32 ]",
        "[x0,#-32]",
        "[x0,#3 2]",
        "[x0,#32]!",
        "[x0, #32,]",
    ] {
        refused(&src.replace("[x0,#32]", bad), "K line 3:");
    }
    refused(&src.replace("v16.d[0]", "v16. d[0]"), "K line 5:");
    refused(&src.replace("    ldp q0,q1,[x0]\n", ""), "K line 2:");
}

#[test]
fn format_never_drops_a_host_or_imported_alternative() {
    let host = format!("extern fn ack()->u32\n{TWICE}");
    assert!(
        format(&host, Layout::Compact)
            .unwrap_err()
            .contains("portable K bodies")
    );
    let import = format!("from \"peer.lsrk\" import ack\n{TWICE}");
    assert!(
        format(&import, Layout::Compact)
            .unwrap_err()
            .contains("portable bodies")
    );
    assert_eq!(lower_native_selection(&import).unwrap().1.len(), 1);
}

#[test]
fn map_errors_and_comments_stay_on_their_own_lines() {
    for text in ["x:x99", "x:v2.d[2]", "x:x8 @0x8B080108"] {
        refused(&TWICE.replace("x:x8", text), "K line 3:");
    }
    for text in [
        "output x16",
        "output v0.d[0]",
        "stores v0.d[1]",
        "stores x8",
    ] {
        refused(&TWICE.replace("output x8", text), "K line 4:");
    }
    refused(
        &TWICE.replace("  facets", "    output x8\n  facets"),
        "K line 8:",
    );
    roundtrip(&TWICE.replace("// not a dedent", "    // inside\n  // between\n// outside"));
}
