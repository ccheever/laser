fn emit_spec(
    collections: &[Collection<'_>],
    sources: &[exact_collection_api::Source<'_>],
    mut emit: impl FnMut(u32),
) {
    fn emit_all(f: &mut impl FnMut(u32), v: impl IntoIterator<Item = u32>) {
        v.into_iter().for_each(f)
    }
    emit(collections.len() as u32);
    for c in collections {
        emit_all(
            &mut emit,
            [
                c.id,
                c.holding as u32,
                c.shape,
                c.version,
                c.prefix_len as u32,
                c.fields.len() as u32,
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
        emit(c.primary.len() as u32);
        c.primary.iter().copied().for_each(&mut emit);
        emit(c.order.len() as u32);
        for item in c.order {
            emit_all(&mut emit, [item.field, item.descending.into()]);
        }
    }
    emit(sources.len() as u32);
    for source in sources {
        emit_all(&mut emit, [source.id, source.collections.len() as u32]);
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
