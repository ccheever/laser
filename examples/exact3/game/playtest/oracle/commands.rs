use crate::{clock::field, emit};
fn body(kind: u8, wire: Vec<u8>, reply: &str) {
    let mut row = vec![kind];
    field(&mut row, &wire);
    row.extend(
        reply
            .split_once("\"data\":")
            .unwrap()
            .1
            .strip_suffix("}")
            .unwrap()
            .as_bytes(),
    );
    emit("reply", &row);
}

pub fn run() {
    for (tag, tail) in [
        (1, r#""kind":"press","action":"α""#),
        (2, r#""kind":"release","action":"a""#),
        (3, r#""kind":"release_all""#),
        (4, r#""kind":"reset_input""#),
        (5, r#""kind":"tap","action":"go""#),
        (5, r#""kind":"tap","action":"go","hold_ticks":5"#),
        (6, r#""kind":"axis","name":"angle","value":[-1,2.5]"#),
        (7, r#""kind":"pointer","phase":"up","x":1,"y":0"#),
        (8, r#""kind":"drag","from":[0,0],"to":[1,1]"#),
        (
            9,
            r#""kind":"flick","from":[0,0],"velocity_px_s":[600,0],"duration_ms":100"#,
        ),
        (10, r#""kind":"detent_drag","from":[0,0],"to":[2,3]"#),
        (11, r#""kind":"longpress","at":[1,2]"#),
        (13, r#""kind":"message","payload_hex":"abcd","topic":"t""#),
    ] {
        let mut s = new_session();
        let line = format!(r#"{{"op":"input",{} }}"#, tail);
        let reply = handle_json_line(&mut s, &line);
        assert!(reply.starts_with("{\"ok\":true"), "{reply}");
        let mut wire = vec![];
        let kind = match tag {
            3 => {
                wire.extend(0u64.to_le_bytes());
                14
            }
            4 => {
                wire.resize(17, 0);
                15
            }
            9 => {
                wire.extend(6u64.to_le_bytes());
                wire.extend(60f32.to_le_bytes());
                wire.extend(0f32.to_le_bytes());
                16
            }
            11 => {
                wire.extend(1f32.to_le_bytes());
                wire.extend(2f32.to_le_bytes());
                17
            }
            _ => 5,
        };
        body(kind, wire, &reply);
        let d: RecordedDrive = exact_game_data::decode(&s.export_drive_bytes().unwrap()).unwrap();
        let mut row = vec![tag];
        field(&mut row, line.as_bytes());
        row.extend(d.inputs.last().map_or(0, |x| x.event.at.0).to_le_bytes());
        if let Some(exact_game_core::InputKind::Pointer(p)) = d.inputs.last().map(|x| &x.event.kind) {
            for n in p.view_size {
                row.extend(n.to_le_bytes());
            }
            for n in p.position {
                row.extend(n.to_le_bytes());
            }
        }
        emit("request", &row);
    }
    for (field_name, code, tail) in [
        ("kind", 10, r#""player":-1"#),
        ("kind", 4, r#""kind":0"#),
        ("player", 7, r#""kind":"press","player":-1"#),
        ("", 15, r#""kind":"press","player":256"#),
        ("gesture_id", 4, r#""kind":"press","gesture_id":false"#),
        ("", 16, r#""kind":"bogus""#),
        ("action", 10, r#""kind":"tap""#),
        ("hold_ticks", 7, r#""kind":"tap","action":"a","hold_ticks":1.5"#),
        ("value", 11, r#""kind":"axis","name":"a","value":"x""#),
        ("value", 12, r#""kind":"axis","name":"a","value":[1]"#),
        ("value", 13, r#""kind":"axis","name":"a","value":[null,0]"#),
        ("value", 14, r#""kind":"axis","name":"a","value":[0,null]"#),
        ("", 17, r#""kind":"pointer","phase":"bad""#),
        ("x", 3, r#""kind":"pointer","phase":"down","x":false"#),
        ("from", 12, r#""kind":"drag","from":[]"#),
        ("entity", 14, r#""kind":"click_owner","entity":[1,-1]"#),
        ("release", 1, r#""kind":"longpress","release":0"#),
        ("", 22, r#""kind":"flick","from":[0,0],"steps":1,"duration_ms":1"#),
        ("", 25, r#""kind":"flick","from":[0,0]"#),
        ("payload_hex", 10, r#""kind":"message","topic":"a""#),
    ] {
        let line = format!(r#"{{"op":"input",{} }}"#, tail);
        let reply = handle_json_line(&mut new_session(), &line);
        assert!(
            reply.starts_with("{\"ok\":false") && reply.contains(field_name),
            "{reply}"
        );
        let mut row = vec![code];
        field(&mut row, line.as_bytes());
        row.extend(field_name.as_bytes());
        emit("invalid", &row);
        let mut detail=vec![];
        field(&mut detail,line.as_bytes());
        let message=reply.split_once("invalid JSON request: ").unwrap().1.split('"').next().unwrap();
        detail.extend(message.as_bytes());
        emit("input_detail",&detail);
    }
    let mut s = new_session();
    for (tag, op) in [(6, "checkpoint"), (7, "restore")] {
        let mut wire = vec![];
        field(&mut wire, b"a");
        wire.extend(0u64.to_le_bytes());
        body(
            tag,
            wire,
            &handle_json_line(&mut s, &format!(r#"{{"op":"{op}","name":"a"}}"#)),
        );
    }
    for (tag, op, bytes) in [
        (8, "export_drive", s.export_drive_bytes().unwrap()),
        (9, "export_save", s.save_bytes()),
        (10, "export_capsule", s.export_capsule_bytes().unwrap()),
    ] {
        let mut wire = vec![];
        if tag == 8 {
            field(&mut wire, &bytes);
        } else {
            field(&mut wire, base64_encode(&bytes).as_bytes());
        }
        wire.extend((bytes.len() as u64).to_le_bytes());
        if tag == 9 {
            wire.extend(s.world_hash().to_le_bytes());
        }
        body(
            tag,
            wire,
            &handle_json_line(&mut s, &format!(r#"{{"op":"{op}"}}"#)),
        );
    }
    let mut wire = 1u32.to_le_bytes().to_vec();
    let line = r#"{"op":"batch","steps":[{"op":"input","kind":"press","action":"a"}]}"#;
    field(&mut wire, br#"{"ok":true,"data":{"accepted":true}}"#);
    wire.push(0);
    body(21, wire, &handle_json_line(&mut s, line));
}

pub fn protocol() {
    for n in [0u64, 1, 32, 6000, 6001, 65536, 65537] {
        let mut s = new_session();
        let reply = handle_json_line(&mut s, &" ".repeat(n as usize));
        let mut row = vec![0];
        row.extend(n.to_le_bytes());
        row.push(!reply.contains("line_too_large") as u8);
        row.push(s.set_max_step_budget(n).is_ok() as u8);
        row.push(s.set_max_checkpoints(n as usize).is_ok() as u8);
        emit("protocol", &row);
    }
    for n in [0u64, 1, 3] {
        for paused in [true, false] {
            let mut s = new_session();
            for _ in 0..n {
                s.press(Player(0), "run").unwrap();
            }
            s.step(2).unwrap();
            if paused {
                s.set_args(&TestArgs { paused: true }).unwrap();
            }
            let mut row = vec![1, s.is_paused() as u8];
            row.extend(s.tick().0.to_le_bytes());
            row.extend((n + paused as u64).to_le_bytes());
            match s.export_drive_bytes() {
                Ok(bytes) => {
                    let drive: RecordedDrive = exact_game_data::decode(&bytes).unwrap();
                    row.push(1);
                    row.extend(drive.pins[0].tick.0.to_le_bytes());
                    row.extend(drive.pins[0].input_cursor.to_le_bytes());
                }
                Err(PlaytestError::PausedWorldCannotExportDrive { .. }) => row.push(0),
                Err(e) => panic!("{e}"),
            }
            emit("protocol", &row);
        }
    }
    for stop in [false, true] {
        for prefix in [false, true] {
            for inner in [false, true] {
                let before = if prefix { r#"{"op":"step","ticks":1},"# } else { "" };
                let item = if inner {
                    r#"{"op":"batch","steps":[{"op":"step","ticks":1},{"op":"bad"}]}"#
                } else {
                    r#"{"op":"bad"}"#
                };
                let line =
                    format!(r#"{{"op":"batch","steps":[{before}{item}],"stop_on_error":{stop}}}"#);
                let mut s = new_session();
                let reply = handle_json_line(&mut s, &line);
                let mut row = vec![
                    2,
                    stop as u8,
                    prefix as u8,
                    inner as u8,
                    s.tick().0 as u8,
                    reply.contains("\"may_have_applied\":true") as u8,
                ];
                row.push(if reply.contains("\"failed_step\":1") {
                    2
                } else if reply.contains("\"failed_step\":0") {
                    1
                } else {
                    0
                });
                emit("protocol", &row);
            }
        }
    }
}
