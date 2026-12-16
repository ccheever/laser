    let mut spans=Vec::new();
    let mut data=Vec::new();
    for (path,name,package) in &svgs {
        for bytes in [path.as_os_str().as_encoded_bytes(),name.as_bytes(),package.as_ref().map_or(&[][..],|p|p.as_os_str().as_encoded_bytes())] {
            spans.push(u32::try_from(data.len()).unwrap());
            spans.push(u32::try_from(bytes.len()).unwrap());
            data.extend_from_slice(bytes);
        }
        spans.push(u32::from(package.is_some()));
    }
    let mut ids=vec![0;svgs.len()];
    let n=crate::fs_ffi::cli_forma_svgs(&data,&spans,&mut ids).unwrap();
    ids[..n as usize].iter().map(|&i|svgs[i as usize].clone()).collect()
