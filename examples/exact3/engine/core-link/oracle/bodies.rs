use super::projection::body_rows;
use exact_plan::*;
fn emit(p: &Plan) {
    for session in [false, true] {
        for dev in [false, true] {
            let answer = probes::bodies(p, session, dev);
            println!(
                "{}",
                serde_json::json!([
                    "bodies",
                    body_rows(p),
                    p.code.as_ref(),
                    session,
                    dev,
                    answer
                ])
            );
        }
    }
}
pub fn cases() {
    let mut p = contract::compile("component App:\n  view:\n    text \"Hello\"\n").unwrap();
    emit(&p);
    let b = p.bindings.iter().next().unwrap();
    for code in [
        vec![
            vec![3, 40],
            vec![1, 0, 40],
            vec![3, 40],
            vec![],
            vec![3],
            vec![2, 0, 0, 0, 0, 40],
        ],
        vec![
            vec![0, 0, 0, 0, 0, 0, 0, 0, 0, 40],
            vec![33, 1, 40],
            vec![35, 0, 0, 0, 0, 1, 0, 40],
        ],
        vec![vec![3, 40], vec![255]],
        vec![vec![33, 255]],
        vec![vec![29, 0, 0, 0, 0]],
        vec![vec![29, 17, 0, 0, 0]],
        vec![vec![33, 23, 40]],
        vec![vec![0]],
    ] {
        p.code.to_mut().clear();
        p.bindings.to_mut().clear();
        for bytes in code {
            let expr = Code {
                offset: p.code.len() as u32,
                len: bytes.len() as u32,
            };
            p.code.to_mut().extend(bytes);
            p.bindings.to_mut().push(BindingsRow { expr, ..b });
        }
        emit(&p);
    }
}
