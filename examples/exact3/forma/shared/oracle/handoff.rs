use exact_forma::{check_design, params, parse, Length, Value, Vocab};
use serde_json::{json, Value as Json};

const APP: &str = "forma app
axes
  mood = plain | quick | bad
theme
  lib.delay = 120ms
  pad = 1px
    when mood=quick: 3px
params
  Card.gap = 2px
    when mood=quick: 8px
    when mood=bad: missing
";
const LIB: &str = "forma lib
theme
  lib.delay = 300ms
  lib.curve = ease-in
icons
  lib.plus = icon(sf \"plus\", material \"add\")
component Card
  params
    gap: length = 6px in 0..10
";

fn scalar(v: &Value) -> (u32, u64) {
    match v {
        Value::Inherited(_) => (0, 0),
        Value::Length(Length::Px(n)) => (1, n.to_bits()),
        Value::Length(Length::Rem(n)) => (2, n.to_bits()),
        Value::Length(Length::Em(n)) => (3, n.to_bits()),
        Value::Length(Length::Named(_)) => (4, 0),
        Value::Length(Length::Base(_)) => (5, 0),
        Value::Number(n) | Value::Duration(n) => (6, n.to_bits()),
        _ => (6, 0),
    }
}

fn main() {
    let motion = APP.replace("  pad = 1px\n    when mood=quick: 3px", "    when mood=quick: 80ms");
    let rejected = check_design(parse(&motion).unwrap(), &Vocab::default()).unwrap_err();
    assert!(rejected.iter().any(|d| d.id == "forma-motion-axis" && d.line == 5));
    let app = parse(APP).unwrap();
    let lib = parse(LIB).unwrap();
    let component = &lib.components[0];
    let param = &component.params[0];
    let full = format!("lib/view#{}.{}", component.name.value, param.name.value);
    let args = params::Params {
        list: vec![params::Param {
            token: "param.lib.Card.gap".into(), full: full.clone(),
            kind: param.kind.clone(), default: param.value.value.clone(), from_design: false,
        }],
        components: vec!["lib/view#Card".into()],
        joined: lib.tokens, joined_icons: lib.icons,
    };
    let entry = &app.params[0];
    let mut probes = vec![];
    for value in std::iter::once(&entry.value).chain(entry.whens.iter().map(|w| &w.value)) {
        let mut d = app.clone();
        d.params[0].value = value.clone();
        d.params[0].whens.clear();
        let outcome = match check_design(params::laid(&d, &args), &Vocab::default()) {
            Ok(f) => {
                let mut values = vec![];
                for token in &f.tokens {
                    for (tuple, v) in token.values.iter().enumerate() {
                        let (variant, bits) = scalar(v);
                        let read = f.value(&token.name, tuple).unwrap();
                        values.push(json!([token.name, token.kind as u32, tuple, v.css(),
                                           variant, bits, read.css(), scalar(read).1]));
                    }
                }
                let icons: Vec<Json> = f.icons.iter().map(|x| json!([x.name,x.sf,x.material,x.svg])).collect();
                json!({"tuples":f.tuples,"values":values,"icons":icons})
            }
            Err(e) => json!({"errors":e.iter().map(|d| json!([d.line,d.col,d.id,d.message])).collect::<Vec<_>>()}),
        };
        probes.push(json!([value.line,value.col,value.value,outcome]));
    }
    println!("{}",json!({"app":APP,"lib":LIB,"full":full,"probes":probes}));
}
