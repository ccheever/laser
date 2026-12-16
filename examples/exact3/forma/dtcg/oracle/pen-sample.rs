    let mut out=super::pen_columns(read);
    for note in notes{crate::samples::field(&mut out,&note);}
    Ok(out)
}
