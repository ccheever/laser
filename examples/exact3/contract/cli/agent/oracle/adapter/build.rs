use crate::agent_transport::{plan, unpack as decode_tree};
use exact_plan::Plan;

pub(crate) fn tables(p: &Plan) -> (Vec<u32>, Vec<u32>, Vec<u32>) {
    let routes = p
        .routes
        .iter()
        .flat_map(|r| {
            [
                r.name.0,
                r.pattern.0,
                r.parent.map_or(u32::MAX, |q| q.0),
                r.tab as u32,
                r.notfound as u32,
                r.render as u32,
                r.activate as u32,
            ]
        })
        .collect();
    let queries = p.query_params.iter().map(|q| q.name.0).collect();
    let maxima = p.list_maxima.iter().map(|l| l.maximum).collect();
    (routes, queries, maxima)
}

/// Build the capability manifest for a validated plan.
pub fn agent_manifest(p: &Plan) -> Result<AgentManifest, String> {
    let (plan, text) = plan(p);
    let (routes, queries, maxima) = tables(p);
    let mut used = [0; 5];
    let mut cap = 1024;
    let mut rows = Vec::new();
    let mut buf = Vec::new();
    let mut frames = vec![0; 4 * p.types.len() + 4];
    let mut tmp = Vec::new();
    let mut work = vec![0; 3 * p.types.len().max(queries.len())];
    let tools = loop {
        rows.resize(cap, 0);
        buf.resize(cap, 0);
        tmp.resize(cap, 0);
        let n = cli_k::cli_manifest_start(
            &plan,
            &text,
            p.app_id.as_bytes(),
            &routes,
            &queries,
            &maxima,
            &mut work,
            &mut frames,
            &mut tmp,
            &mut used,
            &mut rows,
            &mut buf,
        )
        .unwrap();
        if n == -1 {
            cap = crate::agent_transport::grow(cap);
            continue;
        }
        break u32::try_from(n).unwrap();
    };
    let mut scan = crate::agent_transport::scan_columns(p);
    let mut loan = 512;
    let mut meta = [0; 2];
    let mut face = Vec::new();
    let mut data = Vec::new();
    let mut sig = Vec::new();
    let mut fields = Vec::new();
    let mut order = Vec::new();
    let mut aux = Vec::new();
    let mut err = Vec::new();
    let mut digest = [0; 64];
    while used[4] < tools {
        let hash_len = loop {
            face.resize(loan, 0);
            data.resize(loan, 0);
            sig.resize(loan, 0);
            fields.resize(loan, 0);
            order.resize(loan, 0);
            aux.resize(loan, 0);
            frames.resize(loan.max(frames.len()), 0);
            tmp.resize(loan.max(tmp.len()), 0);
            err.resize(loan, 0);
            let n = cli_k::cli_prepare_face(
                &plan,
                &text,
                &used,
                &mut face,
                &mut data,
                &mut meta,
                &mut sig,
                &mut fields,
                &mut frames,
                &mut order,
                &mut aux,
                &mut tmp,
                &mut digest,
                &mut err,
            )
            .unwrap();
            if n == -1 {
                loan = crate::agent_transport::grow(loan);
                continue;
            }
            if n <= -10 {
                return Err(std::str::from_utf8(&err[..(-10 - n) as usize])
                    .unwrap()
                    .into());
            }
            break usize::try_from(n).unwrap();
        };
        loop {
            let size = cli_k::cli_append_tool(
                &plan,
                &text,
                &maxima,
                &face[..meta[0] as usize],
                &data[..meta[1] as usize],
                &digest[..hash_len],
                &mut scan,
                &mut frames,
                &mut used,
                &mut rows,
                &mut buf,
            )
            .unwrap();
            if size != -1 {
                if size < 0 {
                    return Err(String::from("invalid tool transaction"));
                }
                break;
            }
            cap = crate::agent_transport::grow(cap);
            rows.resize(cap, 0);
            buf.resize(cap, 0);
        }
    }
    let n = cli_k::cli_manifest_finish(&plan, &used, &mut rows).unwrap();
    Ok(seal_manifest(decode_tree(
        &rows[..usize::try_from(n).unwrap()],
        &buf[..used[1] as usize],
    )))
}
