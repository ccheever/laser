// Borrow scratch for the K diagnostic builder. Only materialize the
// public exact_diag type after K commits its complete record.
fn data_diagnostic(run: impl Fn(&mut [u64], &mut [u8], &mut [u8], &mut [u8], &mut [u8], &mut [u8])->i64)
    ->exact_diag::Diagnostic {
    let mut size=2048usize;
    loop {
        let mut out=vec![0;size];
        let n=run(&mut vec![0;size/2],&mut vec![0;size],&mut vec![0;size],
                  &mut vec![0;size],&mut vec![0;size],&mut out);
        if n==-1 {size=size.checked_mul(2).unwrap();continue}
        let used=usize::try_from(n).expect("K rejected diagnostic arguments");
        return serde_json::from_slice(&out[..used]).expect("invalid diagnostic record from K")
    }
}
