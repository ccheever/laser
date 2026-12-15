// Compiled against both the original crate and its test overlay.
pub fn audit_probe() -> String {
    use subject::{seam, Causes, Context2d, Font};
    let flags = Causes::MOUNT.with(Causes::FRAME);
    let causes = (
        flags.has(Causes::MOUNT),
        flags.has(Causes::SIZE),
        flags.primary(),
        flags.names(),
        flags.is_empty(),
        Causes(0).is_empty(),
    );
    let ctx = Context2d::new();
    let invalid = ctx
        .create_pattern_with_image_handle("sample", "invalid")
        .err();
    let valid = ctx
        .create_pattern_with_image_handle("sample", "repeat")
        .is_ok();
    for i in 0..26216 {
        ctx.fill_rect(i as f64, 0., 1., 1.);
    }
    let lengths: Vec<_> = ctx.take_lists().iter().map(Vec::len).collect();
    let fonts = [-10., f64::NAN, f64::NEG_INFINITY].map(|size| {
        let mut font = Font::default();
        font.size = size;
        font.serialize()
    });
    ctx.set_letter_spacing(&format!("1e{}px", "0".repeat(65)));
    let spacing = ctx.letter_spacing();
    let data = seam::base64_decode("YWJj");
    let reply = seam::reply(r#"{"lists":["YWJj"],"frame":true,"notes":["hello"]}"#);
    let path = subject::Path2d::new();
    let exceptions = [
        path.arc(0., 0., -0.125, 0., 1.).unwrap_err(),
        path.arc_to(1., 2., 3., 4., -5.).unwrap_err(),
        path.round_rect_with_radii(0., 0., 2., 3., &[]).unwrap_err(),
    ];
    let more = (more(), exceptions, pen_probe(), subject::Frame::default());
    format!(
        "{more:?} {causes:?} {invalid:?} {valid} {lengths:?} {fonts:?} {spacing} {data:?} {reply:?}"
    )
}

fn more() -> String {
    use subject::{
        color, context, font, list, Context2d, DrawError, Font, Matrix, Path2d, TextEngine,
    };
    let style = (
        color::alpha_text(0.51),
        subject::composite_clips_extent(2),
        DrawError::from("invalid").to_string(),
        list::Malformed("invalid".into()).to_string(),
    );
    let raw = font::Estimate.measure(&font::TextRun {
        text: "abc",
        font: &Font::default(),
        rtl: false,
        kerning: 0,
        letter_spacing: 1.,
        word_spacing: 2.,
    });
    let metrics = (
        font::length_px("1em", true),
        font::align_fraction(1, true),
        font::baseline_shift(&raw, 1),
        raw.to_array(),
    );
    let mut writer = list::Writer::new();
    let mut args = vec![];
    list::text_operands("hello", &mut args);
    writer.op(list::Op::Font, &args);
    let n = writer.ops();
    let bytes = writer.finish();
    let rec = list::records(&bytes).unwrap();
    let op = list::Op::from_code(rec[0].op as u32).unwrap();
    let text = (op.name(), op.arity(), n, list::text_at(&rec[0], 0));
    let ctx = Context2d::new();
    let env = context::Env::default();
    let table = context::images_in(&env.images);
    ctx.set_env(env);
    ctx.draw_image_with_image_handle("img", 1., 2.).unwrap();
    table.answer("img", Ok((3, 4)), &[]);
    ctx.draw_image_with_image_handle("img", 1., 2.).unwrap();
    let pattern = ctx
        .create_pattern_with_image_handle("img", "repeat-x")
        .unwrap()
        .unwrap();
    pattern.set_transform(&Matrix::default()).unwrap();
    ctx.set_fill_style_canvas_pattern(&pattern);
    let gradient = ctx.create_linear_gradient(0., 0., 2., 3.).unwrap();
    let equal = (gradient == gradient.clone(), pattern == pattern.clone());
    let path = Path2d::new();
    path.add_path(&Path2d::new_with_path_string("M0 0L1 1"));
    let other = path.clone();
    other.add_path(&other);
    ctx.stroke_with_path(&other);
    ctx.stroke_with_path(&path);
    format!(
        "{style:?} {metrics:?} {text:?} {equal:?} {:?}",
        ctx.take_lists()
    )
}

fn pen_probe() -> String {
    use subject::{color, Context2d};
    let c = Context2d::new();
    let mut got = Vec::new();
    for name in [
        "invalid",
        "round",
        "square",
        "butt",
        "bevel",
        "miter",
        "low",
        "high",
        "medium",
        "copy",
        "luminosity",
        "source-over",
        "",
    ] {
        c.set_line_cap(name);
        c.set_line_join(name);
        c.set_global_composite_operation(name).unwrap();
        c.set_image_smoothing_quality(name);
        got.push((
            c.line_cap(),
            c.line_join(),
            c.global_composite_operation(),
            c.image_smoothing_quality(),
        ));
    }
    c.save();
    c.set_image_smoothing_enabled(false);
    c.set_line_dash(&[1., -0., 2.]).unwrap();
    c.set_line_dash(&[f64::NAN]).unwrap();
    let saved = (c.image_smoothing_enabled(), c.get_line_dash());
    c.restore();
    let restored = (c.image_smoothing_enabled(), c.get_line_dash());
    let mut colors = vec![];
    color::link_wide();
    for s in [
        "red",
        "red",
        "none",
        "currentColor",
        "color(display-p3 0.2 0.5 1)",
        "color(display-p3 0.2 0.5 1)",
        "green",
        "blue",
        "black",
        "transparent",
        "#112233",
        "red",
        "#123",
        "#444",
        "green",
        "red",
        "currentColor",
    ] {
        c.set_fill_style_str(s);
        colors.push(c.fill_style());
    }
    format!(
        "{got:?} {saved:?} {restored:?} {colors:?} {:?}",
        c.take_lists()
    )
}
