use crate::{ast, wire};
use exact_plan::Plan;
pub fn needed(p: &Plan) -> bool {
    let nodes: Vec<_> = p.nodes.iter().map(|n| n.node_type).collect();
    let n = ast::ast_choose(&wire::candidates(p), &mut []).unwrap();
    ast::ast_needed(&nodes, &[u8::from(n > 0)]).unwrap()
}
pub fn bake(p: &Plan) -> Result<Vec<u8>, String> {
    let sites = exact_vector::bake(p)?;
    let data = wire::candidates(p);
    let mut selected = vec![0; data.len()];
    let n = ast::ast_choose(&data, &mut selected).unwrap();
    selected.truncate(usize::try_from(n).unwrap());
    let mut words = 256;
    let mut order = vec![0; 2 * p.icons.len()];
    loop {
        let capacity = sites.len() + words * 4 + 128;
        if capacity > u32::MAX as usize {
            return Err("icon exceeds the catalogue limit".into());
        }
        let mut dst = vec![0; capacity];
        let r = ast::ast_bake(
            &sites,
            &selected,
            &mut order,
            &mut vec![0; words],
            &mut vec![0; words],
            &mut vec![0; words],
            &mut vec![0; capacity],
            &mut dst,
        )
        .unwrap();
        dst.truncate((r >> 32) as usize);
        let value = |bytes: &[u8]| std::str::from_utf8(bytes).unwrap().to_string();
        match r as u32 {
            0 => return Ok(dst),
            23 => words *= 2,
            36 => {
                return Err(format!(
                    "two template shapes use {:?}, give the assets distinct paths",
                    value(&dst)
                ))
            }
            37 => {
                let n = u32::from_le_bytes(dst[..4].try_into().unwrap()) as usize;
                return Err(format!(
                    "icon {:?}: {}",
                    value(&dst[4..4 + n]),
                    value(&dst[4 + n..])
                ));
            }
            _ => return Err("icon exceeds the catalogue limit".into()),
        }
    }
}
