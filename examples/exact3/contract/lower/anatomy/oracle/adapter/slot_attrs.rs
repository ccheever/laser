fn slot_attributes<'a>(file: &'a File, own: &'a [Attr]) -> Vec<&'a Attr> {
    let input = slot_input(file, own);
    let n = input.attrs.len();
    let mut dst = vec![0; n];
    let used = cl_ffi::cl_anatomy_slot_attrs(
        &input.styles, &input.selected, &input.descriptors, &input.ids,
        &mut vec![0; n], &mut vec![0; n], &mut vec![0; n], &mut dst,
    ).unwrap();
    dst[..used as usize].iter().map(|&i| input.attrs[i as usize]).collect()
}
