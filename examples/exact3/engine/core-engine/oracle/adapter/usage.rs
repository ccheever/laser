fn ce_usage(data: bool, plan: Option<&exact_plan::Plan>, used: &exact_core_plan::Counts) -> bool {
    let mut request = 0;
    let mut present = false;
    let mut count = 0;
    let mut package = "";
    let viewport = plan.is_none();
    loop {
        request = ce_bindings::ce_usage(request, data, viewport, present, count, package.as_bytes()).unwrap();
        match request {
            0 => return false,
            1 => return true,
            2 => present = !plan.unwrap().resources.is_empty(),
            3 => present = !plan.unwrap().fetches.is_empty(),
            4 => {
                let mut key = [0; 32];
                let end = ce_bindings::ce_usage_key(viewport, &mut key).unwrap() as usize;
                present = used.contains_key(core::str::from_utf8(&key[..end]).unwrap());
            }
            5 => count = plan.unwrap().views.len() as u64,
            u64::MAX => panic!("invalid admission cursor"),
            n => {
                let p = plan.unwrap();
                package = p.str(p.views[(n - 6) as usize].package);
            }
        }
    }
}
