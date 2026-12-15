use super::*;
use crate::diagnostics_rows::{Tree, call, read};

pub(super) fn selected(items: Vec<LowerError>, op: u32) -> Vec<LowerError> {
    let mut t = Tree::new();
    t.diagnostics(&items);
    call(op, &t.pack())
        .chunks_exact(4)
        .map(|id| items[read(id)].clone())
        .collect()
}

pub(super) fn run(
    op: u32,
    cx: &crate::cx::LowerCx,
    checked: &Checked<'_>,
    lowered: &TextStyles,
    mut out: Vec<LowerError>,
) -> Vec<LowerError> {
    let root = &checked.expanded.root;
    let file = checked.file;
    let view = &root.view;
    let styles = &file.styles;
    let mut controlled = None;
    let mut platform = vec![];
    let mut t = Tree::new();
    t.view(view);
    let commands = call(op, &t.pack());
    assert_eq!(commands.len() % 12, 0);
    for cmd in commands.chunks_exact(12) {
        let code = read(cmd);
        let i = read(&cmd[4..]);
        let flags = read(&cmd[8..]);
        let fresh = flags & 1 != 0;
        if i != 0 {
            let node = t.nodes[i].unwrap();
            let Node::Element {
                tag,
                attrs,
                children,
                positional,
                ..
            } = node
            else {
                unreachable!()
            };
            let span = node.span();
            match code {
                5 => out.extend(crate::symbols::image_source(
                    cx,
                    &positional[0],
                    &mut platform,
                )),
                6 => out.extend(roles::button(tag, children)),
                7 => out.extend(roles::dialog_role(tag, attrs, span)),
                8 => out.extend(roles::level_without_heading(tag, attrs)),
                9 => out.extend(roles::keys(
                    attrs,
                    children,
                    span,
                    controlled.as_ref().unwrap(),
                )),
                10 => line_height::multiplier(attrs, &mut out),
                11 => miswiring::swipe(attrs, children, fresh, &mut out),
                12 => miswiring::image_source(positional.first(), fresh, &mut out),
                13 => miswiring::navigation_keys(
                    attrs,
                    children,
                    file.routes.as_ref().map(|r| r.span),
                    fresh,
                    &mut out,
                ),
                14 => miswiring::navigation_split(
                    tag,
                    attrs,
                    flags & 2 != 0,
                    flags & 4 != 0,
                    fresh,
                    &mut out,
                ),
                15 => header_bar::route_header(children, &[], &mut out),
                16 => nested_header::nested_header(children, &mut out),
                17 => {
                    let Expr::Str(name, _) = t.exprs[flags].unwrap() else {
                        unreachable!()
                    };
                    let message = String::from_utf8(call(19, name.as_bytes())).unwrap();
                    out.push(LowerError {
                        id: "lower-back-twice",
                        span,
                        message,
                    });
                }
                18 => fixed_beside::fixed_beside((tag, attrs), children, &mut out),
                19 => tabs::single_tab(node, &mut out),
                20 => tabs::search_tab(node, &mut out),
                _ => unreachable!(),
            }
            continue;
        }
        match code {
            1 => controlled = Some(roles::controlled(checked)),
            2 => routeless_header::check(checked, &mut out),
            3 => crate::menu_rows::notes(view, &mut out),
            4 => crate::symbols::tints(view, file, lowered, &mut out),
            21 => {
                for s in styles {
                    line_height::multiplier(&s.attrs, &mut out)
                }
            }
            22 => out.extend(screens::screen_by_state(checked)),
            23 => out.extend(root_replace::router(checked)),
            24 => out.extend(counts::count_plural(checked)),
            25 => out.extend(rows::row_lookup(checked)),
            26 => out.extend(crate::swipe_rows::unplaced(view, styles)),
            27 => out.extend(parts::round_button_label(checked)),
            28 => out.extend(parts::empty_state_in_list(checked)),
            29 => out.extend(parts::summary_card_in_list(checked)),
            30 => states::dead(view, &mut out),
            31 => warn_rows::clock(root, file, &mut out),
            32 => sounds::undeclared(checked, &mut out),
            33 => geometry::unnamed(checked, &mut out),
            34 => navigation_back::unnamed(checked, &mut out),
            35 => transform::owners(checked, &mut out),
            36 => transform_drag::check(view, styles, &mut out),
            37 => launch::launch_identity(root, &file.fns, &mut out),
            38 => launch::keep_gated_by_pending(root, &mut out),
            39 => width::width_padding(view, styles, &mut out),
            40 => scroll_bound::scroll_grows(view, styles, &mut out),
            41 => container::flex_on_block(view, styles, &mut out),
            42 => width::text_px_width(view, styles, lowered, &mut out),
            43 => svg::use_foreign_object(view, &mut out),
            44 => out.extend(
                contract_analyze::warnings(checked)
                    .into_iter()
                    .map(|e| LowerError {
                        id: e.id,
                        message: e.message,
                        span: e.span,
                    }),
            ),
            45 => {
                if let Some(source) = &file.design {
                    if let Ok(design) = exact_forma::parse(&source.text) {
                        out.extend(crate::anatomy::unknown_params(
                            &design,
                            &crate::params::tokens(file),
                            file,
                            source.source_id,
                        ));
                    }
                }
            }
            46 => out = selected(out, 22),
            47 => out.append(&mut platform),
            48 => crate::control_roles::unreachable(cx, view, styles, &mut out),
            49 => crate::style_hosts::undrawn(cx, view, styles, &mut out),
            50 => warn_rows::scheme(
                root,
                styles,
                &file.fns,
                crate::theme::theme_decl(file).as_ref(),
                &crate::theme::one_scheme_tokens(file),
                file.theme.is_none(),
                &mut out,
            ),
            51 => out = selected(crate::theme::shown_errors(cx, out), 23),
            _ => unreachable!(),
        }
    }
    out
}
pub(super) fn refusal(view: &[Node]) -> Vec<LowerError> {
    let mut t = Tree::new();
    t.view(view);
    match read(&call(24, &t.pack())) {
        52 => names::refusals(view),
        _ => unreachable!(),
    }
}

pub(super) fn lookup(attrs: &[Attr], name: &str) -> (usize, bool) {
    let mut t = Tree::new();
    t.rows[0][4] = crate::diagnostics_rows::word(name.len());
    t.text.extend(name.as_bytes());
    t.warning_attrs(attrs);
    let bytes = call(17, &t.pack());
    (read(&bytes), read(&bytes[4..]) == 1)
}
pub(super) fn literal<'a>(attrs: &'a [Attr], name: &str) -> Option<&'a str> {
    let mut t = Tree::new();
    t.rows[0][4] = crate::diagnostics_rows::word(name.len());
    t.text.extend(name.as_bytes());
    t.warning_attrs(attrs);
    let bytes = call(17, &t.pack());
    if read(&bytes[4..]) == 0 {
        return None;
    }
    match &t.attrs[read(&bytes)].unwrap().value {
        Expr::Str(s, _) => Some(s),
        _ => unreachable!(),
    }
}
pub(super) fn skip(view: &[Node]) -> usize {
    let mut t = Tree::new();
    t.view(view);
    read(&call(18, &t.pack()))
}
