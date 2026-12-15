
fn observed_rows<'a>(rows:impl Iterator<Item=(&'a str,Option<exact_game_core::Entity>)>)->Vec<u8> {
    let mut bytes=Vec::new();
    for (s,e) in rows {
        bytes.push(e.is_some() as u8);
        for n in [e.map_or(0,|e|e.index),e.map_or(0,|e|e.generation),s.len().try_into().unwrap()]{
            bytes.extend(n.to_le_bytes());
        }
        bytes.extend(s.as_bytes());
    }
    bytes
}
