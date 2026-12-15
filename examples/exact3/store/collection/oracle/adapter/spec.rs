fn emit_spec(
    collections: &[Collection<'_>],
    sources: &[exact_collection_api::Source<'_>],
    mut emit: impl FnMut(u32),
) {
    fn emit_all(f: &mut impl FnMut(u32), v: impl IntoIterator<Item = u32>) {
        v.into_iter().for_each(f)
    }
    emit(u32::try_from(collections.len()).expect("collection ABI range"));
    for c in collections {
        emit_all(
            &mut emit,
            [
                c.id,
                c.holding as u32,
                c.shape,
                c.version,
                u32::try_from(c.prefix_len).expect("collection ABI range"),
                u32::try_from(c.fields.len()).expect("collection ABI range"),
            ],
        );
        for field in c.fields {
            emit_all(
                &mut emit,
                [
                    field.number,
                    field.scalar as u32 + 1,
                    field.nullable.into(),
                    field.apart.is_some().into(),
                ],
            );
        }
        emit(u32::try_from(c.primary.len()).expect("collection ABI range"));
        c.primary.iter().copied().for_each(&mut emit);
        emit(u32::try_from(c.order.len()).expect("collection ABI range"));
        for item in c.order {
            emit_all(&mut emit, [item.field, item.descending.into()]);
        }
    }
    emit(u32::try_from(sources.len()).expect("collection ABI range"));
    for source in sources {
        emit_all(&mut emit, [source.id, u32::try_from(source.collections.len()).expect("collection ABI range")]);
        source.collections.iter().copied().for_each(&mut emit);
    }
}
pub(crate) fn catalog(
    collections: &[Collection<'_>],
    sources: &[exact_collection_api::Source<'_>],
) -> Vec<u32> {
    let mut spec = Vec::with_capacity(16);
    emit_spec(collections, sources, |x| spec.push(x));
    spec
}
fn spec(c: &Collection<'_>) -> Vec<u32> {
    catalog(std::slice::from_ref(c), &[])
}
