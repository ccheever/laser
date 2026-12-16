fn row_names(value:&str)->Vec<&str> {
    let mut words=vec![0;value.len().saturating_add(1).min(u32::MAX as usize)];
    let n=usize::try_from(crate::fw::cli_row_names(value.as_bytes(),&mut words).unwrap()).unwrap();
    words[..n].chunks_exact(2).map(|r|&value[r[0] as usize..r[1] as usize]).collect()
}
