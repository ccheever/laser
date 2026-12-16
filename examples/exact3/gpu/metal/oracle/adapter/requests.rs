#[allow(unsafe_code, unused_imports, dead_code)]
mod requests {
    include!(concat!(env!("GM_WORK"), "/abi/requests.rs"));
}

pub(crate) fn sample_timestamps(device: &ProtocolObject<dyn MTLDevice>) -> (u64, u64) {
    let mut packet = [0; 3];
    let n = requests::gm_clock_request(&mut packet).unwrap();
    let [1, cpu, gpu] = &mut packet[..n as usize] else {
        unreachable!("invalid clock request")
    };
    // SAFETY: K lent distinct initialized output words for this synchronous SDK call.
    unsafe {
        device.sampleTimestamps_gpuTimestamp(NonNull::from(&mut *cpu), NonNull::from(&mut *gpu))
    };
    (*cpu, *gpu)
}

pub(crate) fn counter_sample_buffer(
    device: &ProtocolObject<dyn MTLDevice>,
    set: &ProtocolObject<dyn MTLCounterSet>,
    samples: usize,
) -> Result<Obj<dyn MTLCounterSampleBuffer>, String> {
    let mut packet = [0; 10];
    let n = requests::gm_buffer_requests(&mut packet, samples as u64).unwrap();
    let mut desc = None;
    for command in packet[..n as usize].chunks_exact(2) {
        match *command {
            [2, 0] => desc = Some(MTLCounterSampleBufferDescriptor::new()),
            [3, 1] => desc.as_ref().unwrap().setCounterSet(Some(set)),
            [4, 0] => desc
                .as_ref()
                .unwrap()
                .setStorageMode(MTLStorageMode::Shared),
            // SAFETY: gm_timestamp_begin supplies a positive, even count at most 4096.
            [5, count] => unsafe { desc.as_ref().unwrap().setSampleCount(count as usize) },
            [6, 0] => {
                return device
                    .newCounterSampleBufferWithDescriptor_error(desc.as_ref().unwrap())
                    .map_err(|e| buffer_error(&error_text(Some(&e))));
            }
            _ => unreachable!("invalid sample buffer request"),
        }
    }
    unreachable!("missing allocation request")
}

pub(crate) fn attach_pass_timestamps(
    desc: &MTLRenderPassDescriptor,
    buffer: &ProtocolObject<dyn MTLCounterSampleBuffer>,
    start_index: usize,
    end_index: usize,
) {
    let mut packet = [0; 14];
    let n = requests::gm_pass_requests(
        &mut packet,
        start_index as u64,
        end_index as u64,
        MTLCounterDontSample as u64,
    )
    .unwrap();
    let mut attachments = None;
    let mut slot = None;
    for command in packet[..n as usize].chunks_exact(2) {
        // SAFETY: K selects slot zero and only the caller's checked sample
        // indices or the SDK's no-sample value. All loans end before encoding.
        unsafe {
            match *command {
                [7, 0] => attachments = Some(desc.sampleBufferAttachments()),
                [8, index] => {
                    slot = Some(
                        attachments
                            .as_ref()
                            .unwrap()
                            .objectAtIndexedSubscript(index as usize),
                    )
                }
                [9, 1] => slot.as_ref().unwrap().setSampleBuffer(Some(buffer)),
                [10, index] => slot
                    .as_ref()
                    .unwrap()
                    .setStartOfVertexSampleIndex(index as usize),
                [11, index] => slot
                    .as_ref()
                    .unwrap()
                    .setEndOfVertexSampleIndex(index as usize),
                [12, index] => slot
                    .as_ref()
                    .unwrap()
                    .setStartOfFragmentSampleIndex(index as usize),
                [13, index] => slot
                    .as_ref()
                    .unwrap()
                    .setEndOfFragmentSampleIndex(index as usize),
                _ => unreachable!("invalid timestamp attachment request"),
            }
        }
    }
}
