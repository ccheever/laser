use serde_json::{json, Value};
use exact_apple_tool::selection;

include!("reference.inc");

fn exact(v: &Value) -> Vec<u8> {
    if v.is_null() { return vec![]; }
    serde_json::to_vec(v).unwrap()
}

fn doubles(row: &Value, fields: &[&str]) -> Vec<u8> {
    fields.iter().flat_map(|k| row[*k].as_f64().unwrap_or(f64::NAN).to_le_bytes()).collect()
}

fn mask(errors: &[String], names: &[&str]) -> u32 {
    let mut result = 0;
    let mut next = 0;
    for e in errors {
        let i = names.iter().position(|name| name == e).unwrap();
        assert!(i >= next, "out of order {errors:?}");
        result |= 1 << i;
        next = i + 1;
    }
    result
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn record(row: &Value) {
    let pairs = doubles(row, &["kernelHeight", "expectedHeight", "labelHeight", "expectedHeight",
        "frameHeight", "expectedFrameHeight", "kernelBaseline", "expectedBaseline",
        "labelBaseline", "expectedBaseline", "lineCount", "expectedLineCount"]);
    let result = mask(&geometry(row), &["kernelHeight","labelHeight","frameHeight",
        "kernelBaseline","labelBaseline","lineCount","baselines","pixels"]);
    println!("{}",json!(["geometry",hex(&pairs),hex(&exact(&row["baselines"])),
        hex(&exact(&row["expectedBaselines"])),hex(&exact(&row["pixels"])),
        hex(&exact(&row["expectedPixels"])),result]));
}

fn boundaries(good: &Value) {
    let mut random: u64 = 0x7a93b4;
    for key in ["kernelHeight","labelHeight","frameHeight","kernelBaseline",
        "labelBaseline","lineCount","expectedHeight","expectedFrameHeight",
        "expectedBaseline","expectedLineCount","baselines","expectedBaselines","pixels","expectedPixels"] {
        let mut row = good.clone();
        row[key] = Value::Null;
        record(&row);
        random = random.wrapping_mul(6364136223846793005).wrapping_add(1);
        row[key] = json!((random >> 12) as f64);
        record(&row);
    }
    for delta in [WIDTH_TOLERANCE, WIDTH_TOLERANCE.next_up(), -WIDTH_TOLERANCE,
                  -WIDTH_TOLERANCE.next_up(), 0.0, f64::MAX] {
        let mut row = good.clone();
        row["expectedFrameHeight"]=json!(0);
        row["frameHeight"]=json!(delta);
        record(&row);
    }
    for (key,v) in [("pixels", json!("Ink")),("baselines",json!([23.,54.,87.])),
                    ("expectedPixels",json!("ink!")),("expectedBaselines",json!([23.,55.]))] {
        let mut row=good.clone();
        row[key]=v;
        record(&row);
    }
    record(&Value::Null);
}

fn main() {
    harvested_geometry();
    line_height::collect();
    paragraph::collect();
    spacing::collect();
    ink::collect();
}
