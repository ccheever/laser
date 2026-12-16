use crate::bridge::library as k;

fn text(id: u32) -> String {
    let mut b = [0; 64];
    let n = k::xcli_surface_text(id, &mut b).unwrap();
    std::str::from_utf8(&b[..n as usize]).unwrap().to_owned()
}

pub fn compute_exact3_surface_summary(project_dir: &Path) -> Result<Exact3SurfaceSummary, String> {
    let mut st = [0; 6];
    let mut op = k::xcli_surface(0, true, &[], &[], &mut st).unwrap();
    let mut src = String::new();
    let mut error = String::new();
    loop {
        let mut rows = vec![];
        let mut app = String::new();
        let ok = match op {
            1 => project_dir.join(text(12)).is_file(),
            2 => match fs::read_to_string(project_dir.join(text(12))) {
                Ok(s) => {
                    src = s;
                    true
                }
                Err(e) => {
                    error = e.to_string();
                    false
                }
            },
            3 => match contract_syntax::parse(&src) {
                Ok(file) => {
                    for c in &file.components {
                        rows.extend([
                            c.states.len() as u32,
                            c.actions.len() as u32,
                            c.mutations.len() as u32,
                            c.tasks.len() as u32,
                        ]);
                    }
                    true
                }
                Err(_) => false,
            },
            4 => match fs::read_to_string(project_dir.join(text(13))) {
                Ok(s) => {
                    app = s;
                    true
                }
                Err(_) => false,
            },
            5 => {
                return Ok(Exact3SurfaceSummary {
                    kind: text(8),
                    screen_count: st[1] as usize,
                    state_count: st[2] as usize,
                    action_count: st[3] as usize,
                    host_targets: (0..8).filter(|i| st[4] & (1 << i) != 0).map(text).collect(),
                    audit_codes: (0..st[5]).map(|_| text(9)).collect(),
                })
            }
            10 | 11 => return Err(text(op) + &error),
            _ => panic!("invalid summary operation"),
        };
        op = k::xcli_surface(op, ok, &rows, app.as_bytes(), &mut st).unwrap();
    }
}
