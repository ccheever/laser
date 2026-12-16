// The checked file owns package and export order. Keep the K result
// with each prepared key until the lowerer reserves its definition.
type NamedDefs = BTreeMap<(String, ContextKey), (u32, String)>;

fn name_definitions(
    file: &contract_syntax::File,
    called: &[Component],
    defs: BTreeMap<(String, ContextKey), ()>,
) -> NamedDefs {
    let mut book = Occurrences::default();
    let mut packages: Vec<_> = file
        .library_packages
        .iter()
        .map(|s| book.add(s.as_bytes()))
        .collect();
    let mut exports: Vec<_> = file
        .library
        .iter()
        .map(|s| book.add(s.as_bytes()))
        .collect();
    let mut rows = Vec::new();
    for c in called {
        let name = book.add(c.name.as_bytes());
        let identity = c
            .params
            .identity
            .as_ref()
            .map_or(u32::MAX, |s| book.add(s.as_bytes()));
        rows.extend([
            name,
            identity,
            u32::from(c.slot) + 2 * u32::from(!c.anatomy.parts.is_empty()),
        ]);
    }
    let mut requests = Vec::new();
    let mut capacity = 0;
    for (name, ctx) in defs.keys() {
        requests.extend([book.add(name.as_bytes()), context_bits(*ctx)]);
        capacity += name.len() + 9;
    }
    let (ids, reps) = book.resolve(false);
    let mut table = Occurrences::default();
    for rep in reps {
        let end = book.ends[rep as usize] as usize;
        let start = if rep == 0 {
            0
        } else {
            book.ends[rep as usize - 1] as usize
        };
        table.add(&book.pool[start..end]);
    }
    for id in packages
        .iter_mut()
        .chain(&mut exports)
        .chain(rows.chunks_exact_mut(3).flat_map(|row| &mut row[..2]))
        .chain(requests.iter_mut().step_by(2))
    {
        if *id != u32::MAX {
            *id = ids[*id as usize];
        }
    }
    let mut names = vec![0; capacity];
    let mut handles = vec![0; requests.len()];
    let mut metadata = vec![0; 2 * called.len()];
    let size = cl_ffi::ffi::cl_components_file_names(
        1,
        &table.pool,
        &table.ends,
        &packages,
        &exports,
        &rows,
        &requests,
        &mut metadata,
        &mut handles,
        &mut names,
    )
    .unwrap();
    assert_ne!(size, u32::MAX);
    names.truncate(size as usize);
    let mut start = 0;
    defs.into_keys()
        .zip(handles.chunks_exact(2))
        .map(|(key, row)| {
            let end = row[1] as usize;
            let name = String::from_utf8(names[start..end].to_owned()).unwrap();
            start = end;
            (key, (row[0], name))
        })
        .collect()
}
