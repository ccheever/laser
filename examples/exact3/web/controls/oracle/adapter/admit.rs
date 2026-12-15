fn kind_code(node: u8, name: &str) -> u32 {
    k::web_control_kind(node, name.as_bytes())
        .unwrap()
        .try_into()
        .unwrap()
}

fn classify(plan: &Plan) -> Admission {
    let input = Input::describe(plan);
    let mut scratch = vec![0; input.words.len()];
    let mut result = vec![0; 6 + 3 * plan.nodes.len()];
    let n = k::web_control_admit(&input.words, &mut scratch, &mut result).unwrap();
    assert!(n >= 6);
    // Capture the boundary after K's live scope and evaluator have run.
    // Only the two focused suites need this differential trace.
    if let Some(log) = std::env::var_os("CONTROL_CALLS") {
        use std::io::Write;
        let path = std::path::Path::new(&log);
        if matches!(
            path.file_stem().and_then(|s| s.to_str()),
            Some("assigned" | "private")
        ) {
            let mut file = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(path.with_extension("plans"))
                .unwrap();
            let line = format!("[{:?},{:?}]\n", input.words, &result[..n as usize]);
            file.write_all(line.as_bytes()).unwrap();
        }
    }
    let mut fields = BTreeMap::new();
    let mut frozen = BTreeMap::new();
    for item in result[6..n as usize].chunks_exact(3) {
        fields.insert(item[0] as usize, item[1]);
        if item[2] != 0 {
            frozen.insert(item[0] as usize, item[1]);
        }
    }
    assert_eq!(result[4] as usize, fields.len());
    assert_eq!(result[5] as usize, frozen.len());
    let decision = decision_for(result[0], result[3] != 0);
    Admission {
        source: input.origins[result[1] as usize],
        decision,
        interactive: result[2] != 0,
        fields,
        frozen,
    }
}

fn decision_for(rule: u32, awaited: bool) -> Decision {
    let code = rule + 17 * u32::from(ABSENT);
    let decision = decode_decision(code);
    assert_eq!(decision.awaited.is_some(), awaited);
    decision
}

fn decode_decision(code: u32) -> Decision {
    let field = |index| super::written(|d| k::web_control_decision(code, index, d));
    let intern = |s: String| {
        CONTROL_STRINGS
            .iter()
            .flat_map(|(class, clause)| [Some(*class), *clause])
            .chain([Some(WRITER_ABSENT), Some(AWAITED)])
            .flatten()
            .find(|&v| s == v)
            .expect("unknown decision string")
    };
    let clause = field(2);
    let waiting = field(1);

    Decision {
        class: intern(field(0)),
        clause: (!clause.is_empty()).then(|| intern(clause)),
        awaited: (!waiting.is_empty()).then(|| intern(waiting)),
    }
}
fn render_notes<'a>(
    decisions: impl Iterator<Item = (&'a str, &'a Decision, Option<&'a exact_diag::Range>)>,
) -> String {
    let mut rows = Vec::new();
    let mut text = Vec::new();
    for (file, decision, source) in decisions {
        let rule = CONTROL_STRINGS
            .iter()
            .position(|(class, _)| *class == decision.class)
            .unwrap() as u32;
        let code = rule + 17 * u32::from(decision.clause == Some(WRITER_ABSENT));
        rows.extend([
            code,
            text.len() as u32,
            file.len() as u32,
            source.is_some() as u32,
        ]);
        text.extend_from_slice(file.as_bytes());
        if let Some(s) = source {
            rows.extend([
                text.len() as u32,
                s.file.len() as u32,
                s.line as u32,
                s.column as u32,
            ]);
            text.extend_from_slice(s.file.as_bytes());
        } else {
            rows.extend([0; 4]);
        }
    }
    super::written(|d| k::web_control_notes(&rows, &text, d))
}

pub(super) fn report_code(decision: &Decision) -> u32 {
    let i = CONTROL_STRINGS
        .iter()
        .position(|(c, _)| *c == decision.class)
        .unwrap();
    1 + i as u32 + 17 * u32::from(decision.clause == Some(WRITER_ABSENT))
}
