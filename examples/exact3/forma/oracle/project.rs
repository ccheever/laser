// Serde values are borrowed from the still-Rust importers. Project only
// their shape and byte lengths. No accounting or budget decisions here.
fn project_json(v: &serde_json::Value, key: u64, dst: &mut Vec<u64>) {
    use serde_json::Value::*;
    match v {
        Null => dst.extend([0, 0, key]),
        Bool(_) => dst.extend([1, 0, key]),
        Number(_) => dst.extend([2, 0, key]),
        String(s) => dst.extend([3, s.len() as u64, key]),
        Array(a) => {
            dst.extend([4, a.len() as u64, key]);
            for child in a {
                project_json(child, 0, dst);
            }
        }
        Object(m) => project_object(m, key, dst),
    }
}

fn project_object(m: &serde_json::Map<String, serde_json::Value>, key: u64, dst: &mut Vec<u64>) {
    dst.extend([5, m.len() as u64, key]);
    for (name, child) in m {
        project_json(child, name.len() as u64, dst);
    }
}
