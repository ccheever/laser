    let values = crate::inspect::values(desc, files);
    let mut dst = vec![0; 128 + part.len() * 2 + values.len()];
    let size = st_k::st_baked_fields(&part, digest, desc.digest, values.as_bytes(), &mut dst).unwrap();
    dst.truncate(usize::try_from(size).map_err(|_| "invalid baked fields")?);
    Ok(String::from_utf8(dst).unwrap())
}
