pub(crate) mod device_ffi {
    include!(env!("DEVICE_ABI"));
    #[link(name = "devices", kind = "static")]
    unsafe extern "C" {}
}

fn device_set(ids: &BTreeSet<String>) -> Vec<u8> {
    let mut bytes = Vec::new();
    for id in ids {
        bytes.extend_from_slice(&u32::try_from(id.len()).unwrap().to_le_bytes());
        bytes.extend_from_slice(id.as_bytes());
    }
    bytes
}

fn candidate_frames(sims: &[HumanSimulator]) -> Vec<u8> {
    let mut bytes = Vec::new();
    for s in sims {
        for field in [&s.udid, &s.name, &s.runtime, &s.state, &s.device_type] {
            bytes.extend_from_slice(&u32::try_from(field.len()).unwrap().to_le_bytes());
            bytes.extend_from_slice(field.as_bytes());
        }
    }
    bytes
}

fn take_field(frame: &mut &[u8]) -> String {
    let n = u32::from_le_bytes(frame[..4].try_into().unwrap()) as usize;
    let text = std::str::from_utf8(&frame[4..4 + n]).unwrap().to_string();
    *frame = &frame[4 + n..];
    text
}

fn native_rows(mut frame: &[u8]) -> Vec<HumanSimulator> {
    let mut rows = Vec::new();
    while !frame.is_empty() {
        rows.push(HumanSimulator {
            udid: take_field(&mut frame),
            name: take_field(&mut frame),
            runtime: take_field(&mut frame),
            state: take_field(&mut frame),
            device_type: take_field(&mut frame),
        });
    }
    rows
}

impl HumanSimulator {
    pub fn is_booted(&self) -> bool {
        device_ffi::at_is_booted(self.state.as_bytes()).unwrap()
    }

    pub fn is_iphone(&self) -> bool {
        device_ffi::at_is_iphone(self.name.as_bytes(), self.device_type.as_bytes()).unwrap()
    }

    pub fn os_label(&self) -> String {
        let mut d = vec![0; self.runtime.len() + 40];
        let n = device_ffi::at_os_label(self.runtime.as_bytes(), &mut d).unwrap();
        String::from_utf8(d[..n as usize].to_vec()).unwrap()
    }
}

pub fn parse_ios_version(runtime: &str) -> Option<(u32, u32, u32)> {
    let mut v = [0; 3];
    device_ffi::at_parse_ios_version(runtime.as_bytes(), &mut v)
        .unwrap()
        .then_some((v[0], v[1], v[2]))
}

pub fn sort_candidates(
    candidates: &[HumanSimulator],
    remembered: Option<&str>,
) -> Vec<HumanSimulator> {
    let mut order = vec![0; candidates.len()];
    let n = device_ffi::at_rank_rows(
        &candidate_frames(candidates),
        &[],
        &[],
        remembered.unwrap_or("").as_bytes(),
        remembered.is_some(),
        true,
        &mut order,
        &mut [],
    )
    .unwrap();
    order[..n as usize]
        .iter()
        .map(|i| candidates[*i as usize].clone())
        .collect()
}

fn inventory_rows(
    input_len: usize,
    mut read: impl FnMut(&mut [u8]) -> Result<u64>,
) -> Result<Vec<HumanSimulator>> {
    let mut d = Vec::new();
    let mut size = input_len.saturating_add(256).min(u32::MAX as usize);
    for attempt in 0..2 {
        d.try_reserve_exact(size - d.len())
            .map_err(|_| "inventory storage refused")?;
        d.resize(size, 0);
        let code = read(&mut d)?;
        let n = code as u32 as usize;
        match code >> 32 {
            0 if n <= size => return Ok(native_rows(&d[..n])),
            2 if n <= size => {
                d.truncate(n);
                return Err(String::from_utf8(d).unwrap().into());
            }
            3 if attempt == 0 && n > size => size = n,
            _ => return Err("inventory storage refused".into()),
        }
    }
    Err("inventory storage refused".into())
}

pub fn parse_available_simulators(
    inventory_json: &str,
    pool_udids: &BTreeSet<String>,
) -> Result<Vec<HumanSimulator>> {
    let pool = device_set(pool_udids);
    inventory_rows(inventory_json.len(), |d| {
        device_ffi::at_available_rows(inventory_json.as_bytes(), &pool, d)
            .map_err(|_| "inventory storage refused".into())
    })
}

pub fn select_simulator(
    candidates: &[HumanSimulator],
    query: Option<&str>,
    installed_udids: &BTreeSet<String>,
    remembered: Option<&str>,
) -> Selection {
    let mut indices = vec![0; candidates.len()];
    let query = query.unwrap_or("").as_bytes();
    let mut d = vec![0; query.len() + 128];
    let code = device_ffi::at_rank_rows(
        &candidate_frames(candidates),
        query,
        &device_set(installed_udids),
        remembered.unwrap_or("").as_bytes(),
        remembered.is_some(),
        false,
        &mut indices,
        &mut d,
    )
    .unwrap();
    let n = code as u32 as usize;
    match code >> 32 {
        0 | 256 => Selection::Chosen {
            device: candidates[indices[0] as usize].clone(),
            matched_by_substring: code >> 32 == 256,
        },
        1 => Selection::Ambiguous(
            indices[..n]
                .iter()
                .map(|i| candidates[*i as usize].clone())
                .collect(),
        ),
        2 => Selection::NotFound(String::from_utf8(d[..n].to_vec()).unwrap()),
        _ => panic!("invalid selection response"),
    }
}

pub fn parse_launch_pid(stdout: &str) -> Option<u32> {
    std::num::NonZeroU32::new(device_ffi::at_parse_launch_pid(stdout.as_bytes()).unwrap())
        .map(|v| v.get())
}

pub fn log_predicate(pid: Option<u32>) -> String {
    let mut d = [0; 96];
    let n = device_ffi::at_log_predicate(pid.is_some(), pid.unwrap_or_default(), &mut d).unwrap();
    String::from_utf8(d[..n as usize].to_vec()).unwrap()
}
