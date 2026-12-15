use super::*;
use canvas_capture::*;
use values::{blob, le_word};

pub fn harvest() {
    for s in [
        "",
        "  \r\n# app\n\n",
        "net.fetch https:\nenv.launch API_BASE_URL\nenv.launch PICTURES",
        "fs.read \"C:\\\\With Space\\\\雪\"\nfs.write \"doc:/chosen/a b\"",
        "# app\nauth.session https://login.test\nnet.fetch https://API.example\nsecret.keep camelCase\ndoc.keep",
        "net.fetch HTTPS:\nnet.websocket wss://feed.example\nnet.websocket ws:",
        "net.fetch\u{c}https://api.example\n# back\u{8}space\n# line\u{2028}separator\n# paragraph\u{2029}separator",
        "net.fetch https://*.example.test\nnet.websocket wss://*.example.test:81",
        "net.fetch local-network\nnet.websocket local-network development",
        "secret.keep token user-presence\nenv.read TEST\nstorage.kv a\nfs.write app:/data\nsqlite.open app:/db",
        "bogus bad\n\nsecret.keep UPPER\nfs.read /tmp/x",
    ] {
        bytes(
            format!(
                "seam_test_normalized(s: {},edit dst: buf.as_mut_slice())",
                lit(s)
            ),
            grants::normalized_json(s).as_bytes(),
        );
    }
    for (physical, ios, web) in [
        (0, false, false),
        (123457, true, false),
        (u64::MAX, false, false),
        (0, false, true),
    ] {
        let l = if web {
            assert_eq!(Limits::default(), Limits::WEB);
            Limits::default()
        } else {
            Limits::native(physical, ios)
        };
        println!(
            "seam_test_limits(physical: {physical},ios: {ios},web: {web},side: {},area: {},budget: {})",
            l.max_side, l.max_area, l.budget
        )
    }
    for raw in [
        "{}",
        "!",
        r#"{"lists":["AQID","AA=="],"frame":true,"error":"failed","notes":["snow 雪"]}"#,
        r#"{"lists":["!"]}"#,
        r#"{"unknown":true}"#,
    ] {
        let r = DrawReply::from_seam(raw);
        let mut want = vec![0, r.wants_frame as u8];
        if let Some(e) = r.error {
            blob(&mut want, &e)
        } else {
            want.extend([255; 4])
        }
        le_word(&mut want, r.lists.len());
        for v in r.lists {
            le_word(&mut want, v.len());
            want.extend(v)
        }
        le_word(&mut want, r.notes.len());
        for v in r.notes {
            blob(&mut want, &v)
        }
        bytes(
            format!(
                "seam_test_draw_reply(s: {},edit dst: buf.as_mut_slice())",
                lit(raw)
            ),
            &want,
        );
    }
    for c in [0, 1, 6, 127, 3, 4] {
        let frame = exact_canvas::Frame {
            time: 1.25,
            mounted: 0.,
            cause: exact_canvas::Causes(c),
            width: 40.,
            height: 20.,
            pixel_width: 80,
            pixel_height: 40,
            scale: 2.,
        };
        let keys = ["a".to_owned(), "b".to_owned()];
        let req = DrawRequest {
            canvas: 5,
            generation: 7,
            seq: 11,
            surface: "s",
            args: if matches!(c, 3 | 4) {
                &[Value::Bool(true), Value::Unit]
            } else {
                &[]
            },
            names: if c == 3 { &keys } else { &[] },
            frame,
            current_color: (c == 3).then_some(exact_canvas::Rgba {
                r: 10,
                g: 20,
                b: 30,
                a: 0.5,
            }),
            p3: c == 127,
            rtl: c == 6,
        };
        bytes(
            format!("seam_test_draw(c: {c},edit dst: buf.as_mut_slice())"),
            req.json().as_bytes(),
        )
    }
    for raw in [
        r#"{"surface":"sketch","path":"app:/tmp/a.png"}"#,
        r#"{"surface":"s","path":"app:/tmp/a.jpg","type":"Image/JPEG","quality":0.5}"#,
        r#"{"surface":"s","path":"app:/tmp/a.jpg","type":"image/jpeg","quality":1.5}"#,
        r#"{"surface":"s","path":"app:/tmp/a.jpg","type":"image/jpeg","quality":"high"}"#,
        r#"{"surface":"s","path":"app:/tmp/a.png"}"#,
        "bad",
    ] {
        let mut q = Request::post_json(CANVAS_URL, raw);
        q.fetch = Some(42);
        q.due_ms = Some(100);
        q.wake_ms = Some(200);
        from_fetch(&mut q);
        let Some(SurfaceRequest::Canvas {
            name,
            path,
            encoding,
            ..
        }) = q.surface.as_deref()
        else {
            panic!()
        };
        println!(
            "seam_test_canvas_fetch(s: {},name: {},path: {},media: {},present: {},bits: {})",
            lit(raw),
            lit(name),
            lit(path),
            lit(&encoding.media_type),
            encoding.quality.is_some(),
            encoding.quality.unwrap_or_default().to_bits()
        )
    }
    let capture = CanvasCapture {
        view: 3,
        lifetime: 1,
        generation: 0,
        sequence: 1,
        job: None,
        path: "app:/tmp/a.png".into(),
        width: 40,
        height: 20,
        scale: 2.,
        encoding: Encoding::default(),
    };
    for (reject, a, b, result) in [
        (
            false,
            capture.path.as_str(),
            "image/png",
            capture.captured("image/png"),
        ),
        (
            true,
            "NotFoundError",
            "no canvas",
            refused("NotFoundError", "no canvas"),
        ),
    ] {
        let Outcome::Response(r) = &result else {
            panic!()
        };
        bytes(
            format!(
                "seam_canvas_image(path: {},media: {},width: 40,height: 20,scale: {},refused: {reject},edit dst: buf.as_mut_slice())",
                lit(a),
                lit(b),
                2f64.to_bits()
            ),
            &r.body,
        );
        let e = captured_image(&result).err().unwrap_or_default();
        println!(
            "seam_test_canvas_read(s: {},status: {},error: {})",
            lit(&r.body),
            r.status,
            lit(e)
        );
    }
    for s in [
        "17",
        "0",
        "+42",
        "-1",
        " 3",
        "18446744073709551615",
        "18446744073709551616",
        "",
    ] {
        let r = Response {
            status: 200,
            headers: vec![(BODY_WRITTEN.into(), s.into())],
            body: vec![],
        };
        let written = r.body_written();
        println!(
            "seam_test_written(s: {},ok: {},value: {})",
            lit(s),
            written.is_some(),
            written.unwrap_or(0)
        );
    }
}
