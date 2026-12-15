pub fn ty(t: &Ty) -> String {
    let mut table = Terms::default();
    let root = table.ty(t);
    let mut dst = vec![0; 64];
    loop {
        let n = cli_k::cli_ty(root, &table.nodes, &table.edges, &table.data, &mut dst).unwrap();
        if n == -1 {
            dst.resize(dst.len() * 2, 0);
            continue;
        }
        dst.truncate(usize::try_from(n).unwrap());
        return String::from_utf8(dst).unwrap();
    }
}

fn lean_zero(t: &Ty, shapes: &Shapes) -> String {
    let mut table = Terms::default();
    let root = table.ty(t);
    table.definitions(shapes);
    let mut dst = vec![0; 128];
    let mut frames = vec![0; 4 * (table.shapes.len() / 5 + 1)];
    loop {
        let n = cli_k::cli_lean_zero(
            root,
            &table.nodes,
            &table.edges,
            &table.shapes,
            &table.fields,
            &table.data,
            &mut frames,
            &mut dst,
        )
        .unwrap();
        if n == -1 {
            dst.resize(dst.len() * 2, 0);
            continue;
        }
        dst.truncate(usize::try_from(n).unwrap());
        return String::from_utf8(dst).unwrap();
    }
}

fn record_names(t: &Ty, out: &mut Vec<String>) {
    let mut table = Terms::default();
    let root = table.ty(t);
    let count = table.nodes.len() / 5;
    let mut ranges = vec![0; count * 2];
    let n = cli_k::cli_record_names(
        root,
        &table.nodes,
        &table.edges,
        &mut vec![0; count],
        &mut ranges,
    )
    .unwrap();
    for pair in ranges[..usize::try_from(n).unwrap()].chunks_exact(2) {
        out.push(
            String::from_utf8(table.data[pair[0] as usize..pair[1] as usize].to_vec()).unwrap(),
        );
    }
}
