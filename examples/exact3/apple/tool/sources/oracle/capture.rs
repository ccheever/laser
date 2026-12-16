#[path = "schema.rs"]
mod schema;
use exact_scene_images::*;
use serde_json::json;
fn main() {
    let mut snapshot = Snapshot::default();
    println!(
        "{}",
        json!([Table::ImageSource as u32, Table::ImageStyle as u32])
    );
    for case in schema::cases() {
        let r: Revision = serde_json::from_value(case["revision"].clone()).unwrap();
        snapshot.apply(&r).unwrap();
        assert!(r.images.len() <= 1 && r.imagery.len() <= 1);
        assert!(r.images.iter().all(|v| v.node == 1) && r.imagery.iter().all(|v| v.node == 1));
        println!(
            "{}",
            json!({
                "name":case["name"],"whole":r.header.whole,"remove":r.removals,"bytes":r.utf8,
                "images":r.images,"styles":r.imagery,
                "source":snapshot.row::<ImageSource>(1).map_or("",|(_,s)|s.as_str()),
                "style":snapshot.row::<ImageStyle>(1).map(|(s,_)|s)
            })
        );
    }
}
