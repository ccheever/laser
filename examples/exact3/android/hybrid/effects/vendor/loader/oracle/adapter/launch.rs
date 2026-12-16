use crate::{path_k::*, Request};
use exact_plan::{
    launch_set::{LaunchBody, LaunchRow},
    Plan,
};
#[path = "projection.rs"]
mod projection;
#[path = "rows.rs"]
mod rows;
use crate::k::{loader_plan_begin, loader_plan_step};
use projection::Projection;
struct Decoded {
    plan: Plan,
    header: Vec<u64>,
    cells: Vec<u64>,
    storage: Vec<u8>,
}
fn decoded_plan(bytes: &[u8]) -> Option<Decoded> {
    use crate::provider_k::plan_adapter_decode;
    use exact_plan::table_id;
    let mask = table_id::ALL_MASK;
    let (mut scratch, mut payload, mut owned) = (Vec::new(), Vec::new(), Vec::new());
    let mut result = [0; 24 + 3 * table_id::COUNT];
    loop {
        let tag = plan_adapter_decode(
            bytes,
            mask as u64,
            (mask >> 64) as u64,
            0,
            b"",
            false,
            &mut scratch,
            &mut result,
            &mut payload,
            &mut owned,
        )
        .unwrap();
        match tag {
            0 => {
                return Some(Decoded {
                    plan: Plan::from_loader_k(&result, &payload, &owned).unwrap(),
                    header: result.to_vec(),
                    cells: payload,
                    storage: owned,
                })
            }
            36 if result[9] as usize > scratch.len() => scratch.resize(result[9] as usize, 0),
            36 if result[10] as usize > payload.len() || result[11] as usize > owned.len() => {
                payload.resize(result[10] as usize, 0);
                owned.resize(result[11] as usize, 0);
            }
            _ => return None,
        }
    }
}

pub fn requests(bytes: &[u8], url: &str) -> Vec<Request> {
    collect(bytes, url, false)
        .map(|(_, rows)| rows)
        .unwrap_or_default()
}
pub(crate) fn collect(bytes: &[u8], url: &str, manifest: bool) -> Option<(u16, Vec<Request>)> {
    let mut c = [0; 5];
    let mut op = loader_plan_begin(bytes, manifest, &mut c).unwrap();
    let mut plan = None;
    let mut rows = vec![];
    let mut request = None::<Request>;
    let mut output = vec![];
    let at = loader_path_offset(url.as_bytes()).unwrap();
    let path = if at == u32::MAX {
        "/"
    } else {
        &url[at as usize..]
    };
    loop {
        let i = c[2] as usize;
        let (ok, method, n, size) = match op {
            1 => {
                plan = decoded_plan(bytes);
                (plan.is_some(), "", 0, 0)
            }
            2 => {
                let p = plan.as_ref().unwrap();
                rows = rows::rows(&p.plan, &p.header, &p.cells, &p.storage);
                (
                    true,
                    "",
                    u32::try_from(rows.len()).expect("length exceeds K slice width"),
                    p.plan.route_guards.len() as u64,
                )
            }
            3 => (
                guard_safe_pre_url(&plan.as_ref().unwrap().plan, &rows[i]),
                "",
                0,
                0,
            ),
            4 => {
                request = resolve(&plan.as_ref().unwrap().plan, &rows[i], path);
                request.as_ref().map_or((false, "", 0, 0), |r| {
                    (
                        true,
                        r.method.as_str(),
                        u32::try_from(r.headers.len()).expect("length exceeds K slice width"),
                        r.body.len() as u64,
                    )
                })
            }
            5 => {
                output.push(request.take().unwrap());
                (true, "", 0, 0)
            }
            6 => return Some((u16::try_from(c[0]).ok()?, output)),
            _ => return None,
        };
        op = loader_plan_step(&mut c, ok, method.as_bytes(), n, size).unwrap();
    }
}
pub fn guard_safe_pre_url(plan: &Plan, row: &LaunchRow) -> bool {
    let p = Projection::new(plan, row);
    let r = loader_resource(&p.s, row.resource.as_bytes(), &p.resources).unwrap();
    loader_guard_safe(&p.v, &p.guards, &p.nodes, p.gate, p.args, r).unwrap()
}
fn bytes(h: &[u32], at: u32) -> Vec<u8> {
    let p = at as usize;
    h[p + 1..p + 1 + h[p] as usize]
        .iter()
        .map(|&v| u8::try_from(v).expect("invalid K string byte"))
        .collect()
}
pub fn resolve(plan: &Plan, row: &LaunchRow, url: &str) -> Option<Request> {
    let p = Projection::new(plan, row);
    let r = loader_resource(&p.s, row.resource.as_bytes(), &p.resources).unwrap();
    let (mode, doc) = match &row.body {
        LaunchBody::Empty => (0, ""),
        LaunchBody::Json => (1, ""),
        LaunchBody::Graphql(d) => (2, d.as_str()),
    };
    let mut size: usize = 16384;
    loop {
        let (mut h, mut a) = (vec![0; size], vec![0; size]);
        match loader_top(&p.s, url.as_bytes(), &p.v, &mut h, &mut a).unwrap() {
            0 => return None,
            2 => {
                size = size.checked_mul(2).filter(|n| u32::try_from(*n).is_ok())?;
                continue;
            }
            _ => {}
        }
        let mut result = [0; 3];
        let mut nodes = p.nodes.clone();
        let op = loader_resolve(
            &p.s,
            row.url.as_bytes(),
            row.method.as_bytes(),
            doc.as_bytes(),
            &p.v,
            &p.guards,
            p.gate,
            p.args,
            r,
            mode,
            &mut nodes,
            &mut h,
            &mut result,
        )
        .unwrap();
        match op {
            0 => return None,
            2 => {
                size = size.checked_mul(2).filter(|n| u32::try_from(*n).is_ok())?;
                continue;
            }
            _ => {
                return Some(Request {
                    capability: (),
                    target: row.resource.clone(),
                    method: row.method.clone(),
                    headers: row.headers.clone(),
                    url: String::from_utf8(bytes(&h, result[0])).unwrap(),
                    body: bytes(&h, result[1]),
                    forced: false,
                    cacheable: result[2] != 0,
                })
            }
        }
    }
}
