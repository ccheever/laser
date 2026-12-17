use super::{Layout, format, lower};

const SOURCE: &str = "fn pick(edit s: Slice[u32], a, b: u32) -> u32:
  facets fuel, no_gc
  requires s.len == 16

  // Keep a matching row.
  if a >= s.len: return b
  s[a] += 1
  return s[a]
";

#[test]
fn layout_roundtrips_in_all_views() {
    let expected = lower(SOURCE).unwrap();
    assert!(expected.contains("inout s: MutSlice[u32], in a: u32, in b: u32"));
    assert!(expected.contains("requires: (s . len == 16)\n{"));
    for layout in [Layout::Compact, Layout::Spaces, Layout::Readable] {
        let output = format(SOURCE, layout).unwrap();
        assert!(output.contains("// Keep a matching row."));
        assert_eq!(output.contains('\t'), layout == Layout::Compact);
        assert_eq!(format(&output, layout).unwrap(), output);
        assert_eq!(lower(&output).unwrap(), expected);
    }
}

#[test]
fn only_a_multiline_header_can_increase_depth() {
    let sig = "fn f(a: u32) -> u32:\n";
    for body in [
        "  if a==0: return 1\n    return 2",
        "  if a==0:\n  return 1",
        "  if a==0:\n      return 1",
        "\tif a==0:\n    return 1",
        "  return a\n  requires a>0",
        "  facets fuel",
        "  a==0=>1",
        "  a",
        "  var __k1_i=1\n  return a",
        "  let x:=a\n  return x",
        "  if a==0:\n    // nothing",
        "  return a { }",
        "   return a",
        " \treturn a",
    ] {
        assert!(lower(&format!("{sig}{body}")).is_err(), "accepted {body:?}");
    }
}

#[test]
fn counted_range_is_half_open() {
    let source = "fn f(a: u32) -> u32:\n\tvar n=0\n\tfor i in 0..<a: n+=1\n\treturn n\n";
    assert!(
        format(source, Layout::Readable)
            .unwrap()
            .contains("0..<a: n += 1")
    );
    assert!(lower(source).unwrap().contains("for i in 0 .. a {"));
    assert!(lower(&source.replace("..<", "..")).is_err());
}

#[test]
fn notes_is_a_canonical_self_contained_module() {
    let notes = include_str!("../../../../examples/notes.lsrk");
    assert_eq!(format(notes, Layout::Compact).unwrap(), notes);
    assert!(lower(notes).unwrap().contains("invariant "));
}

#[test]
fn record_ends_at_dedent_and_keeps_generic_fields() {
    let sample = "record Row:\n  height: u32\nrecord Request:\n  key: Handle[Row]\nfn run() -> u32:\n  var q: Arena[Request]=arena_new(256)\n  q.clear()\n  return q.len\n";
    let beam = lower(sample).unwrap();
    assert!(beam.contains("key: Handle[Row]\n}\nfn run"));
    for layout in [Layout::Compact, Layout::Readable, Layout::Spaces] {
        assert_eq!(lower(&format(sample, layout).unwrap()).unwrap(), beam);
    }
    for bad in [
        "record Row:",
        "record Row:\n  a: u32 b: u32",
        "record Row:\n  if true: return 1",
        "record Row:\n  a: u32\n    b: u32",
    ] {
        assert!(lower(&format!("{bad}\nfn test() -> bool:\n  return true")).is_err());
    }
}

const OWNER: &str = include_str!("../../../../examples/scroll_owner.lsrk");

#[test]
fn owner_roundtrip_and_storage_scope() {
    let beam = lower(OWNER).unwrap();
    for layout in [Layout::Compact, Layout::Spaces, Layout::Readable] {
        let view = format(OWNER, layout).unwrap();
        assert_eq!(lower(&view).unwrap(), beam);
        assert_eq!(format(&view, layout).unwrap(), view);
    }
    let test = beam
        .split("pub fn test_live_stores")
        .nth(1)
        .unwrap()
        .split("pub fn test_recreation")
        .next()
        .unwrap();
    assert_eq!(test.matches("_state_last: u64").count(), 1);
    assert_eq!(test.matches("_state_jobs: Arena[Pending]").count(), 2);
    assert_eq!(test.matches("_state_rows: Pool[Row]").count(), 2);
}

#[test]
fn clients_cannot_mix_storage_or_manufacture_tickets() {
    let (def, _) = OWNER.split_once("pub fn test_live_stores").unwrap();
    let client = format!(
        "{def}pub fn wrong() -> bool:\n\tvar a: Store=Store()\n\tvar b: Store=Store()\n\tvar ta=a.request()\n"
    );
    let check = |line: &str| lower(&format!("{client}\t{line}\n\treturn true\n"));
    // Passing an intact ticket to the wrong live store must still compile.
    check("let result=b.redeem(token: ta, value: 999)").unwrap();
    for bad in [
        "let r=redeem(edit rows: b.rows, edit jobs: a.jobs, token: ta, value: 999)",
        "let r=b.redeem(edit jobs: a.jobs, token: ta, value: 999)",
        "let r=b.redeem(token: ta, value: 999, active: 2)",
        "let r=b.redeem(token: ta, value: a.rows)",
        "let r=b.redeem(token: host(), value: 999)",
        "let r=b.redeem(token: Row(height: 1, ticket: 1), value: 999)",
        "let r=b.redeem(token: ta, value: ta)",
        "let r=__ko5_Store_call_redeem(token: ta, value: 999)",
        "let r=Ticket(stamp: 2, epoch: 1, slot: 0)",
        "let r=a.rows",
        "let r=a",
        "let r=ta.stamp",
        "let r=external(token: ta)",
        "var a: Store=Store()",
        "let c=Store()",
        "var c: Store=Store(active: 1)",
        "b.last=0",
        "b.active=2",
        "ta=invalid()",
        "ta=1",
        "return ta",
        "if true:\n\t\tvar c: Store=Store()",
        "if true:\n\t\tlet other=a.request()\n\tlet r=b.redeem(token: other, value: 9)",
    ] {
        assert!(check(bad).is_err(), "accepted {bad}");
    }
    assert!(lower("fn forge() -> __ ko5_Store_type_Ticket:\n\treturn 0\n").is_err());
}

#[test]
fn copied_ticket_is_nominal_per_definition() {
    let def = "owner Queue:\n  count: u32=0\n  record Job:\n    slot: u32\n  fn issue() -> Job:\n    return Job(slot: count)\n  fn take(job: Job) -> u32:\n    return job.slot\n";
    let other = def.replace("Queue", "Other");
    let client = "fn run() -> u32:\n  var a: Queue=Queue()\n  var b: Queue=Queue()\n  let t=a.issue()\n  let copy=t\n  return b.take(job: copy)\n";
    lower(&format!("{def}{other}{client}")).unwrap();
    let bad = client.replace("b: Queue=Queue()", "b: Other=Other()");
    assert!(
        lower(&format!("{def}{other}{bad}"))
            .unwrap_err()
            .contains("issued by this owner type")
    );
}

#[test]
fn private_method_symbol_is_stable_across_line_edits() {
    for src in [OWNER.to_string(), format!("// a comment\n\n{OWNER}")] {
        assert!(lower(&src).unwrap().contains("fn __ko5_Store_call_redeem("));
    }
}

#[test]
fn typed_slabs_constants_and_record_writes_survive_formatting() {
    let q = include_str!("../../../../examples/shape_queue.lsrk");
    let beam = lower(q).unwrap();
    assert!(beam.contains("slab ShapeTarget {"));
    assert!(beam.contains("const NONE: u32 = 4294967295"));
    assert!(beam.contains("route.remaining = last"));
    for layout in [Layout::Compact, Layout::Spaces, Layout::Readable] {
        let view = format(q, layout).unwrap();
        assert_eq!(lower(&view).unwrap(), beam);
    }
}

#[test]
fn owner_slice_arguments_keep_explicit_edit_mode() {
    let base = "owner Stream:\n  n: u32=0\n  fn pass(input: Slice[f32], edit output: Slice[f32]) -> u32:\n    return n\n";
    let call = "fn client(x: Slice[f32], edit y: Slice[f32]) -> u32:\n  var h: Stream=Stream()\n  return h.pass(input: x, edit output: y)\n";
    let source = format!("{base}{call}");
    let text = lower(&source).unwrap();
    assert!(text.contains("in input: Slice[f32], inout output: MutSlice[f32]"));
    assert!(text.contains("inout output: y"));
    assert!(lower(&source.replace("edit output: y", "output: y")).is_err());
    assert!(lower(&source.replace("input: x", "edit input: x")).is_err());
}

#[test]
fn fixed_local_preserves_size_and_indexed_updates() {
    let source = include_str!("../../../../examples/loops.lsrk");
    let beam = lower(source).unwrap();
    assert!(beam.contains("FixedArray[u32,10000]"), "{beam}");
    for layout in [Layout::Compact, Layout::Spaces, Layout::Readable] {
        let view = format(source, layout).unwrap();
        assert_eq!(lower(&view).unwrap(), beam);
    }
    for bad in ["u32, 7, 8", "u32, 1 2", "u32, a b", "u32, 4+5"] {
        assert!(lower(&source.replace("u32, 10000", bad)).is_err());
    }
}

#[test]
fn shorthand_expands_before_nested_calls_and_preserves_the_source_view() {
    let short = "record Pair:\n  x: u32\n  y: u32\nfn add(edit sum: u32, pair: Pair) -> u32:\n  sum=sum+pair.x+pair.y\n  return sum\nfn run(edit sum: u32, x, y: u32) -> u32:\n  return add(edit sum:, pair: Pair(x:, y:))\n";
    let long = short
        .replace("edit sum:,", "edit sum: sum,")
        .replace("Pair(x:, y:)", "Pair(x: x, y: y)");
    let (actual, _, map) = super::lower_mapped(short).unwrap();
    assert_eq!(actual, lower(&long).unwrap());
    assert_eq!(map.line(8).unwrap().parent, Some(7));
    assert_eq!(map.source, short);
    for layout in [Layout::Compact, Layout::Spaces, Layout::Readable] {
        let view = format(short, layout).unwrap();
        assert!(view.contains("add(edit sum:, pair: Pair(x:, y:))"));
        assert_eq!(lower(&view).unwrap(), actual);
        assert_eq!(format(&view, layout).unwrap(), view);
    }
    assert!(lower("fn bad(x:) -> u32:\n  return x\n").is_err());
    assert!(lower("fn bad(x:, y: u32) -> u32:\n  return y\n").is_err());
}

#[test]
fn direct_edits_are_visible_even_in_a_nested_forward_call() {
    let src = "fn client(edit count: u32) -> u32:\n  return 2+change(edit count:)\nfn change(edit count: u32) -> u32:\n  count=count+1\n  return count\n";
    assert!(lower(src).is_ok());
    for bad in ["count:", "count: count", "count", "edit", "edit: count"] {
        let err = lower(&src.replace("edit count:)", &format!("{bad})"))).unwrap_err();
        assert!(
            err.contains("K line 2") && err.contains("edit count:"),
            "{err}"
        );
    }
}

#[test]
fn shorthand_keeps_owner_identity_and_fixed_loan_checks() {
    let src = "owner Boxed:\n  n: u32=0\n  record Ticket:\n    n: u32\n  fn issue() -> Ticket:\n    return Ticket(n:)\n  fn get(ticket: Ticket, x, y: u32) -> u32:\n    return ticket.n+x+y\nfn run(x, y: u32) -> u32:\n  var b: Boxed=Boxed()\n  let ticket=b.issue()\n  return b.get(ticket:, x:, y:)\n";
    let long = src
        .replace("Ticket(n:)", "Ticket(n: n)")
        .replace("x, y: u32", "x: u32, y: u32")
        .replace("ticket:, x:, y:", "ticket: ticket, x: x, y: y");
    assert_eq!(lower(src).unwrap(), lower(&long).unwrap());
    assert!(lower(&src.replace("ticket:, x:, y:", "ticket:, y:, x:")).is_err());
    assert!(lower(&src.replace("let ticket=b.issue()", "let ticket=0")).is_err());
    let fixed = include_str!("../../../../examples/fixed_queue.lsrk");
    let short = fixed.replace("edit queue: queue", "edit queue:");
    assert_eq!(lower(fixed).unwrap(), lower(&short).unwrap());
    assert!(lower(&short.replace("offer(edit queue:,", "offer(queue:,")).is_err());
}

// @ref LLP 0038.006#same-level-alternatives — attach to the physical
// sibling and preserve short circuits before erasing syntactic sugar.
#[test]
fn alternatives_keep_source_parents_and_branch_order() {
    let flat = "fn pick(n: u32) -> u32:
  if n==0: return 5
  // Between branches

  else if n==1:
    if n>3: return 9
    else if n==2: return 8
    else: return 7
  else if n==3: return 6
  else: return n
";
    let nested = "fn pick(n: u32) -> u32:
  if n==0: return 5
  else:
    if n==1:
      if n>3: return 9
      else:
        if n==2: return 8
        else: return 7
    else:
      if n==3: return 6
      else: return n
";
    let (beam, _, map) = super::lower_mapped(flat).unwrap();
    assert_eq!(beam, lower(nested).unwrap());
    assert_eq!(map.line(5).unwrap().parent, Some(1));
    assert_eq!(map.line(6).unwrap().parent, Some(5));
    assert_eq!(map.line(9).unwrap().parent, Some(1));
    assert_eq!(map.generated_lines(&beam, 5).len(), 2);
    for layout in [Layout::Compact, Layout::Spaces, Layout::Readable] {
        let text = format(flat, layout).unwrap();
        assert_eq!(lower(&text).unwrap(), beam);
        assert_eq!(text.matches("else if").count(), 3);
        assert!(text.contains("// Between branches"));
        assert_eq!(format(&text, layout).unwrap(), text);
    }
    let imported = format!("from \"branch.lsrk\" import test\n{flat}");
    let module = super::lower_native_module(&imported).unwrap();
    assert_eq!(module.map.line(7).unwrap().parent, Some(6));
    assert_eq!(
        module.beam,
        super::lower_native_module(&imported.replace(flat, nested))
            .unwrap()
            .beam
    );
    format(&imported, Layout::Compact).unwrap();
}

#[test]
fn conditional_guards_stay_in_their_own_alternative() {
    let text = "fn pick(s: Slice[u32], n: u32) -> u32:
  if n==0: return 7

  else if n<s.len and s[n]!=0: return s[n]
  else: return 0
";
    // Keep the read on line four so the generated helper has the same name.
    let long = text
        .replace("\n\n  else if", "\n  else:\n    if")
        .replace("\n  else: return", "\n    else: return");
    let (beam, _, map) = super::lower_mapped(text).unwrap();
    assert_eq!(beam, lower(&long).unwrap());
    assert!(beam.find("else {").unwrap() < beam.find(".at(").unwrap());
    assert!(map.generated_lines(&beam, 4).len() >= 3);
    let control = "fn count(n: u32) -> u32:
  var total: u32=0
  for i in 0..<n:
    if i==4: break
    else if i==2: continue
    total+=1
  return total
";
    assert_eq!(
        lower(control).unwrap(),
        lower(&control.replace("else if", "else:\n      if")).unwrap()
    );
}

#[test]
fn conditional_closure_rejects_bad_attachments_and_deep_expansion() {
    let start = "fn pick(n: u32) -> u32:\n  if n==0: return 5\n";
    for rest in [
        "  else if n==1",
        "  else if : return n",
        "  else if n==1:",
        "  else if n==1:\n  return n",
        "  else if n==1:\n      return n",
        "  else if n==1: return 2\n    return n",
        "  else: return n\n  else if n==1: return 2",
        "  return n\n  else if n==2: return n",
        "    else if n==1: return n",
        "  else if n==1: return 0\n  else: return 1\n  else: return n",
    ] {
        assert!(lower(&format!("{start}{rest}\n")).is_err(), "{rest}");
    }
    let orphan = "fn pick(n: u32) -> u32:\n  else if n==1: return n\n";
    assert!(lower(orphan).unwrap_err().contains("K line 2"));
    let arm = "  else if n==1: return 7\n";
    let end = "  else: return n\n";
    lower(&format!("{start}{}{end}", arm.repeat(63))).unwrap();
    let bad = format!("{start}{}{end}", arm.repeat(64));
    assert!(
        lower(&bad)
            .unwrap_err()
            .contains("block nesting exceeds 64")
    );
}

#[test]
fn conditional_expansion_precedes_owner_and_fixed_loan_rewriting() {
    let short = OWNER.replace(
        "if last<18446744073709551615:",
        "else if last<18446744073709551615:",
    );
    assert_ne!(short, OWNER);
    let long = short.replace("\t\telse if last", "\t\telse:\n\t\t\tif last");
    let begin = long.find("\t\t\tif last").unwrap();
    let end = begin + long[begin..].find("\n\t\treturn false").unwrap();
    let long = format!(
        "{}{}{}",
        &long[..begin],
        long[begin..end].replace('\n', "\n\t"),
        &long[end..]
    );
    let short = short.replace("\t\telse if last", "\n\t\telse if last");
    assert_eq!(lower(&short).unwrap(), lower(&long).unwrap());
    assert_eq!(
        super::host_owner(&short, "Store").unwrap().0,
        super::host_owner(&long, "Store").unwrap().0
    );
    let fixed = "pub fn f(edit slots: Slice[u32]) -> u32:
  if slots.len==0: return 0
  else if slots.len>1:
    var queue=slots.fixed_arena()
    if not queue.push(2): return 0
  return slots[0]
";
    let nested = fixed
        .replace("else if", "else:\n    if")
        .replace("\n    var", "\n      var")
        .replace("\n    if not", "\n      if not");
    assert_eq!(lower(fixed).unwrap(), lower(&nested).unwrap());
    let bad = fixed.replace("    if not queue.push(2): return 0", "    return slots[0]");
    assert!(lower(&bad).is_err());
}

#[test]
fn alternatives_close_before_a_new_match_arm() {
    let text = "sum Flag:
  On
  Off

fn decide(a: Flag, n: u32) -> u32:
  match a:
    Flag.On:
      if n>5: return 3
      else if n>1:
        let answer=n+2
        return answer
      else: return 0
    Flag.Off: return 7
";
    let long = text
        .replace("else if", "else:\n        if")
        .replace("        let", "          let")
        .replace("        return answer", "          return answer")
        .replace("      else: return 0", "        else: return 0");
    assert_eq!(lower(text).unwrap(), lower(&long).unwrap());
    let jump = text.replace("      else if", "          else if");
    assert!(lower(&jump).unwrap_err().contains("K line 9"));
}

#[test]
fn nested_matches_end_at_their_own_indent() {
    let src = "sum Flag:
  On
  Off

fn both(a, b: Flag) -> bool:
  facets no_gc
  match a:
    Flag.On:
      match b:
        Flag.On: return true
        Flag.Off: return false
    Flag.Off: return false
";
    // @ref LLP 0043.012.000#unsigned-values — the formatter must
    // preserve both bindings and the unsigned declaration.
    let payload = src
        .replace("  On\n", "  On(value: u32)\n")
        .replace("Flag.On:\n", "Flag.On(x):\n")
        .replace("Flag.On: return true", "Flag.On(y): return x==y");
    for program in [src, payload.as_str()] {
        let expected = lower(program).unwrap();
        assert_eq!(expected.matches("match ").count(), 2);
        for layout in [Layout::Compact, Layout::Spaces, Layout::Readable] {
            let view = format(program, layout).unwrap();
            assert_eq!(lower(&view).unwrap(), expected);
        }
    }
    for bad in [
        src.replace("    Flag.Off: return false", "    _: return false"),
        src.replace("    Flag.On:", "    Flag.On"),
        src.replace("  On", "  On(value: usize)"),
        src.replace("      match b:", "        match b:"),
    ] {
        assert!(lower(&bad).is_err(), "{bad}");
    }
}

// @ref LLP 0034.007#short-circuit-guards — generated nesting belongs
// to the source condition. It cannot change parentage or capture an else.
#[test]
fn indexed_guards_keep_source_scope_and_precedence() {
    let k = "fn read(s: Slice[u32], i: u32) -> u32:
  if ((i<s.len and s[i]!=0) and (i==0 or i==4)):
    if i<s.len and s[i]!=2:
      return s[i]
  return 0
";
    let (beam, _, map) = super::lower_mapped(k).unwrap();
    let nested = "fn read(s: Slice[u32], i: u32) -> u32:
  if i<s.len:
    if s[i]!=0:
      if i==0 or i==4:
        if i<s.len:
          if s[i]!=2:
            return s[i]
  return 0
";
    assert_eq!(beam, lower(nested).unwrap());
    assert_eq!(map.line(4).unwrap().parent, Some(3));
    assert_eq!(map.line(5).unwrap().parent, Some(1));
    let branches = |line| map.generated_lines(&beam, line).into_iter()
        .filter(|&n| beam.lines().nth(n as usize - 1).unwrap().starts_with("if "))
        .count();
    assert_eq!(branches(2), 3);
    assert_eq!(branches(3), 2);
    for layout in [Layout::Compact, Layout::Spaces, Layout::Readable] {
        assert_eq!(lower(&format(k, layout).unwrap()).unwrap(), beam);
    }
    assert!(lower(&k.replace("i<s.len and", "and")).is_err());
    assert!(lower(&k.replace("      return s[i]", "    return s[i]")).is_err());
    let chain = "i<s.len and ".repeat(80);
    let wide = format!("fn ok(s: Slice[u32], i: u32) -> bool:\n  if {chain}s[i]==0: return true\n  return false\n");
    assert_eq!(lower(&wide).unwrap().matches(".at(").count(), 1);
}

#[test]
fn private_byte_table_literals_round_trip_without_reinterpreting_escapes() {
    let code = |literal: &str| format!(
        "const DATA: Slice[u8]={literal}\npub fn size() -> u32:\n  return DATA.len\n"
    );
    for literal in [r#"b"""#, r#"b"\0\x00\xFF\t\n\r\\\"//]""#] {
        let src = code(literal);
        let expected = lower(&src).unwrap();
        assert!(expected.contains(&format!("const DATA: Slice[u8] = {literal}")));
        for layout in [Layout::Compact, Layout::Spaces, Layout::Readable] {
            let pretty = format(&src, layout).unwrap();
            assert_eq!(lower(&pretty).unwrap(), expected);
            assert_eq!(format(&pretty, layout).unwrap(), pretty);
        }
    }
    for literal in [
        r#"b"\q""#, r#"b"\x0""#, r#"b"\xgn""#, r#"b"ü""#, r#""ascii""#,
        r#"b"bad"#, r#"b"x"+b"y""#, "b\"\u{0}\"", "other",
    ] {
        assert!(lower(&code(literal)).is_err(), "{literal:?}");
    }
    let src = code(r#"b"\x01""#);
    assert!(lower(&src.replace("Slice[u8]", "Slice[u32]")).is_err());
    assert!(lower(&src.replace("Slice[u8]", "MutSlice[u8]")).is_err());
    assert!(lower(&src.replace("const DATA", "pub const DATA")).is_err());
}

// @ref LLP 0043.010#decision-for-this-trial — never format an exponent
// into two expressions, even when the second one names a real local.
#[test]
fn numeric_tokens_survive_both_front_ends() {
    for bad in [
        "1e-9", "1e2", "1E+2", "1e+", "1e_1", "1_e2", "1e2_", "1e2foo", "1.0e2foo", "1.0e+",
        "1.0e_2", "0b1e2", "12name",
    ] {
        let k = format!("// π\nfn f(e,e2,foo:u32) -> bool:\n  let x={bad}\n  return true\n");
        let beam = format!("// π\nfn f(in e:u32) -> bool {{ let x={bad}\nreturn true }}");
        for layout in [Layout::Compact, Layout::Spaces, Layout::Readable] {
            let error = format(&k, layout).unwrap_err();
            assert!(
                error.contains("1.0e-9") && error.contains("line 3"),
                "{bad} {error}"
            );
        }
        let errors = crate::format_source(&beam).unwrap_err();
        assert!(
            errors.iter().any(|e| e.message.contains("1.0e-9")),
            "{bad} {errors:?}"
        );
    }
    for x in ["1.00E-0_9", "1.0000000596046448", "1.0e999", "1.0e-999"] {
        let k = format!("// π\nfn f() -> f32:\n  return {x}\n");
        let beam = lower(&k).unwrap();
        let formatted = crate::format_source(&beam).unwrap();
        assert!(formatted.contains(x));
        assert_eq!(formatted, crate::format_source(&formatted).unwrap());
        for layout in [Layout::Compact, Layout::Spaces, Layout::Readable] {
            let f = format(&k, layout).unwrap();
            assert!(f.contains(x));
            assert_eq!(f, format(&f, layout).unwrap());
        }
    }
    let s = "0..3 0x1e-2 1.e2 1.0e2..3 0b10";
    let words: Vec<_> = crate::lex(s)
        .into_iter()
        .filter(|t| !t.kind.is_trivia())
        .map(|t| t.text(s))
        .collect();
    assert_eq!(
        words,
        [
            "0", "..", "3", "0x1e", "-", "2", "1", ".", "e2", "1.0e2", "..", "3", "0b10", ""
        ]
    );
}

// @ref LLP 0045.000.000#revision — exactly the same guard selection,
// including the fallback once 32 guards are consumed.
#[test]
fn predicate_sugar_preserves_guard_slots_and_loop_headers() {
    let list = (0..16).map(|n| n.to_string()).collect::<Vec<_>>();
    let manual = list
        .iter()
        .map(|n| format!("i=={n}"))
        .collect::<Vec<_>>()
        .join(" or ");
    for n in [0, 15, 16, 17, 29, 30, 31, 32] {
        for (pred, explicit, suffix) in [
            (
                format!("i in ({})", list.join(",")),
                format!("({manual})"),
                " or s[i]==0",
            ),
            ("0<=i<hi".into(), "(i>=0 and i<hi)".into(), " and s[i]==0"),
        ] {
            let guard = if suffix.starts_with(" or") {
                "i>=s.len or "
            } else {
                "i<s.len and "
            };
            let prefix = guard.repeat(n);
            let src = format!(
                "fn pick(s:Slice[u32], i,hi:u32)->bool:\n  if {prefix}{pred}{suffix}: return true\n  return false\n"
            );
            assert_eq!(
                lower(&src).unwrap(),
                lower(&src.replace(&pred, &explicit)).unwrap()
            );
        }
    }
    let src = "fn pick(i,x:u32)->bool:
  for j in (0)..<x:
    if not i in (0, x) and not 0<j<=x: return true
  return i in (1,2) or 2<=i<=3
";
    let manual = src
        .replace("i in (0, x)", "(i==0 or i==x)")
        .replace("0<j<=x", "(j>0 and j<=x)")
        .replace("i in (1,2)", "(i==1 or i==2)")
        .replace("2<=i<=3", "(i>=2 and i<=3)");
    let expected = lower(&manual).unwrap();
    for layout in [Layout::Compact, Layout::Spaces, Layout::Readable] {
        let text = format(src, layout).unwrap();
        assert!(text.contains("i in ("));
        assert_eq!(format(&text, layout).unwrap(), text);
        assert_eq!(lower(&text).unwrap(), expected);
    }
}

#[test]
fn membership_of_a_field_has_the_explicit_equality_guards() {
    for n in [2, 7, 16] {
        let items = (1..=n).map(|i| i.to_string()).collect::<Vec<_>>();
        let pred = format!("row.op in ({})", items.join(","));
        let disjunction = items.iter().map(|i| format!("row.op=={i}")).collect::<Vec<_>>().join(" or ");
        let src = format!("record Row:\n  op: u32\nfn consume(flag:bool)->bool:\n  return flag\nfn pick(row:Row,b:Slice[u8])->bool:\n  if not {pred} or b.len==0: return false\n  let flag=consume(flag:{pred})\n  return flag and consume(flag:{pred} and b[0]==1)\n");
        let manual = src.replace(&pred, &format!("({disjunction})"));
        let expected = lower(&manual).unwrap();
        assert_eq!(lower(&src).unwrap(), expected);
        for layout in [Layout::Compact, Layout::Spaces, Layout::Readable] {
            let text = format(&src, layout).unwrap();
            assert_eq!(format(&text, layout).unwrap(), text);
            assert_eq!(lower(&text).unwrap(), expected);
        }
    }
}

// @ref LLP 0045.000.001#revision — avoid accidentally accepting a
// fragment of a larger expression with different evaluation semantics.
#[test]
fn predicate_sugar_rejects_calls_and_partial_operands() {
    for lhs in ["x", "x.y"] {
        let src = format!("fn test(x:u32)->bool:\n  {lhs} in (1,2)\n  return true\n");
        assert!(lower(&src).unwrap_err().contains("explicit return"));
    }
    for lhs in ["f(i)", "a[i]", "row.inner.i", "a[i].op", "f(i).op"] {
        let src = format!("fn test(i:u32)->bool:\n  return {lhs} in (0,1)\n");
        assert!(lower(&src).unwrap_err().contains("bare name before in"));
    }
    for bad in [
        "i in ()",
        "i in (x)",
        "i in (x,)",
        "i in (,x)",
        "i in (0,0)",
        "i in (1, f())",
        "i in (0,x+1)",
        "f() in (1,2)",
        "a+i.op in (1,2)",
        "ok == not i.op in (1,2)",
        "i.op in (1,2)<3",
        "0<i.op<3",
        "i in (1,2)==true",
        "i in (1,2)+3",
        "a+i in (1,2)",
        "ok == not 0<i<x",
        "ok == not not 0<i<x",
        "ok == not i in (1,2)",
        "ok == not not i in (1,2)",
        "i in (1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17)",
        "f()<i<x",
        "a+1<i<x",
        "a<i<x+1",
        "a<i<f()",
        "a<i<x.y",
        "a<f()<x",
        "a<i==x",
        "a>i>x",
        "a<i>x",
        "a<i<x<y",
        "a<xs[i]<x",
    ] {
        let src = format!("fn test(i,x:u32)->bool:\n  return {bad}\n");
        assert!(lower(&src).is_err(), "{bad}");
    }
}

// @ref LLP 0045.000.003#revision — keep escaped bytes and source locations.
#[test]
fn chunks_are_one_literal_in_every_lowering() {
    let src = r#"const DATA: Slice[u8]=
  b"//\0" // bytes

  // middle
  b"1\\"
  b"\x00\""
  b""
pub fn size()->u32:
  return DATA.len
"#
    .replace('\n', "\r\n");
    let expected = lower(
        r#"const DATA: Slice[u8]=b"//\01\\\x00\""
pub fn size()->u32:
  return DATA.len
"#,
    )
    .unwrap();
    let (b, _, map) = super::lower_mapped(&src).unwrap();
    assert_eq!(b, expected);
    assert_eq!(map.row_at(0).unwrap().line, 1);
    assert_eq!(map.line(9).unwrap().parent, Some(8));
    let (joined, _, joined_map) = super::lower_join_input(&src).unwrap();
    assert_eq!(joined, expected);
    for m in [&map, &joined_map] {
        assert_eq!(m.row_at(b.find("//").unwrap() as u32).unwrap().line, 1);
        for n in [2, 5, 6, 7] {
            assert_eq!(m.line(n).unwrap().parent, Some(1));
            assert!(m.generated_lines(&b, n).is_empty());
        }
    }
    let inserted = src.replacen("  // middle", "  b\"x\"\r\n  // middle", 1);
    let (added, _, updated) = super::lower_mapped(&inserted).unwrap();
    assert_ne!(added, b);
    assert_eq!(updated.line(4).unwrap().parent, Some(1));
    assert_eq!(updated.line(10).unwrap().parent, Some(9));
    for layout in [Layout::Compact, Layout::Spaces, Layout::Readable] {
        let pretty = format(&src, layout).unwrap();
        assert!(pretty.contains("// middle"));
        assert_eq!(format(&pretty, layout).unwrap(), pretty);
        assert_eq!(lower(&pretty).unwrap(), expected);
    }
    for bad in [
        "",
        "  // no bytes",
        "    b\"a\"",
        "  b\"x\" b\"y\"",
        "  b\"\\x0\"\n  b\"1\"",
        "  b\"\\q\"",
        "  123",
    ] {
        let s = format!("const DATA: Slice[u8]=\n{bad}\npub fn size()->u32:\n  return DATA.len\n");
        assert!(lower(&s).is_err(), "{bad}");
    }
    assert!(
        lower(&src.replace("1\\\\", "\\q"))
            .unwrap_err()
            .contains("K line 5")
    );
    for bad in [
        src.replace("const DATA", "pub const DATA"),
        src.replace("Slice[u8]", "Slice[u32]"),
    ] {
        assert!(lower(&bad).is_err());
    }
}

// @ref LLP 0046.047.000#revision — a group must expand to the same
// checked scalar operations, down to the ordinary expression tokens.
#[test]
fn adjacent_bindings_are_ordered_and_mapped() {
    let src = "fn read(data:Slice[u32], i:u32)->u32:\n  let [a,b]=data[i..+2]\n  return a^b\n";
    let hand = src.replace("let [a,b]=data[i..+2]", "let a=data[i]\n  let b=data[i+1]");
    let (beam, _, map) = super::lower_mapped(src).unwrap();
    assert_eq!(beam, lower(&hand).unwrap());
    for item in ["let a", "let b"] {
        assert_eq!(
            map.statement_at(beam.find(item).unwrap() as u32)
                .unwrap()
                .line,
            2
        );
    }
    for body in [
        "let [i,b]=data[i..+2]",
        "let [a,data]=data[i..+2]",
        "let [a,a]=data[0..+2]",
        "let [a,b]=data[i..+02]",
        "let [a,b]=data[i..+3]",
        "let [a,b]=data[i..<2]",
        "let [a,b]=data[f()..+2]",
        "var [a,b]=data[i..+2]",
        "let [a,b]=data[i..+%2]",
        "if i==0: let [a,b]=data[i..+2]",
    ] {
        assert!(
            lower(&src.replace("let [a,b]=data[i..+2]", body)).is_err(),
            "{body}"
        );
    }
    for file in [
        src,
        "fn scan(data:Slice[u32])->u32:\n  for i in blocks_from_end(data.len,3):\n    let [a,b,c]=data[i..+3]\n    return a^b^c\n  return 0\n",
    ] {
        for layout in [Layout::Compact, Layout::Spaces, Layout::Readable] {
            let out = format(file, layout).unwrap();
            assert_eq!(lower(&out).unwrap(), lower(file).unwrap());
            assert_eq!(format(&out, layout).unwrap(), out);
        }
    }
}

// @ref LLP 0046.047.001#final-trial-contract — only a complete
// loop header can denote groups. Keep user calls and edit checks.
#[test]
fn block_headers_do_not_capture_user_calls() {
    let src = "fn blocks(edit v:Slice[u32], k:u32)->u32:\n  return k\nfn scan(n:u32)->u32:\n  for i in blocks(n,2):\n    return i\n  return 0\n";
    assert!(lower(src).is_ok());
    assert!(
        lower(&src.replace("blocks(n,2):", "blocks(n,2)..<n:"))
            .unwrap_err()
            .contains("mutates")
    );
    for v in [
        "blocks(n,0)",
        "blocks(n,k)",
        "blocks(n,04)",
        "blocks(n,4294967296)",
        "blocks(f(),2)",
        "reverse_blocks(n,2)",
    ] {
        assert!(lower(&src.replace("blocks(n,2)", v)).is_err(), "{v}");
    }
    assert!(lower(&src.replace("for i in", "for _ in")).is_err());
    assert!(
        lower(&src.replace(
            "    return i",
            "\n    // comment\n    invariant i<=n\n    return i"
        ))
        .unwrap_err()
        .contains("explicit range")
    );
}

// @ref LLP 0046.047.002#revision — equal values in different
// literal bases warn, preserving the original disjunction.
#[test]
fn membership_values_preserve_program_meaning() {
    let test = |terms| {
        super::lower_mapped(&format!(
            "fn pick(x:u64)->bool:\n  return not x in ({terms})\n"
        ))
    };
    for (terms, n) in [
        ("66,0x42", 1),
        ("0b1000010,6_6", 1),
        ("010,8", 0),
        ("010,10", 1),
        ("x,x", 0),
        ("0,0x00,0b0", 2),
        ("18446744073709551615,0xffffffffffffffff", 1),
    ] {
        let (beam, _, map) = test(terms).unwrap();
        assert_eq!(map.membership_warnings.len(), n, "{terms}");
        assert!(beam.contains("||"));
    }
    let src = "fn p(x:u64)->bool:\n  if x==1: return true\n  else if x==2: return false\n  return x in (66,0x42)\n";
    let (_, _, map) = super::lower_mapped(src).unwrap();
    assert_eq!(map.membership_warnings.len(), 1);
    assert_eq!(map.membership_warnings[0].0, map.line(4).unwrap().span);
    assert!(test("0x42,0x42").unwrap_err().contains("repeated"));
    for bad in ["0,0xZZ", "0,340282366920938463463374607431768211456"] {
        let e = test(bad).unwrap_err();
        assert!(!e.contains("both mean"), "{e}");
    }
}
