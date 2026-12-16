pub(crate) fn attach_compute_timestamps(
    desc: &MTLComputePassDescriptor,
    buffer: &ProtocolObject<dyn MTLCounterSampleBuffer>,
    start_index: usize,
    end_index: usize,
) {
    let mut packet = [0; 10];
    let count =
        gm_stamp::gm_compute_stamp(&mut packet, start_index as u64, end_index as u64).unwrap();
    let mut attachments = None;
    let mut slot = None;
    for command in packet[..count as usize].chunks_exact(2) {
        // SAFETY: the request selects slot zero, the borrowed buffer and
        // the two checked indices from the timestamp allocation.
        unsafe {
            match *command {
                [1, 0] => attachments = Some(desc.sampleBufferAttachments()),
                [2, 0] => slot = Some(attachments.as_ref().unwrap().objectAtIndexedSubscript(0)),
                [3, 1] => slot.as_ref().unwrap().setSampleBuffer(Some(buffer)),
                [4, n] => slot
                    .as_ref()
                    .unwrap()
                    .setStartOfEncoderSampleIndex(n as usize),
                [5, n] => slot
                    .as_ref()
                    .unwrap()
                    .setEndOfEncoderSampleIndex(n as usize),
                _ => unreachable!("invalid compute timestamp request"),
            }
        }
    }
}
