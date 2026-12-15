    let mut raw = vec![0; MAX_JSON_LINE_BYTES + 1];
    let mut used = 0;
    let mut reply = String::new();
    let mut refusal = [0; 160];
    let mut request = 0;
    let mut line = 0;
    let mut result = Ok(());
    loop {
        result = match request {
            0 => reader.fill_buf().map(|buf| {
                let progress = pt::pt_line(buf, &mut raw, used).unwrap();
                used = ((progress >> 32) & 0xffffff) as u32;
                line = (progress >> 56) as u32;
                progress as u32 as usize
            }).map(|n| reader.consume(n)),
            1 => {
                reply = handle_json_line(session, std::str::from_utf8(&raw[..used as usize]).unwrap());
                Ok(())
            }
            2 => writeln!(writer, "{reply}"),
            3 => {
                used = 0;
                writer.flush()
            }
            4 | 5 => return result,
            _ => unreachable!(),
        };
        let next = pt::pt_io(request, line, result.is_ok(), &raw[..used as usize], &mut refusal).unwrap();
        request = next & 255;
        if next >> 8 != 0 {
            reply = String::from_utf8(refusal[..(next >> 8) as usize].to_vec()).unwrap();
        }
    }
}
