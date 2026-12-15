fn literal_facts<'a>(
    c: &'a Component,
    types: &contract_types::ComponentTypes,
    file: &contract_syntax::File,
    family_tokens: &FamilyTokens<'_>,
    style_rows: &mut StyleRows<'a>,
    mut request: impl FnMut(u32, u32, u32) -> u32,
) -> bool {
    use crate::{
        tags::{self, AttrTarget},
        values,
    };
    use contract_types::Ty;
    use exact_kernel_style::StyleId;
    let props: BTreeMap<_, _> = c
        .props
        .iter()
        .zip(&types.props)
        .map(|(p, t)| (p.name.as_str(), t))
        .collect();
    let derives: BTreeMap<_, _> = c
        .derives
        .iter()
        .map(|d| (d.name.as_str(), &d.expr))
        .collect();
    let reads = |e: &Expr| e.walk().any(|n| matches!(n, Expr::Ident(..)));
    for node in Node::walk(&c.view) {
        let Node::Element {
            tag,
            positional,
            attrs,
            ..
        } = node
        else {
            continue;
        };
        if let Some(e) = positional.first() {
            let syntax = tags::tag(tag)
                .and_then(|t| t.positional)
                .map(|p| values::prop_syntax(tag, p));
            let mut flags = u32::from(reads(e));
            let mode = match syntax {
                None | Some(values::PropSyntax::Value) => 1,
                Some(values::PropSyntax::Symbol) => {
                    flags |= 8 + 256
                        * u32::from(crate::components_frames::is_non_literal_symbol_expr(
                            e, &props, &derives,
                        ));
                    2
                }
                _ => {
                    flags |= 8;
                    1
                }
            };
            if request(mode, flags, 0) == 1 {
                return true;
            }
        }
        for a in attrs {
            if matches!(
                a.value,
                Expr::Str(..) | Expr::Number(..) | Expr::Bool(..) | Expr::None(..)
            ) {
                continue;
            }
            let mut flags = u32::from(reads(&a.value));
            let name = if let Some((state, name)) = contract_syntax::state::state_of(&a.name) {
                flags |= 2 * u32::from(crate::states::literal_rows(state));
                name
            } else {
                &a.name
            };
            flags |= 2 * u32::from(tags::requires_authored_value(name));
            let target = tags::attr(name);
            let mut rows = None;
            let mut mode = 0;
            let results = || style_results(&a.value).any(reads);
            match target {
                Some(AttrTarget::Prop(prop) | AttrTarget::InvertedBoolProp(prop)) => {
                    mode = 3;
                    flags |= 4 * u32::from(results())
                        + 8 * u32::from(
                            values::prop_syntax(name, prop) != values::PropSyntax::Value,
                        );
                }
                Some(
                    ref t @ (AttrTarget::Styles(_) | AttrTarget::Flex | AttrTarget::Shorthand),
                ) => {
                    let syntax = values::style_syntax(t);
                    flags |= 4 * u32::from(results())
                        + 8 * u32::from(syntax != values::StyleSyntax::Value);
                    let read = style_prop_reads(&a.value, &derives);
                    if syntax == values::StyleSyntax::Sides {
                        flags |= 16
                            * u32::from(crate::components_frames::is_numeric_only_sides_expr(
                                &a.value, &props, &read,
                            ));
                    }
                    flags |= 32
                        * u32::from(
                            read.iter()
                                .filter_map(|n| props.get(n))
                                .any(|t| **t != Ty::Number),
                        );
                    mode = match t {
                        AttrTarget::Styles(ids) => {
                            rows = Some(*ids);
                            flags |= 64
                                * u32::from(
                                    !file.fonts.is_empty()
                                        && ids.iter().any(|id| {
                                            matches!(id, StyleId::FontWeight | StyleId::FontStyle)
                                        }),
                                );
                            4
                        }
                        AttrTarget::Shorthand => {
                            let ids = crate::shorthands::rows(name);
                            rows = Some(ids);
                            flags |= 128
                                * u32::from(
                                    matches!(a.value, Expr::Ternary(..))
                                        && values::scheme_colours(ids),
                                );
                            5
                        }
                        _ => 6,
                    };
                }
                _ => {}
            }
            let mut answer = request(mode, flags, 0);
            if answer == 2 {
                let family = bundled_family(file, family_tokens(), attrs);
                answer = request(mode, flags, 1 + u32::from(family));
            }
            match answer {
                0 => {}
                1 => return true,
                3 | 4 => {
                    style_rows.insert(a.span, (&c.name, rows.unwrap(), answer == 4));
                }
                _ => panic!("invalid literal projection"),
            }
        }
    }
    false
}
