use crate::k::loader_derive;
use exact_plan::{
    launch_set::{Launch, LaunchBody, LaunchRow},
    Plan, StrId, Value,
};

// Preserve IDs until the carrier is materialized. All choices of terms,
// arguments, source, body, default headers and publication come from K.
fn term(plan: &Plan, t: &[u32], at: u32) -> Launch {
    let n = &t[at as usize..];
    let child = |i: usize| Box::new(term(plan, t, n[i]));
    let text = || plan.str(StrId(n[1]));
    match n[0] {
        1 => Launch::Literal(Value::Bool(n[1] != 0)),
        2 => Launch::Literal(Value::Number(f64::from_bits(
            n[1] as u64 | (n[2] as u64) << 32,
        ))),
        3 => Launch::Literal(Value::str(text())),
        4 => Launch::Literal(Value::NONE),
        10 => Launch::RouteName,
        11 => Launch::Param(u16::try_from(n[1]).unwrap()),
        12 => Launch::Query(text().into()),
        13 => Launch::Eq(child(1), child(2)),
        14 => Launch::Not(child(1)),
        15 => Launch::If(child(1), child(2), child(3)),
        20 => Launch::Record(
            (0..n[3])
                .map(|i| {
                    let name = plan.fields[(n[2] + i) as usize].name;
                    (plan.str(name).into(), term(plan, t, t[(n[1] + i) as usize]))
                })
                .collect(),
        ),
        21 => Launch::OptSome(child(1)),
        _ => unreachable!(),
    }
}

pub(super) fn rows(plan: &Plan, h: &[u64], p: &[u64], s: &[u8]) -> Vec<LaunchRow> {
    let mut index = vec![0; usize::try_from(5 + h[22] + h[48] + 2 * h[69]).unwrap()];
    let mut t = [0; 2656];
    let mut work = vec![0; 4120];
    let mut rows = Vec::new();
    loop {
        match loader_derive(h, p, s, &mut index, &mut t, &mut work).unwrap() {
            0 => return rows,
            1 => {}
            2 => return vec![],
            3 => {
                work.resize(work.len() * 2, 0);
                continue;
            }
            _ => unreachable!(),
        }
        let resource = &plan.resources[t[7] as usize];
        let fetch = &plan.fetches[t[8] as usize];
        let text = |id| plan.str(id).to_owned();
        let body = match t[9] {
            0 => LaunchBody::Empty,
            1 => LaunchBody::Json,
            2 => LaunchBody::Graphql(text(fetch.document)),
            _ => unreachable!(),
        };
        let mut headers: Vec<_> = plan
            .fetch_parts(fetch.headers)
            .map(|(k, v)| (k.to_owned(), v.to_owned()))
            .collect();
        let fixed = |part: &[u32]| {
            String::from_utf8(part.iter().map(|&x| u8::try_from(x).unwrap()).collect()).unwrap()
        };
        if t[10] != 0 {
            headers.push((fixed(&t[556..562]), fixed(&t[574..590])));
        }
        if t[11] != 0 {
            headers.push((fixed(&t[562..574]), fixed(&t[574..590])));
        }
        let args = (0..t[6])
            .map(|i| {
                let name = plan.fetch_parts[(fetch.params.start + i) as usize].name;
                (text(name), term(plan, &t, t[16 + i as usize]))
            })
            .collect();
        rows.push(LaunchRow {
            resource: text(resource.name),
            source: text(resource.source),
            method: text(fetch.method),
            url: text(fetch.url),
            origin: text(fetch.origin),
            headers,
            body,
            gate: term(plan, &t, t[5]),
            args,
        });
    }
}
