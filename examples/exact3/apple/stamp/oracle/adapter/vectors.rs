use crate::{ast, wire};
use exact_plan::Plan;
pub fn needed(p: &Plan) -> bool {
    let nodes: Vec<_> = p.nodes.iter().map(|n| n.node_type).collect();
    let n = ast::ast_choose_for_count(&wire::candidates(p), &mut []).unwrap();
    ast::ast_needed(&nodes, &[u8::from(n > 0)]).unwrap()
}

fn loan(mut call: impl FnMut(&mut [u8], &mut [u8]) -> u64) -> Result<Vec<u8>, String> {
    let mut credit = 0;
    loop {
        credit = ast::ast_credit(credit).unwrap();
        if credit == 0 {
            return Err(crate::refusal(38, &[], &[]));
        }
        let mut dest = vec![0; credit as usize];
        let r = call(&mut vec![0; credit as usize], &mut dest);
        dest.truncate((r >> 32) as usize);
        match r as u32 {
            0 => return Ok(dest),
            23 => continue,
            32 => return Err(String::from_utf8(dest).unwrap()),
            _ => unreachable!("invalid vector tape"),
        }
    }
}
pub fn bake(p: &Plan) -> Result<Vec<u8>, String> {
    let (records, refusals) = wire::drawings(p);
    let sites = loan(|tmp, dst| ast::ast_drawings(&records, &refusals, tmp, dst).unwrap())?;
    let data = wire::candidates(p);
    let mut selected = vec![0; data.len()];
    let n = ast::ast_choose_for_select(&data, &mut selected).unwrap();
    selected.truncate(usize::try_from(n).unwrap());
    let mut order = vec![0; 2 * p.icons.len()];
    loan(|tmp, dst| {
        let words = dst.len() / 4;
        ast::ast_product(
            &sites,
            &selected,
            &mut order,
            &mut vec![0; words],
            &mut vec![0; words],
            &mut vec![0; words],
            tmp,
            dst,
        )
        .unwrap()
    })
}
