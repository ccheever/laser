// Convert borrowed rows to a synchronous byte loan. Both the equivalence
// classes and their stable order are produced by the K table.
pub(super) fn key_rows<'a>(paths:bool, input:impl IntoIterator<Item=&'a [u8]>)->(Vec<u32>,Vec<u32>) {
    let mut bytes=Vec::new();
    let mut ends=Vec::new();
    for raw in input {
        bytes.extend_from_slice(raw);
        ends.push(u32::try_from(bytes.len()).unwrap());
    }
    let mut ids=vec![0;ends.len()];
    let mut order=vec![0;ends.len()];
    let n=cli_k::name_table::cli_import_ids(paths,&bytes,&ends,&mut ids,&mut order).unwrap();
    order.truncate(usize::try_from(n).unwrap());
    (ids,order)
}
