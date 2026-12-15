// Supply only lowered rows and compact per-delivery objects to the actual
// message adapter. All expected answers come from the pinned Rust harvester.
mod kw {
    include!(env!("ADAPTER"));
}
use kw::observed;
use serde_json::Value;
use std::collections::BTreeMap;
struct Id(u32);
struct Range {
    start: u32,
    len: u32,
}
struct Row {
    kind: u32,
    elem: Option<Id>,
    fields: Range,
}
struct Field {
    ty: Id,
    name: Id,
}
struct Delivery {
    messages: String,
}
struct Worlds {
    bundles: BTreeMap<String, Delivery>,
}
struct Facts {
    worlds: Worlds,
}
struct Plan {
    types: Vec<Row>,
    fields: Vec<Field>,
    names: Vec<String>,
    facts: Facts,
}
impl Plan {
    fn str(&self, id: Id) -> &str {
        &self.names[id.0 as usize]
    }
}
impl Clone for Id {
    fn clone(&self) -> Self {
        *self
    }
}
impl Copy for Id {}
mod adapter {
    include!(env!("SEND"));
}
fn main() {
    let input = std::fs::read_to_string("oracle/vectors.jsonl").unwrap();
    let mut rows = input
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).unwrap());
    let layout = rows.next().unwrap();
    let words: Vec<u32> = serde_json::from_value(layout["types"].clone()).unwrap();
    let types = words
        .chunks_exact(5)
        .map(|f| Row {
            kind: f[0],
            elem: (f[1] != u32::MAX).then_some(Id(f[1])),
            fields: Range {
                start: f[2],
                len: f[3],
            },
        })
        .collect();
    let pairs: Vec<(String, u32)> = serde_json::from_value(layout["fields"].clone()).unwrap();
    let fields = pairs
        .iter()
        .enumerate()
        .map(|(i, (_, ty))| Field {
            name: Id(i as u32),
            ty: Id(*ty),
        })
        .collect();
    let mut plan = Plan {
        types,
        fields,
        names: pairs.into_iter().map(|(s, _)| s).collect(),
        facts: Facts {
            worlds: Worlds {
                bundles: BTreeMap::new(),
            },
        },
    };
    let mut count = 0;
    for row in rows.filter(|r| r["op"] == "send") {
        let args: Vec<String> = serde_json::from_value(row["args"].clone()).unwrap();
        let doc: Value = serde_json::from_str(row["doc"].as_str().unwrap()).unwrap();
        plan.facts.worlds.bundles = doc
            .as_object()
            .unwrap()
            .iter()
            .map(|(s, v)| {
                (
                    s.clone(),
                    Delivery {
                        messages: v.to_string(),
                    },
                )
            })
            .collect();
        let answer = adapter::send(&plan, &args);
        assert_eq!(answer.is_ok(), row["ok"].as_bool().unwrap());
        assert_eq!(
            answer.unwrap_or_else(|err| err),
            row["answer"].as_str().unwrap()
        );
        count += 1;
    }
    println!("{count}");
}
