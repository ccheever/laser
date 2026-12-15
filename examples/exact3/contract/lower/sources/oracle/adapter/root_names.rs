use std::collections::HashMap;

fn positions(names: &[&str], states: Option<usize>) -> Vec<u32> {
    let mut data = Vec::new();
    let mut ends = Vec::new();
    for s in names {
        data.extend_from_slice(s.as_bytes());
        ends.push(u32::try_from(data.len()).unwrap());
    }
    let mut slots = vec![0; names.len() * 4];
    let mut indices = vec![0; names.len()];
    let count = if let Some(n) = states {
        cl_ffi::cl_root_names_slots(
            &data,
            &ends,
            n.try_into().unwrap(),
            &mut slots,
            &mut indices,
        )
    } else {
        cl_ffi::cl_root_names_first(&data, &ends, &mut slots, &mut indices)
    }
    .unwrap();
    crate::pack::reached("root_names");
    assert_ne!(count, u32::MAX);
    indices.truncate(count as usize);
    indices
}

pub(crate) fn first<'a>(names: impl Iterator<Item = &'a str>) -> HashMap<&'a str, usize> {
    let words: Vec<_> = names.collect();
    positions(&words, None)
        .into_iter()
        .map(|i| (words[i as usize], i as usize))
        .collect()
}

pub(crate) fn slots(root: &contract_syntax::Component) -> HashMap<&str, Result<usize, usize>> {
    let words: Vec<_> = root
        .states
        .iter()
        .map(|s| s.name.as_str())
        .chain(root.mutations.iter().map(|m| m.name.as_str()))
        .collect();
    let n = root.states.len();
    positions(&words, Some(n))
        .into_iter()
        .map(|i| {
            let v = cl_ffi::cl_sources_slot(i, n.try_into().unwrap()).unwrap();
            (
                words[i as usize],
                if v >> 32 == 0 {
                    Ok(v as usize)
                } else {
                    Err(v as u32 as usize)
                },
            )
        })
        .collect()
}
