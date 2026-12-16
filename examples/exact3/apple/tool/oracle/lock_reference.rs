use std::{env, fs, path::Path};
fn main() {
    let args: Vec<_> = env::args_os().collect();
    let folder = Path::new(&args[2]);
    let mut lock: toml::Table = fs::read_to_string(&args[1]).unwrap().parse().unwrap();
    let records = lock.remove("package").and_then(|v| v.as_array().cloned()).unwrap();
    if let Some(toml::Value::Table(patch)) = lock.get_mut("patch") {
        patch.remove("unused");
        if patch.is_empty() {
            lock.remove("patch");
        }
    }
    let mut result = Vec::new();
    for (i, item) in std::iter::once(lock).chain(records.iter().map(|r| r.as_table().unwrap().clone())).enumerate() {
        let mut item = item;
        if i != 0 { item.remove("dependencies"); }
        let bytes = toml::to_string(&item).unwrap();
        result.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
        result.extend_from_slice(bytes.as_bytes());
    }
    fs::write(folder.join("rust.bin"), result).unwrap();
    println!("{} package records and one common document", records.len());
}
