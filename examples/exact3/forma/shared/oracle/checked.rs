// Stock checker answers for the K materialization and evaluation path.
// Values use both serializations and direct scalar reads.
use exact_forma::{check, Length, Value, Vocab};
use serde_json::{json, Value as Json};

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
    let cases = [
        "forma t\naxes\n  scale = s | l\ntheme\n  ink = #111111\n  space.row = 12px\n    when scale=l: 8px\n  size.em = 2em\n  size.rem = 1.25rem\n  opacity.faded: number = 0.5\n  family.text = \"Inter\", system-ui\n  type.bold = italic 700 18px/22px Georgia, serif\n  shadow.card: box-shadow = 0 1px 2px #00000033\n  glow: text-shadow = 0 0 2px currentcolor\n  duration.fast = 150ms\n  easing.out = ease-out\n  easing.curve = cubic-bezier(0.2, 0, 0, 1)\n",
        "forma t\ntheme\n  sum: length = calc(gap + 3px)\n  accent = ink\n  ink = #f44\n  gap = 2px\n  less: number = calc(1 - 0.25)\n  duration.edge = 0.2s\n",
        "forma t\naxes\n  contrast = small | large\ntheme\n  accent = unknown\n  second: length = missing\n  other: length = 0.5\n",
        "forma t\ndials\n  row: length = 1px  in 0px..4px\n  fade: number = 0.1  in 0..1\n  brand: color = #123456\ntheme\n  fill = brand\n  gap = row\n  opacity: number = fade\n",
        "forma t\ndials\n  unused: number = 0.2  in 0..1\ntheme\n  fixed = 1px\n",
        "forma t\ntheme\n  a = b\n  b = a\n",
        "forma t\ntheme\n  shade = light-dark(#112233, #ffccaa)\nicons\n  ui.first = icon(sf \"star\")\n  ui.second = ui.first\n",
        "forma t\ntheme\n  shade = icon(sf \"star\")\nicons\n  ordinary = icon(sf \"star\")\n",
        "forma t\naxes\n  mood = plain | quick\ntheme\n  delay = 120ms\n    when mood=quick: 80ms\n",
        "forma t\naxes\n  night = a | b  under scheme=dark\ntheme\n  ink = #123456\n    when night=b: #ffffff\n",
        "forma t\n",
        "forma t\ndials\n  accent: color = inherit\n  roundness: length = inherit\ntheme\n  control.accent = accent\n  control.radius = roundness\n  paint = control.accent\n  radius = control.radius\n",
        "forma t\ndials\n  roundness: length = inherit\ntheme\n  computed = calc(roundness * 2)\n",
        "forma t\ndials\n  roundness: length = inherit\ntheme\n  title: type = roundness\n",
        "forma t\ntheme\n  ink = #ff0000\n  sea = #0000ff\n  blended: color = color-mix(in srgb, ink 50%, sea)\n  margin: length = 1em\n  spacing: length = calc(2px + margin)\n",
        "forma t\ntheme\n  main = #123456\n  gap = 3px\n  card: box-shadow = 0 1px gap main\n  body: type = 400 18px/22px Georgia, serif\n  alt: type = body\n",
        "forma t\naxes\n  tone = light | dark\n  size = s | l\ntheme\n  ink = #333\n    when tone=dark: #ccc\n  gap = 2px\n    when size=l: 4px\n  sum: length = calc(gap * 3)\n",
        "forma t\ntheme\n  ink = #ff0000\n  sea = #0000ff\n  blended: color = color-mix(in srgb, ink 50%, sea)\n  sp: length = calc(2px + 4px)\n",
        "forma t\ntheme\n  speed = 100ms\n  easing = linear\n  bad: length = speed\nicons\n  ui.clock = missing\n",
        "forma t\ntheme\n  brand = light-dark(#112233, #445566)  scheme=fixed\n",
        "forma t\ndials\n  paint: color = currentcolor\ntheme\n  ink = paint\n",
        "forma t\ndials\n  paint: color = light-dark(#111111, #222222)\ntheme\n  ink = paint\n",
        "forma t\naxes\n  shade = a | b  under scheme=dark\ntheme\n  ink = misspelled\n    when shade=b: #000000\n",
        "forma t\naxes\n  state = a | b\ntheme\n  ink = missing\n    when state=a: #f00\n    when state=b: #f80\n",
        "forma t\naxes\n  state = a | b\ntheme\n  ink = #112233\n    when state=b: #000\n    when state=b: #f00\n",
        "forma t\ntheme\n  color.surface = #123456\n",
        "forma t\ndials\n  brand: color = #123456\ntheme\n  fill = brand\n",
        "forma t\ntheme\n  card: box-shadow = 0 1px 2px #00000033\n  button: box-shadow = card\n  glow: text-shadow = 1px 1px 1px #123456\n  halo: text-shadow = glow\n",
        "forma t\ntheme\n  shade: box-shadow = 0 2px 4px missing\n",
        "forma t\ntheme\n  shade: box-shadow = 0 2px 4px ink\n  ink = #aaaaaa\n  glow: text-shadow = 1px 2px 0 ink\n",
        "forma t\ntheme\n  delay: duration = 80ms\n  speed: duration = delay\n  glide: easing = ease-in\n  moving: easing = glide\n",
    ];
    let mut rows = vec![];
    for source in cases {
        let reply = match check(source, &Vocab::default()) {
            Err(errors) => json!({"errors":errors.iter().map(|d| json!([d.line,d.col,d.id,d.message])).collect::<Vec<_>>()}),
            Ok(f) => {
                let mut values = vec![];
                for token in &f.tokens {
                    for (i,v) in token.values.iter().enumerate() {
                        let (tag,bits) = scalar(v);
                        values.push(json!([token.name,token.kind as u32,i,v.css(),tag,bits]));
                    }
                }
                let icons: Vec<Json> = f.icons.iter().map(|v| json!([v.name,v.sf,v.material,v.svg])).collect();
                json!({"tuples":f.tuples,"values":values,"icons":icons})
            }
        };
        rows.push(json!([source,reply]));
    }
    println!("{}",json!(rows));
}
