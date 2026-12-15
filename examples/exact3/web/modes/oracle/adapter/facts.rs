use crate::plan::Plan;

pub fn axes(p: &Plan) -> Vec<u8> {
    let mut table = vec![0; 120];
    let n = p.axes.len() as u32;
    table[0..4].copy_from_slice(&120u32.to_le_bytes());
    table[4..8].copy_from_slice(&(2 * n).to_le_bytes());
    table[112..116].copy_from_slice(&(120 + 8 * n).to_le_bytes());
    table[116..120].copy_from_slice(&n.to_le_bytes());
    let mut data = Vec::new();
    for row in p.axes.iter() {
        for id in [row.name, row.values] {
            let s = p.str(id);
            table.extend((120 + 16 * n + data.len() as u32).to_le_bytes());
            data.extend((s.len() as u32).to_le_bytes());
            data.extend(s.as_bytes());
        }
    }
    for i in 0..2 * n {
        table.extend(i.to_le_bytes());
    }
    table.extend(data);
    table
}
pub fn effects(p: &Plan) -> u32 {
    p.router.is_some() as u32
        | ((p.resources.is_empty() as u32 ^ 1) << 1)
        | ((p.mutations.is_empty() as u32 ^ 1) << 2)
        | ((p.timers.is_empty() as u32 ^ 1) << 3)
        | ((crate::commands::enabled(p) as u32) << 4)
}
pub fn pairs(items: Vec<(String, String)>) -> Vec<u8> {
    let mut data = Vec::new();
    for (k, v) in items {
        for s in [k, v] {
            data.extend((s.len() as u32).to_le_bytes());
            data.extend(s.bytes());
        }
    }
    data
}
