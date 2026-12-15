#[cfg(steps_trace)]
if std::env::var_os("CS_STEPS_TRACE").is_some() {
    use std::io::Write;
    let mut trace=std::fs::OpenOptions::new().append(true).create(true).open("calls.bin").unwrap();
    let mut data=Vec::new();
    for x in [op,pos,occurrences,r.status,r.value,size.try_into().unwrap()] {
        data.extend(x.to_le_bytes());
    }
    let bytes=|xs:&[u32]|xs.iter().flat_map(|x|x.to_le_bytes()).collect::<Vec<_>>();
    for block in [&bytes(tokens)[..],text,self.source.as_bytes(),context.as_bytes(),&bytes(&state),
        &bytes(&d.rows[..state[3]as usize*4]),&d.cells[..state[4]as usize].iter().flat_map(|x|x.to_le_bytes()).collect::<Vec<_>>(),
        &bytes(&d.ranges[..state[5]as usize*2]),&kinds[..state[5]as usize],&bytes(&d.edges[..state[6]as usize]),&d.buf[..state[7]as usize],
        &bytes(&side[..state[1]as usize*4]),&msg[..state[2]as usize]]{
        data.extend(u32::try_from(block.len()).unwrap().to_le_bytes());
        data.extend(block);
    }
    trace.write_all(&data).unwrap();
}
