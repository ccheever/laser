#[path = "src/vocab/concepts.rs"]
mod concepts;
#[path = "src/vocab/recipes.rs"]
mod recipes;

fn vector(kind: &str, key: &str, value: &str) {
    print!("{kind}\t{key}\t");
    for b in value.bytes() {
        print!("{b:02x}");
    }
    println!("\t{}", value.len());
}

fn main() {
    let mut all = String::new();
    for c in concepts::concepts() {
        let row = format!(
            "{}\0{}\0{}\0{}\0",
            c.name,
            c.title,
            c.names.join(", "),
            c.answer
        );
        all.push_str(&row);
        for name in std::iter::once(&c.name).chain(&c.names) {
            let found = concepts::concept(name).unwrap();
            assert_eq!(found.name, c.name);
            vector("concept", name, &row);
        }
        vector("concept_text", c.name, &c.text());
        let blocks: String = c.contract().into_iter().map(|s| s + "\0").collect();
        vector("concept_contract", c.name, &blocks);
    }
    vector("concepts", "", &all);
    for (key, _) in recipes::RECIPES.iter().chain(recipes::PATTERNS) {
        let r = recipes::recipe(key).map(|(name, body)| format!("{name}\0{body}"));
        vector("recipe", key, &r.unwrap_or_default());
        let p = recipes::pattern(key).map(|(name, body)| format!("{name}\0{body}"));
        vector("pattern", key, &p.unwrap_or_default());
    }
    for key in std::fs::read_to_string("more").unwrap().lines() {
        let r = recipes::recipe(key).map(|(name, body)| format!("{name}\0{body}"));
        vector("recipe", key, &r.unwrap_or_default());
        if concepts::concept(key).is_none() {
            for kind in ["concept", "concept_text", "concept_contract"] {
                vector(kind, key, "");
            }
        }
    }
}
