// Plan rows built directly, so repeated keys, invalid type indices and
// shapes the contract compiler refuses reach the same API.
use exact_plan::*;

pub fn text(p: &mut Plan, s: &str) -> StrId {
    let i = StrId(p.strings.len().try_into().unwrap());
    p.strings.push(s);
    i
}
pub fn ty(
    p: &mut Plan,
    kind: TypeKind,
    name: &str,
    elem: Option<TypesId>,
    fields: &[(&str, TypesId)],
) -> TypesId {
    let id = TypesId(p.types.len().try_into().unwrap());
    let start = p.fields.len().try_into().unwrap();
    for &(k, t) in fields {
        let name = text(p, k);
        p.fields.push(FieldsRow { name, ty: t });
    }
    let name = text(p, name);
    p.types.push(TypesRow {
        kind,
        elem,
        name,
        fields: FieldsRange {
            start,
            len: fields.len().try_into().unwrap(),
        },
    });
    id
}
pub fn plan(mode: &str, pointer: &str) -> Plan {
    let mut p = Plan::default();
    let empty = text(&mut p, "");
    let source = text(&mut p, "api");
    p.sources.push(SourcesRow {
        name: source,
        params: Default::default(),
        ty: TypesId(0),
    });
    let r = FetchesRow {
        source: SourcesId(0),
        method: text(&mut p, "POST"),
        url: text(&mut p, "https://example.com/"),
        origin: empty,
        params: Default::default(),
        headers: Default::default(),
        body: text(&mut p, mode),
        document: text(&mut p, "{ a }"),
        pointer: text(&mut p, pointer),
    };
    p.fetches.push(r);
    p
}
pub fn param(p: &mut Plan, k: &str, t: TypesId) {
    let name = text(p, k);
    p.fetch_parts.push(FetchPartsRow { name, value: name });
    p.source_params.push(SourceParamsRow { ty: t });
    p.fetches[0].params.len += 1;
    p.sources[0].params.len += 1;
}
