use exact_module_schema::*;
use serde_json::json;

fn vector(job: &str, src: impl AsRef<[u8]>, answer: Result<String, String>) {
    let (value, ok) = match answer {
        Ok(v) => (v, true),
        Err(e) => (e, false),
    };
    println!("{}", json!([job, src.as_ref(), ok, value]));
}

include!("fixtures.inc");

fn main() {
    let media = sample_media_schema();
    let pair = two_slice_schema();
    let mut names = vec!["", "alreadyCamel", "123-abc", "__", "a.b/é😄go", "a1", "a-1"];
    for schema in [&media, &pair] {
        names.push(&schema.package_id);
        names.extend(schema.slices.iter().map(|s| s.name.as_str()));
    }
    let mut seed = 314159u32;
    for i in 0..16 {
        let name: String = (0..i).map(|_| {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            char::from((seed >> 25) as u8)
        }).collect();
        vector("pascal_slug", &name, Ok(codegen::pascal_slug(&name)));
    }
    for name in names {
        vector("pascal_slug", name, Ok(codegen::pascal_slug(name)));
    }
}
