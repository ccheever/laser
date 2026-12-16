#[allow(unused_imports, dead_code)]
mod launch_k {
    #[link(name = "launch_provider", kind = "static")]
    unsafe extern "C" {}
    include!(concat!(env!("DIST_LIB"), "/abi/launch_provider.rs"));
}

// Dispatch the Loader's plan requests. The Plan and route providers retain
// their native types while the Loader owns admission, flags and encoding.
fn launch_bytes(bytes: &[u8]) -> Option<Vec<u8>> {
    use exact_loader::launch::{guard_safe_pre_url, resolve};
    use exact_plan::{launch_set::LaunchSet, Plan};
    use launch_k::*;
    let mut state = [0; 5];
    let mut op = loader_plan_begin(bytes, true, &mut state).unwrap();
    let mut plan = None;
    let mut set: Option<LaunchSet<String>> = None;
    let mut pending = None;
    let mut strings = Vec::new();
    let mut fields = vec![0u32; 4];
    loop {
        let index = state[2] as usize;
        let (ok, method, n, size) = match op {
            1 => {
                plan = Plan::decode(bytes).ok();
                (plan.is_some(), "", 0, 0)
            }
            2 => {
                let p = plan.as_ref()?;
                set = Some(LaunchSet::derive(p));
                (
                    true,
                    "",
                    set.as_ref()?.rows.len().try_into().ok()?,
                    p.route_guards.len() as u64,
                )
            }
            3 => (
                guard_safe_pre_url(plan.as_ref()?, &set.as_ref()?.rows[index]),
                "",
                0,
                0,
            ),
            4 => {
                pending = resolve(plan.as_ref()?, &set.as_ref()?.rows[index], "/");
                match pending.as_ref() {
                    Some(r) => (
                        true,
                        r.method.as_str(),
                        r.headers.len().try_into().ok()?,
                        r.body.len() as u64,
                    ),
                    None => (false, "", 0, 0),
                }
            }
            5 => {
                let req = pending.take()?;
                fields[1] += 1;
                fields.push(req.headers.len().try_into().ok()?);
                let mut loan = |s: &[u8]| -> Option<()> {
                    fields.push(strings.len().try_into().ok()?);
                    fields.push(s.len().try_into().ok()?);
                    strings.extend_from_slice(s);
                    Some(())
                };
                loan(req.method.as_bytes())?;
                loan(req.url.as_bytes())?;
                for (k, v) in &req.headers {
                    loan(k.as_bytes())?;
                    loan(v.as_bytes())?;
                }
                loan(&req.body)?;
                (true, "", 0, 0)
            }
            6 => {
                fields[0] = state[0];
                let mut out = vec![0; exact_loader::exls::EXLS_MAX_BYTES];
                let prefix = loader_sha256_prefix_8(bytes).unwrap();
                if loader_encode(&strings, prefix, &mut fields, &mut out).unwrap() != 0 {
                    return None;
                }
                out.truncate(fields[2] as usize);
                return Some(out);
            }
            _ => return None,
        };
        op = loader_plan_step(&mut state, ok, method.as_bytes(), n, size).unwrap();
    }
}
