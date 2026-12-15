use crate::{path_k::*, Request};
use exact_plan::{
    launch_set::{LaunchBody, LaunchRow, LaunchSet},
    Plan,
};
mod projection;
use crate::k::{loader_plan_begin, loader_plan_step};
use projection::Projection;
pub fn requests(bytes: &[u8], url: &str) -> Vec<Request> {
    collect(bytes, url, false)
        .map(|(_, rows)| rows)
        .unwrap_or_default()
}
pub(crate) fn collect(bytes: &[u8], url: &str, manifest: bool) -> Option<(u16, Vec<Request>)> {
    let mut c = [0; 5];
    let mut op = loader_plan_begin(bytes, manifest, &mut c).unwrap();
    let mut plan = None;
    let mut set = LaunchSet::<String>::default();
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
                plan = Plan::decode(bytes).ok();
                (plan.is_some(), "", 0, 0)
            }
            2 => {
                let p = plan.as_ref().unwrap();
                set = LaunchSet::derive(p);
                (
                    true,
                    "",
                    u32::try_from(set.rows.len()).expect("length exceeds K slice width"),
                    p.route_guards.len() as u64,
                )
            }
            3 => (
                guard_safe_pre_url(plan.as_ref().unwrap(), &set.rows[i]),
                "",
                0,
                0,
            ),
            4 => {
                request = resolve(plan.as_ref().unwrap(), &set.rows[i], path);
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
