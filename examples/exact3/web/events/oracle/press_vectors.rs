#[cfg(test)]
pub(crate) fn press_vectors(rows: &mut Vec<serde_json::Value>) {
    use serde_json::json;
    for src in [
        include_str!("../../apps/web-fixture/routes/navigate/app.contract"),
        "component App\n  view\n    text \"Hello\"\n",
    ] {
        let compiled = contract::compile(src).unwrap();
        let plan = Plan::new(&compiled);
        for redirects in [false, true] {
            for alias in [false, true] {
                let mut data = String::new();
                let mut words = Vec::new();
                let mut templates = BTreeMap::new();
                let mut names = vec![];
                for route in plan.routes.iter() {
                    let name = plan.str(route.name);
                    names.push(name);
                    let path = if alias {
                        "<-->".to_owned()
                    } else {
                        format!("/x/{name}.html")
                    };
                    words.extend([route.notfound as usize, data.len()]);
                    data.push_str(plan.str(route.pattern));
                    words.extend([data.len(), data.len()]);
                    data.push_str(&path);
                    words.push(data.len());
                    templates.insert(name.to_string(), path);
                }
                let p = press_rows(&plan, &templates, redirects);
                let mut indexes = names.iter().map(|s| p.sources[*s]).collect::<Vec<_>>();
                indexes.extend([p.aliases as usize, p.single as usize]);
                rows.push(json!([
                    "press_map",
                    map_input(&plan, &templates, redirects),
                    p.manifest,
                    indexes
                ]));
                rows.push(json!(["press_rows",[data,{"words":words},redirects as u32],p.manifest,indexes]));
            }
        }
    }
}

#[cfg(test)]
fn map_input(
    plan: &Plan,
    templates: &BTreeMap<String, String>,
    redirects: bool,
) -> serde_json::Value {
    use serde_json::json;
    let mut routes = vec![];
    let mut table = vec![];
    let mut data = String::new();
    for route in plan.routes.iter() {
        routes.extend([route.notfound as usize, data.len()]);
        data.push_str(plan.str(route.name));
        routes.push(data.len());
        data.push_str(plan.str(route.pattern));
        routes.push(data.len());
    }
    for (key, path) in templates {
        table.push(data.len());
        data.push_str(key);
        table.push(data.len());
        data.push_str(path);
        table.push(data.len());
    }
    json!([data,{"words":routes},{"words":table},redirects as u32])
}
