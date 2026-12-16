use contract::Manifest;
use serde_json::{Value, json};
use std::path::Path;

fn answer(op: u32, input: Value) -> Result<Value, String> {
    let m = Manifest {
        json: input,
        ..Default::default()
    };
    Ok(match op {
        1 => Value::Array(
            m.widgets()?
                .iter()
                .map(|w| {
                    json!([
                        w.kind,
                        w.title,
                        w.description,
                        w.families,
                        w.watch_families,
                        w.component,
                        w.props,
                        w.refresh,
                        w.requires_secrets,
                        w.preview,
                        w.configuration.as_ref().map(|c| c.json())
                    ])
                })
                .collect(),
        ),
        2 => Value::Array(
            m.live_activities()?
                .iter()
                .map(|a| {
                    json!([
                        a.kind,
                        a.title,
                        a.description,
                        a.component,
                        a.state,
                        a.preview,
                        a.push,
                        a.frequent
                    ])
                })
                .collect(),
        ),
        3 => m
            .watch()?
            .map_or(Value::Null, |w| json!([w.source, w.component])),
        _ => unreachable!(),
    })
}

fn case(op: u32, input: Value) {
    let encoded = input.to_string();
    let result = answer(op, input).map_or_else(|e| format!("!{e}"), |v| v.to_string());
    println!("{op}\t{encoded}\t{}", json!(result));
}

fn change(op: u32, input: &Value, path: &str, values: Vec<Value>) {
    for v in values {
        let mut modified = input.clone();
        let (p, k) = path.rsplit_once('/').unwrap();
        modified.pointer_mut(p).unwrap()[k] = v;
        case(op, modified);
    }
}

fn main() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let caltrain: Value =
        serde_json::from_slice(&std::fs::read(root.join("../../apps/caltrain/app.json")).unwrap())
            .unwrap();
    let watch = json!({"source":"watch.contract","component":"AppWatch"});
    let activity = json!({"kind":"Watch","component":"A","state":"S","preview":{}});
    let widget = json!({"kind":"Train","component":"A","props":"P","refresh":"load","families":["systemSmall","accessoryCorner"],"preview":{"a":[null,false,3,{"nested":"\\\""}]}});
    let choice = json!({"value":"in","title":"Inbound"});
    let param = json!({"name":"route1","title":"Route","type":"enum","values":[choice,{"value":"out","title":"Outbound"}]});
    let config = json!({"title":"Settings","parameters":[param]});
    let mut configured = json!({"widgets":[widget]});
    configured["widgets"][0]["configuration"] = config.clone();
    for op in 1..=3 {
        case(op, json!({}));
        case(
            op,
            json!({"widgets":caltrain["widgets"],"live_activities":caltrain["live_activities"],"watch":caltrain["watch"]}),
        );
    }
    // Own cases of watch.rs, including the precondition ordering.
    for value in [
        watch.clone(),
        json!({"source":"watch.contract","component":"AppWatch","families":[]}),
        json!({"source":"watch.contract"}),
        json!({"source":"../watch.contract","component":"AppWatch"}),
        json!({"source":"watch.txt","component":"AppWatch"}),
        json!(["watch.contract"]),
        Value::Null,
    ] {
        case(3, json!({"watch":value}));
    }
    case(3, json!({"watch":watch,"live_activities":[activity]}));
    for name in [
        ".contract",
        "é.contract",
        "1.contract",
        "-_.contract",
        "zZ09.contract",
        "abc.contracT",
        "foo/.contract",
        "z.contract.contract",
    ] {
        case(3, json!({"watch":{"source":name,"component":"A"}}));
    }
    case(3, json!({"watch":watch,"widgets":false}));
    case(3, json!({"watch":watch,"live_activities":false}));
    let mut reserved = widget.clone();
    reserved["kind"] = json!("WATCH");
    case(3, json!({"watch":watch,"widgets":[reserved]}));
    case(
        2,
        json!({"widgets":[reserved],"live_activities":[activity]}),
    );
    case(2, json!({"widgets":false,"live_activities":[]}));
    case(2, json!({"widgets":false}));
    for (op, key, row) in [(1, "widgets", &widget), (2, "live_activities", &activity)] {
        let input = json!({key:[row]});
        case(op, input.clone());
        case(op, json!({key:false}));
        case(op, json!({key:[null]}));
        case(op, json!({key:[row,row]}));
        let mut second = row.clone();
        second["kind"] = json!("Second");
        case(op, json!({key:[row,second]}));
        second["kind"] = json!(row["kind"].as_str().unwrap().to_lowercase());
        case(op, json!({key:[row,second]}));
        for field in row.as_object().unwrap().keys() {
            let mut bad = row.clone();
            bad.as_object_mut().unwrap().remove(field);
            case(op, json!({key:[bad]}));
        }
        for field in ["title", "description"] {
            for label in [
                "",
                "\u{85}",
                " ",
                "\u{a0}",
                "\u{7f}",
                "😀",
                "a\u{2028}",
                "a\u{2029}",
                "a\u{202a}",
                "a\u{2027}",
                "x\n",
                "a\u{0}",
            ] {
                change(op, &input, &format!("/{key}/0/{field}"), vec![json!(label)]);
            }
        }
        for field in ["unknown", "kind", "component", "preview"] {
            change(
                op,
                &input,
                &format!("/{key}/0/{field}"),
                vec![json!([]), json!(null), json!("9A"), json!("A-a_1")],
            );
        }
        for field in if op == 1 {
            vec!["requiresSecrets"]
        } else {
            vec!["push", "frequent"]
        } {
            change(
                op,
                &input,
                &format!("/{key}/0/{field}"),
                vec![json!(true), json!(false), json!("true"), json!(null)],
            );
        }
    }
    for k in ["families", "watchFamilies"] {
        change(
            1,
            &configured,
            &format!("/widgets/0/{k}"),
            vec![
                json!(false),
                json!([]),
                json!(["bad"]),
                json!([1]),
                json!(["systemSmall"]),
                json!(["accessoryInline", "accessoryInline"]),
                json!([
                    "accessoryCorner",
                    "accessoryInline",
                    "accessoryRectangular",
                    "accessoryCircular"
                ]),
                json!([
                    "systemSmall",
                    "systemMedium",
                    "systemLarge",
                    "systemExtraLarge"
                ]),
            ],
        );
    }
    let path = "/widgets/0/configuration";
    let p = format!("{path}/parameters/0");
    let v = format!("{p}/values/0");
    case(1, configured.clone());
    change(
        1,
        &configured,
        path,
        vec![
            json!(false),
            json!({}),
            json!({"title":"X"}),
            json!({"title":"X","parameters":[]}),
        ],
    );
    change(
        1,
        &configured,
        &format!("{path}/parameters"),
        vec![json!([null]), json!([{}]), json!([param, param])],
    );
    change(
        1,
        &configured,
        &format!("{p}/values"),
        vec![
            json!([]),
            json!([{}]),
            json!([false]),
            json!([choice, choice]),
            json!([{"value":"in"}]),
        ],
    );
    change(
        1,
        &configured,
        &format!("{p}/default"),
        vec![json!("no"), json!("out"), json!(0)],
    );
    change(
        1,
        &configured,
        &format!("{p}/name"),
        [
            "a", "a0", "aA", "aZ", "a9", "az", "Z", "x_", "a.", "a:", "a[", "a@", "a`", "a{", "",
            "é",
        ]
        .map(|s| json!(s))
        .to_vec(),
    );
    for parent in [path, &p, &v] {
        for field in ["extra", "title", "description"] {
            change(
                1,
                &configured,
                &format!("{parent}/{field}"),
                vec![json!(""), json!("Hi")],
            );
        }
        let mut bad = configured.clone();
        bad.pointer_mut(parent)
            .unwrap()
            .as_object_mut()
            .unwrap()
            .remove("title");
        case(1, bad);
    }
    for n in [6, 7] {
        let mut large = configured.clone();
        large.pointer_mut(path).unwrap()["parameters"] = Value::Array(
            (0..n)
                .map(|i| {
                    let mut a = param.clone();
                    a["name"] = json!(format!("a{i}"));
                    a
                })
                .collect(),
        );
        case(1, large.clone());
        large["widgets"][0]["families"] = json!(["systemMedium"]);
        case(1, large);
    }
    let mut seed = 1037u32;
    for _ in 0..24 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut row = activity.clone();
        row["kind"] = json!(format!("{}x", char::from((seed % 128) as u8)));
        case(2, json!({"live_activities":[row]}));
    }
}
