#[allow(unsafe_code, unused_imports, dead_code)]
mod probe {
    include!(concat!(env!("GM_WORK"), "/abi/probe.rs"));
}

fn buffer_error(description: &str) -> String {
    let detail = description.as_bytes();
    let n = probe::gm_probe_error(detail, &mut []).unwrap();
    let mut text = vec![0; n as usize];
    probe::gm_probe_error(detail, &mut text).unwrap();
    String::from_utf8(text).unwrap()
}

pub(crate) fn timestamp_counter_set(
    device: &ProtocolObject<dyn MTLDevice>,
) -> Option<Obj<dyn MTLCounterSet>> {
    let mut request = 0;
    let mut sets = None;
    let mut current: Option<Obj<dyn MTLCounterSet>> = None;
    loop {
        let result = match request {
            0 => device.supportsCounterSampling(MTLCounterSamplingPoint::AtStageBoundary),
            1 => {
                sets = device.counterSets().map(IntoIterator::into_iter);
                sets.is_some()
            }
            2 => {
                current = sets.as_mut().unwrap().next();
                current.is_some()
            }
            3 => {
                // SAFETY: the SDK timestamp constant lives for the process.
                let target = unsafe { MTLCommonCounterSetTimestamp };
                current.as_ref().unwrap().name().isEqualToString(target)
            }
            4 => return current,
            5 => return None,
            _ => unreachable!("invalid probe request"),
        };
        request = probe::gm_probe_step(request, result).unwrap();
    }
}
