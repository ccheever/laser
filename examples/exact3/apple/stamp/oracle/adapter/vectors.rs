use crate::{ast, wire};
use exact_plan::Plan;
pub fn needed(p: &Plan) -> bool {
    let nodes: Vec<_> = p.nodes.iter().map(|n| n.node_type).collect();
    let rules: Vec<_> = wire::icons(p)
        .into_iter()
        .map(|(sf, name, path, _)| {
            ast::ast_icon(sf.as_bytes(), name.as_bytes(), path.as_bytes()).unwrap() as u8
        })
        .collect();
    ast::ast_needed(&nodes, &rules).unwrap()
}
pub fn bake(p: &Plan) -> Result<Vec<u8>, String> {
    let sites = exact_vector::bake(p)?;
    let mut data = vec![];
    let mut source = vec![];
    for (sf, name, path, bounds) in wire::icons(p) {
        let rule = ast::ast_icon(sf.as_bytes(), name.as_bytes(), path.as_bytes()).unwrap();
        if rule != 0 {
            wire::field(&mut data, 1, name);
            wire::field(&mut data, 2, path);
            wire::field(&mut data, 3, bounds);
            source.push((name, bounds, path, rule));
        }
    }
    let mut order = vec![0; source.len() * 2];
    let n = ast::ast_order(&data, &mut order).unwrap();
    if n < 0 {
        let name = source[(-n - 1) as usize].0;
        return Err(format!(
            "two template shapes use {name:?}, give the assets distinct paths"
        ));
    }
    let mut pairs = vec![];
    for row in order[..n as usize * 2].chunks_exact(2) {
        let (name, bounds, path, rule) = source[row[1] as usize];
        let d = match rule {
            1 => path,
            2 => &path[8..],
            _ => unreachable!(),
        };
        let mut size = 256;
        let record = loop {
            let mut out = vec![0; size * 4 + 128];
            let r = ast::ast_shape(
                bounds.as_bytes(),
                d.as_bytes(),
                rule == 2,
                &mut vec![0; size],
                &mut vec![0; size],
                &mut vec![0; size],
                &mut out,
            )
            .unwrap();
            match r as u32 {
                23 => size *= 2,
                0 => {
                    out.truncate((r >> 32) as usize);
                    break out;
                }
                _ => {
                    let n = ast::ast_shape_error(r, &mut out).unwrap() as usize;
                    let why = std::str::from_utf8(&out[..n]).unwrap();
                    return Err(format!("icon {name:?}: {why}"));
                }
            }
        };
        wire::frame(&mut pairs, name.as_bytes());
        wire::frame(&mut pairs, &record);
    }
    let size = ast::ast_catalogue(&sites, &pairs, &mut []).unwrap();
    let mut bytes = vec![0; usize::try_from(size).map_err(|_| "icon exceeds the catalogue limit")?];
    assert_eq!(
        ast::ast_catalogue(&sites, &pairs, &mut bytes).unwrap(),
        size
    );
    Ok(bytes)
}
