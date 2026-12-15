use super::view;
use exact_plan::Plan;

pub fn project(p: &Plan, extra: &[String], exports: Option<&[String]>) -> Vec<u8> {
    let rows: Vec<u32> = p
        .derives
        .iter()
        .flat_map(|d| {
            [
                d.body.offset,
                d.body.len,
                d.owner.map_or(u32::MAX, |x| x.0),
                d.unsettled as u32,
                d.ty.0,
            ]
        })
        .collect();
    view::view(p, extra, exports, |body| {
        let i = cli_k::cli_emit_alias(&rows, &p.code, body).unwrap();
        assert_ne!(i, u32::MAX - 1);
        p.derives.get(i as usize).map_or(body, |d| p.code(d.body))
    })
}
