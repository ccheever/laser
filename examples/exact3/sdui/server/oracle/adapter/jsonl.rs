use ss_bindings::ffi as line_ffi;
fn json_string(pool: &[u8], span: u64) -> &str {
    let i = span as u32 as usize;
    std::str::from_utf8(&pool[i..i + (span >> 32) as usize]).unwrap()
}
fn json_value(pool: &[u8], t: &[u64], i: usize) -> Value {
    let payload = t[i + 2];
    let mut j = i + 3;
    let end = t[i] as usize;
    match t[i + 1] {
        0 => Value::Null,
        1 => (payload != 0).into(),
        2 => json_string(pool, payload).into(),
        3 => payload.into(),
        4 => (payload as i64).into(),
        5 => f64::from_bits(payload).into(),
        6 => {
            let mut a = vec![];
            while j < end {
                a.push(json_value(pool, t, j));
                j = t[j] as usize;
            }
            Value::Array(a)
        }
        7 => {
            let mut obj = Map::new();
            while j < end {
                obj.insert(
                    json_string(pool, t[j + 2]).into(),
                    json_value(pool, t, j + 3),
                );
                j = t[j + 3] as usize;
            }
            Value::Object(obj)
        }
        _ => unreachable!(),
    }
}
fn read_line(
    line: &str,
    line_no: usize,
    done: bool,
    counts: &[u32],
) -> Result<Option<(Value, u32)>, JsonlDiagnostic> {
    let n = line.len();
    let mut links = vec![0; n];
    let mut json = vec![0; n * 8 + 32];
    let mut pool = vec![0; n];
    let mut t = vec![0; n * 3 + 3];
    let r = line_ffi::ss_jsonl_line(
        line.as_bytes(),
        done,
        counts,
        &mut links,
        &mut json,
        &mut pool,
        &mut t,
    )
    .unwrap();
    let code = r as u32;
    if code == 9 {
        return Ok(None);
    }
    if code == 1 || code == 2 || code == 8 {
        return Err(JsonlDiagnostic::new(
            line_no,
            "",
            "",
            "JSON_SYNTAX",
            if code == 2 {
                "JSONL line must be a JSON object"
            } else {
                "invalid JSON object"
            },
            Some("emit one valid JSON object per line".into()),
        ));
    }
    let v = json_value(&pool, &t, 0);
    let op = v["op"].as_str().unwrap_or("");
    let field = || json_string(&pool, t[(r >> 32) as usize + 2]);
    let diag = match code {
        3 => JsonlDiagnostic::new(
            line_no,
            "",
            "op",
            "MISSING_FIELD",
            "missing required string field 'op'",
            Some(format!("use one of: {}", CANONICAL_OPS.join(", "))),
        ),
        4 => JsonlDiagnostic::new(
            line_no,
            op,
            "op",
            "UNKNOWN_OP",
            format!("unknown op '{op}'"),
            format_did_you_mean(suggest_closest(op, CANONICAL_OPS.iter().copied())),
        ),
        5 => JsonlDiagnostic::new(
            line_no,
            op,
            field(),
            "NON_TEXT_SINK",
            format!(
                "forbidden non-text string sink '{}' in Sandboxed X3WD",
                field()
            ),
            Some("remove forbidden sink; use semantic Forma style presets instead".into()),
        ),
        6 => JsonlDiagnostic::new(
            line_no,
            op,
            field(),
            "UNKNOWN_FIELD",
            format!("unrecognized field '{}' on '{op}' op", field()),
            format_did_you_mean(crate::diagnostics::suggest_field(op, field())),
        ),
        _ => return Ok(Some((v, code))),
    };
    Err(diag)
}

fn cell_value(kind: &str, v: Option<&Value>) -> Option<ScalarValue> {
    let mut pool = vec![];
    let k = crate::template::span(&mut pool, kind);
    let (tag, x) = match v {
        Some(Value::Number(n)) => {
            if let Some(u) = n.as_u64() {
                (3, u)
            } else if let Some(i) = n.as_i64() {
                (4, i as u64)
            } else {
                (5, n.as_f64().unwrap().to_bits())
            }
        }
        Some(Value::Bool(b)) => (1, *b as u64),
        Some(Value::String(s)) => (2, crate::template::span(&mut pool, s)),
        _ => (0, 0),
    };
    let mut dst = [0; 2];
    if line_ffi::ss_jsonl_cell(&pool, k, tag, x, &mut dst).unwrap() != 0 {
        return None;
    }
    Some(match dst[0] {
        0 => ScalarValue::Number(f64::from_bits(dst[1])),
        1 => ScalarValue::Bool(dst[1] != 0),
        _ => ScalarValue::Str(json_string(&pool, dst[1]).into()),
    })
}
