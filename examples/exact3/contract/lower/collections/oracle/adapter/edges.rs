// Some exports are normally reached only from a consumer outside the
// default Rust suites. Give those projections a real binding-level test.
use super::k;
#[test]
fn theme_and_flow() {
    // The statement token window can include units. Exercise its unit
    // encoder even on corpora that only write strings.
    assert_eq!(format_ffi::cs_known_unit_static(b"em").unwrap(), 5);
    assert_eq!(format_ffi::cs_known_unit_static(b"EM").unwrap(), u32::MAX);
    let mut instruction = [0; 3];
    assert_eq!(k::cl_col_assemble(0x10226, 0, &mut instruction).unwrap(), 3);
    assert_eq!(instruction, [38, 2, 1]);
    let mut record = [0; 6];
    assert_eq!(
        k::cl_col_record(7, &[], &[], &[], b"(", &[], &mut record).unwrap(),
        (6u64 << 32) + 1
    );
    assert_eq!(record, [13, 7, 0, 0, 0, 40]);
    let mut name = [0; 8];
    assert_eq!(k::cl_col_column(4, true, &mut name).unwrap(), 8);
    assert_eq!(&name, b"terminal");
    let mut n = [0.0];
    assert_eq!(k::cl_col_scale(b"space.sm", 4, &mut n).unwrap(), 2);
    assert_eq!(n[0], 1.0);
    assert_eq!(
        k::cl_col_fold(b"calc(4px * 2)", 0, true).unwrap(),
        (1 << 32) | u64::from(8f32.to_bits())
    );
    assert_eq!(k::cl_col_token(b"space.md", 2).unwrap(), 8u64 << 32);
    assert!(k::cl_col_group(b"2px + 3px").unwrap());
    let style = exact_kernel_style::StyleId::MarginTop as u32;
    assert_eq!(
        k::cl_col_style(style, 1, 0, b"1px", 0, 0).unwrap(),
        (1 << 32) | u64::from(1f32.to_bits())
    );
    let mut resolved = [u32::MAX; 3];
    assert_eq!(
        k::cl_col_lookup(
            2,
            7,
            &[1, 1, 1, 1],
            &[7, 7, 0],
            &mut [0; 15],
            &mut [0; 4],
            &mut resolved
        )
        .unwrap(),
        1
    );
    assert_eq!(resolved, [7, 1, 0]);
    assert_eq!(
        k::cl_col_key(&[1, 2, 0, 3, 0, 0, 0, 8, 0, 0, 0], 1, 1, true).unwrap(),
        3
    );
    let mut modes = [0; 8];
    assert_eq!(
        k::cl_col_modes(
            &[0, 1, 2, 1, 0, 2, 3, 4, 5, 1, 0, 3],
            &[10, 11, 12],
            &mut modes
        )
        .unwrap(),
        2
    );
    assert_eq!(modes, [10, 1, 12, 1, 11, 1, 5, 1]);
    let mut pair = [0; 2];
    assert_eq!(
        k::cl_col_function(b"aaa", &[1, 2], 2, &mut [0; 16], &mut pair).unwrap(),
        1
    );
    assert_eq!(pair, [1, 1]);
    let mut order = [7; 3];
    assert_eq!(
        k::cl_col_visits(b"margin-topmarginmargin", &[10, 16, 22], 2, 5, &mut order).unwrap(),
        3
    );
    assert_eq!(order, [1, 0, 2]);
    assert_eq!(
        k::cl_col_class(
            b"aa",
            &[1, 2, 4, 4, 0],
            &[1, 2, 1, 2],
            &[3, 3, 4],
            1,
            &mut [0; 6],
            &mut [0; 5],
            &mut order
        )
        .unwrap(),
        2
    );
    assert_eq!(order[0], 2);
    let mut binding = [0; 5];
    assert_eq!(
        k::cl_col_publish(2, 213, 3, 7, true, 9, b".........(", &mut binding).unwrap(),
        1
    );
    assert_eq!(binding, [0, 213, 3, 7, 1]);
    let mut receipt = [0; 8];
    let mut dst = [0; 16];
    assert_eq!(
        k::cl_col_body(&[7, 0, 0, 0, 10], &[], 1, 2, 1, 9, &mut dst, &mut receipt).unwrap(),
        4
    );
    assert_eq!(dst[..4], [38, 0, 0, 40]);
    assert_eq!(
        k::cl_col_commit(&mut receipt, 1, 2, &dst[..4], b"(", &[]).unwrap(),
        9
    );
    assert_eq!(receipt[5], 1);
    let mut notice = [0; 512];
    let n = k::cl_col_refusal(
        4,
        true,
        b"estimated-item-height",
        b"list",
        b"",
        0,
        0,
        &mut notice,
    )
    .unwrap();
    assert_eq!(&notice[..n as usize],b"`estimated-item-height` estimates the other axis; this list scrolls horizontally, so its estimate is `estimated-item-width`");
    assert_eq!(k::cl_col_inset_order(10, true).unwrap(), 0x0204);
    assert_eq!(k::cl_col_point_flags(&[5, 3], &[0, 0]).unwrap(), 4);
    assert_eq!(
        k::cl_col_measure(b"xs", b"xssm", &[2, 1, 4, 0], 7, true, true).unwrap(),
        3
    );
    assert_eq!(k::cl_col_alias(b"xs", b"xs", true, 7).unwrap(), 2);
    assert_eq!(
        k::cl_col_normalize(false, 2, 1, 0, 1f64.to_bits()).unwrap(),
        0x13f800000
    );
    assert_eq!(k::cl_col_margin(0, (-1f64).to_bits()).unwrap(), 1);
    assert_eq!(k::cl_col_margin_claim(b"margin", 0, 0).unwrap(), 17);
    let mut modes = [0; 3];
    assert_eq!(k::cl_col_mode(&mut modes, true, false, 0).unwrap(), 0);
    assert_eq!(k::cl_col_mode(&mut modes, false, true, 0).unwrap(), 1);
    assert_eq!(k::cl_col_inset_value(4, b"10%").unwrap(), 1);
    assert_eq!(
        k::cl_col_reach(b"-1px", true, true, &mut [0; 4]).unwrap(),
        3
    );
    assert!(k::cl_bind_keep_mounted(true, 2).unwrap());
    assert_eq!(k::cl_check_reveal(&[0, 28], true).unwrap(), 1);
    assert_eq!(k::cl_col_nesting(&[0, 0, 1], &[], false).unwrap(), 3);
}
#[test]
fn served_fields() {
    let types = [1, 2, 0, 1, 7, 0, 1, 1, 7, 0, 0];
    assert_eq!(k::cl_col_coerce(1, 0, 1, 0, 1, &types).unwrap(), 2);
    let mut result = [0; 3];
    assert_eq!(
        k::cl_col_shape(1, 7, &[8], &[0], &types, &[8], &mut [0; 2], &mut result).unwrap(),
        2
    );
    assert_eq!(result, [0, 6, 7]);
    let mut visit = [u32::MAX; 4];
    assert_eq!(
        k::cl_col_write_visits(
            1,
            2,
            0,
            2,
            7,
            &[8, 9],
            &[2, 0, 0, 1, 0, 0, 1, 1, 0, 0, 1],
            &mut visit
        )
        .unwrap(),
        2
    );
    assert_eq!(visit, [1, 0, 0, 1]);
    let mut fragment = [0; 8];
    assert_eq!(
        k::cl_col_instruction(&[7, 0, 0, 1, 10], 1, 0, 2, 4, &mut fragment).unwrap(),
        3
    );
    assert_eq!(fragment[..3], [38, 1, 0]);
    let mut ids = [u32::MAX; 3];
    assert_eq!(k::cl_col_symbols(b"aba", &[1, 2, 3], &mut ids).unwrap(), 0);
    assert_eq!(ids, [0, 1, 0]);
    assert_eq!(k::cl_col_order_field(&ids, 12, 17).unwrap(), 12);
    let slots = [0, 0, 1, 0, 0];
    assert_eq!(k::cl_col_slot_owner(&slots, 3).unwrap(), 1);
    let mut pair = [0; 2];
    assert!(k::cl_col_binding(&slots, &[1, 2, 3, 4, 5], 0, &mut pair).unwrap());
    assert_eq!(pair, [4, 5]);
    let entities = vec![0; 65_537];
    let mut work = [0; 9];
    for (n, expected) in [(0, 5), (1, 2), (65_536, 2), (65_537, 5)] {
        let fields = &entities[..n];
        assert_eq!(
            k::cl_col_schema(fields, fields, 0, true, &mut [], &mut work).unwrap(),
            expected
        );
    }
    assert_eq!(work, [0; 9]);
    assert!(k::cl_origin_serves(b"items", b"items").unwrap());
    assert_eq!(k::cl_col_served(0, 0, 1, &[], &[]).unwrap(), 1);
    assert_eq!(k::cl_col_mapping(&[3], &[7, 1], 3, &mut [0; 3]).unwrap(), 1);
    assert_eq!(
        k::cl_col_paths(b"", &[1], &mut [], &mut [], &mut []).unwrap(),
        u32::MAX
    );
    assert!(k::cl_origin_set_paging(&mut [0; 6], 1).unwrap());
    assert_eq!(k::cl_col_row_field(4, 2, true).unwrap(), 258);
}

// Many calls in the application suite return ordinary success (zero).
// Exercise nonzero observations too so replacing a binding with a
// successful default cannot pass the test assertions.
#[test]
fn refusal_and_output() {
    let display = k::cl_col_attr(b"display").unwrap();
    let flex = k::cl_col_string(b"flex").unwrap();
    let row = [display, flex, 4, 0];
    assert!(k::cl_row_list(&row).unwrap());
    assert_eq!(
        k::cl_check_collection(true, &[1, 0, 1, 0], 0, 0, 0, false).unwrap(),
        14
    );
    let mut buffer = [0; 128];
    let mut diagnostic = [0; 9];
    assert_eq!(
        k::cl_check_collection_port(&[0, 0, 1, 1, 2, 0], b"a", b"", &mut buffer, &mut diagnostic)
            .unwrap(),
        1
    );
    assert_eq!(&buffer[..diagnostic[1] as usize], b"lower-collection-port");
    assert_eq!(
        k::cl_col_finalize(&mut [0; 3], 1, 2, true, true, false, u32::MAX).unwrap(),
        3
    );
    assert_eq!(k::cl_col_flow(&[18, 14, 4, 0], false, false).unwrap(), 15);
    assert_eq!(k::cl_col_held(5, false).unwrap(), 514);
    assert_eq!(k::cl_col_inset(b"scroll-padding-top", false).unwrap(), 1);
    let mut ops = [0; 2];
    assert_eq!(k::cl_col_locals(0, 1, 2, 0, 0, &mut ops).unwrap(), 1);
    assert_eq!(ops[0], exact_plan::Opcode::BindLocal as u32);
    assert_eq!(k::cl_col_template(true, true, true).unwrap(), 3);
}

#[test]
fn checked_work_limits() {
    use super::work_abi::{within_admission_bound, within_descriptor_bound};
    use std::panic::catch_unwind;

    assert!(!within_descriptor_bound(Default::default(), 991_146_299));
    assert!(catch_unwind(|| within_descriptor_bound(Default::default(), 991_146_300)).is_err());
    assert!(within_admission_bound(u32::MAX, 1_431_655_765));
    assert!(catch_unwind(|| within_admission_bound(0, 1_431_655_766)).is_err());

    // 65,537 sites times (one initial pass + 65,534 distinct offsets).
    let mut offsets: Vec<u32> = (0..65_534).collect();
    offsets.extend([0, 1, 2]);
    let mut table = vec![0; 1 << 18];
    assert_eq!(
        k::cl_col_filter_visits(&offsets, &mut table).unwrap(),
        u64::from(u32::MAX)
    );
    offsets[65_536] = u32::MAX;
    assert_eq!(
        k::cl_col_filter_visits(&offsets, &mut table).unwrap(),
        u64::MAX
    );
}

#[test]
fn deep_document_literals() {
    use contract_syntax::{Expr, Span, UnOp};
    let span = Span::default();
    for number in [0.0, -0.0, 1.25, f64::INFINITY, f64::NAN] {
        let mut expr = Expr::Number(number, span);
        for depth in 0..=1001 {
            if matches!(depth, 0 | 1 | 999 | 1000 | 1001) {
                let expected = crate::values::numeric_literal(&expr).unwrap();
                let actual = crate::collection::numeric_literal(&expr).unwrap();
                if expected.is_nan() {
                    assert!(actual.is_nan());
                } else {
                    assert_eq!(actual.to_bits(), expected.to_bits(), "depth {depth}");
                }
            }
            expr = Expr::Unary(UnOp::Neg, Box::new(expr), span);
        }
        let other = Expr::Unary(UnOp::Not, Box::new(expr), span);
        assert!(crate::values::numeric_literal(&other).is_none());
        assert!(crate::collection::numeric_literal(&other).is_none());
    }
    // The original generated projection overflowed a normal test thread
    // stack here. Avoid making recursive Drop part of the test.
    let mut deep = Expr::Number(-0.0, span);
    for _ in 0..4096 {
        deep = Expr::Unary(UnOp::Neg, Box::new(deep), span);
    }
    assert_eq!(
        crate::collection::numeric_literal(&deep).unwrap().to_bits(),
        crate::values::numeric_literal(&deep).unwrap().to_bits()
    );
    while let Expr::Unary(_, inner, _) = deep {
        deep = *inner;
    }
    let mut list = Expr::Number(1.0, span);
    for _ in 0..1000 {
        list = Expr::List(vec![list], span);
    }
    assert!(crate::values::numeric_literal(&list).is_none());
    assert!(crate::collection::numeric_literal(&list).is_none());
}

#[test]
fn statement_boundary() {
    // The Rust parser refuses the second statement at column 11. Without
    // K's close operation, both assignments are silently accepted.
    let source = "component A:\n  action start:\n    x = 1 x = 2\n  view:\n    text \"ok\"\n";
    let error = contract_syntax::parse(source).unwrap_err();
    assert_eq!(error.id, "syntax-expected-newline");
    assert_eq!(error.message, "expected end of line, found `x`");
    assert_eq!(
        (error.span.line, error.span.col, error.span.end_col),
        (3, 11, 12)
    );
}

#[test]
fn report_location() {
    // The first attribute, container and key are all different sites.
    let mut word = [0; 9];
    let mut bytes = [0; 768];
    let mut scratch = [0; 736];
    let mut sites = [0; 24];
    for (i, n) in sites.iter_mut().enumerate() { *n = i as u32; }
    for (result, id, index) in [
        (14, "lower-collection-unbounded", 0),
        (25, "lower-reorder-key", 1),
        (0x100000011, "lower-collection-edge", 3),
    ] {
        let handle = k::cl_col_report(7, 0, result, false, 2, 1, &[], &sites, b"xreachend",
            &[1,9], b"list", b"number", &mut scratch, &mut word, &mut bytes).unwrap();
        assert_eq!(handle as usize, 6 * index + 1);
        assert_eq!(word[4..], sites[6*index+1..6*index+6]);
        assert_eq!(&bytes[..word[1] as usize], id.as_bytes());
        assert!(word[3] > word[2]);
    }
}

#[test]
fn origin_services() {
    // Keep the underlying exports covered as well as the shared job.
    let mut index = [0; 3];
    let span = [1, 2, 3, 4];
    assert!(k::cl_col_read_index(&span, &mut index).unwrap());
    assert_eq!(k::cl_origin_subject(&span, &index, &span, &mut [0; 5]).unwrap(), 1);
    assert_eq!(k::cl_col_draft(&[3], 7, &mut [0; 4], &mut [0; 4]).unwrap(), 0x100000007);
    let mut slots = [0; 5];
    let mut work = [0; 9];
    let writes = [1, 2, 3, 4, 0, 1];
    let events = [6, 0];
    assert_eq!(k::cl_declare_origin(&events, &span, &writes, &mut [], &mut slots, &mut work).unwrap(), 0);
    assert_eq!(slots[2], 1);
    assert_eq!(k::cl_origin_encode(&[0; 6], 1, 1, false, false, false, false, &mut [0; 8], &mut work).unwrap(), 1);
    let mut job = [0; 24];
    let mut drafts = [0; 4];
    let mut buckets = [0; 4];
    assert_eq!(k::cl_col_job_prepare(29, 11, 0, 12, &span, &writes, &[13], &events,
        &span, &mut job, &mut [0; 6], &mut index, &mut [], &mut slots, &mut drafts,
        &mut buckets, &mut work).unwrap(), 1);
    assert_eq!(k::cl_col_job_draft(&mut job,29,11,7,&[3],&mut drafts,&mut buckets).unwrap(),0x100000007);
    assert_eq!(k::cl_col_job_named(&job, 29, 11, 0, &[13], &slots).unwrap(), 13);
    assert_eq!(k::cl_col_job_finish(&mut job, 29, 11, 42, false, u32::MAX).unwrap(), 0xc00000004);
    assert_eq!(k::cl_col_job_finish(&mut job, 29, 11, 42, false, 1).unwrap(), 0x100000002);
}

#[test]
fn wrong_axis() {
    let source = r#"component App:
  view:
    list virtualized=true height=384 estimated-item-width=48:
      for n in range(10) key=n:
        text "Row" height=20
"#;
    let file = contract_syntax::parse(source).unwrap();
    let checked = contract_types::check(&file, lower::tags::style).unwrap();
    let analysis = contract_analyze::check(&checked).unwrap();
    let error = lower::lower(&checked, &analysis, None).err().unwrap();
    assert_eq!(error.id,"lower-collection-estimate");
    assert_eq!(error.span.line,3);
    assert_eq!(error.message,"`estimated-item-width` estimates the other axis; this list scrolls vertically, so its estimate is `estimated-item-height`");
}
