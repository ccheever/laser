/// Whether this name belongs to an app module.
pub fn is_module_tag(name: &str) -> bool {
    cl_ffi::cl_is_module_tag(name.as_bytes()).unwrap()
}
use crate::{err, projection::*, tags::Tag, LowerError, Lowerer};
use cl_ffi::*;
use contract_syntax::{Attr, Expr, File, Node, Span};
use contract_types::{Scope, Ty};
use exact_kernel_style::{NodeType, PropId, StyleId};
use exact_plan::{asm::Asm, BindingsRow};

pub(crate) fn tag(name: &str) -> Option<Tag> {
    let mut b = [0; 12];
    let len = cl_native_tag(name.as_bytes(), &mut b).unwrap();
    if len == 0 {
        return None;
    }
    assert_eq!(&b, b"\x09\xff\xff\x01\x00\x1f\x05block");
    Some(Tag {
        node_type: NodeType::NativeView,
        fixed_styles: &[(StyleId::Display, "block")],
        fixed_props: &[],
        positional: None,
    })
}

pub(crate) fn leftover(tag: &str, a: &Attr) -> bool {
    cl_native_leftover(tag.as_bytes(), a.name.as_bytes()).unwrap()
}
pub(crate) fn declared(cx: &crate::cx::LowerCx, tag: &str, a: &Attr) -> bool {
    let (data, rows) = views(cx);
    cl_native_declared(&data, &rows, tag.as_bytes(), a.name.as_bytes()).unwrap()
}
pub(crate) fn split_declared(
    cx: &crate::cx::LowerCx,
    tag: &str,
    attrs: &[Attr],
) -> Option<(Vec<Attr>, Vec<Attr>)> {
    let (mut data, rows) = views(cx);
    let mut input = vec![];
    for a in attrs {
        input.extend([
            add(&mut data, a.name.as_bytes()),
            matches!(a.value, Expr::Str(..)) as u32,
        ]);
    }
    let mut dst = vec![0; attrs.len() + 1];
    let n = cl_native_split_declared(&data, &rows, tag.as_bytes(), &input, &mut dst).unwrap();
    if n == 0 {
        return None;
    }
    let mount = dst.pop().unwrap();
    let (p, r) = dst.split_at(n as usize - 1);
    let copy = |&i: &u32| attrs[i as usize].clone();
    let mut props: Vec<_> = p.iter().map(copy).collect();
    if mount != u32::MAX {
        props.push(Attr {
            name: "@exact:id".into(),
            ..copy(&mount)
        });
    }
    Some((props, r.iter().rev().map(copy).collect()))
}

pub(crate) fn refused(cx: &crate::cx::LowerCx, tag: &str, a: &Attr) -> Option<LowerError> {
    let (data, rows) = views(cx);
    let mut dst = vec![0; tag.len() + a.name.len() + 512];
    let len = cl_native_refused(&data, &rows, tag.as_bytes(), a.name.as_bytes(), &mut dst).unwrap();
    (len != 0).then(|| LowerError {
        id: "lower-native-attr",
        message: String::from_utf8(dst[..len as usize].to_vec()).unwrap(),
        span: a.span,
    })
}

pub(crate) fn name_the_fix(n: &Node, mut e: LowerError) -> LowerError {
    let Node::Element { tag, attrs, .. } = n else {
        return e;
    };
    let attrs: Vec<_> = attrs.iter().map(|a| u32::from(a.span == e.span)).collect();
    let mut buf = vec![0; 256 + tag.len()];
    let len = cl_native_name_the_fix(tag.as_bytes(), e.id.as_bytes(), 1, &attrs, &mut buf).unwrap();
    e.message
        .push_str(std::str::from_utf8(&buf[..len as usize]).unwrap());
    e
}

fn read_tags<'a>(nodes: impl Iterator<Item = &'a Node>, file: bool) -> Vec<(String, Span)> {
    let all: Vec<_> = nodes.collect();
    let mut data = vec![];
    let ids = tags(&mut data, all.iter().copied());
    let mut dst = vec![0; ids.len()];
    let f = if file {
        cl_module_tags
    } else {
        cl_module_tags_in
    };
    let n = f(&data, &ids, &mut dst).unwrap();
    dst[..n as usize]
        .iter()
        .map(|&i| match all[i as usize] {
            Node::Element { tag, span, .. } => (tag.clone(), *span),
            _ => unreachable!(),
        })
        .collect()
}
/// Module occurrences in view order.
pub fn module_tags(file: &File) -> Vec<(String, Span)> {
    read_tags(
        file.components.iter().flat_map(|c| Node::walk(&c.view)),
        true,
    )
}
pub(crate) fn module_tags_in(nodes: &[Node]) -> Vec<(String, Span)> {
    read_tags(Node::walk(nodes), false)
}

/// Whether the job needs token retention.
pub fn names_tokens_outside_views(file: &File, root: &contract_types::ComponentTypes) -> bool {
    let mut data = vec![];
    let designs: Vec<_> = file
        .design
        .iter()
        .chain(&file.package_designs)
        .map(|d| d.bindable as u8)
        .collect();
    let sources: Vec<_> = root
        .sources
        .keys()
        .map(|s| add(&mut data, s.as_bytes()))
        .collect();
    let ids = tags(
        &mut data,
        file.components.iter().flat_map(|c| Node::walk(&c.view)),
    );
    cl_names_tokens_outside_views(&data, &designs, &sources, &ids).unwrap()
}

pub(crate) fn check_command(
    plan: &exact_plan::Plan,
    view: &[Node],
    name: &str,
    args: &[Expr],
    span: Span,
) -> Result<(), LowerError> {
    let sub = plan.module_named(name).map(|m| plan.str(m.substitute));
    let json = sub.unwrap_or_default().as_bytes();
    let mut data = vec![];
    let (call, fields, nodes, attrs) = command(&mut data, view, args);
    let mut dst = vec![0; 256 + json.len() + data.len()];
    let n = cl_native_check_command(
        &data,
        json,
        &fields,
        &nodes,
        &attrs,
        sub.is_some(),
        call,
        &mut vec![0; json.len()],
        &mut vec![0; json.len()],
        &mut dst,
    )
    .unwrap();
    if n == 0 {
        Ok(())
    } else {
        err(
            "contract-view-command",
            String::from_utf8(dst[..n as usize].to_vec()).unwrap(),
            span,
        )
    }
}

fn binding_error(code: u32, tag: &str, key: &str, decl: &str, ty: &str, span: Span) -> LowerError {
    let mut dst = vec![0; 256 + tag.len() + key.len() + decl.len() + ty.len()];
    let n = cl_native_binding_error(
        code,
        tag.as_bytes(),
        key.as_bytes(),
        decl.as_bytes(),
        ty.as_bytes(),
        &mut dst,
    )
    .unwrap();
    let id = match code {
        10 => "lower-native-attr",
        3 => "lower-native-prop",
        _ => "contract-view-prop",
    };
    LowerError {
        id,
        message: String::from_utf8(dst[..n as usize].to_vec()).unwrap(),
        span,
    }
}

impl Lowerer<'_> {
    pub(crate) fn native_bindings(
        &mut self,
        tag: &str,
        leftovers: &[&Attr],
        scope: &Scope,
        locals: u16,
        bindings: &mut Vec<BindingsRow>,
        handlers: &mut Vec<(
            exact_plan::EventKind,
            exact_plan::ActionsId,
            Vec<exact_plan::Code>,
        )>,
    ) -> Result<(), LowerError> {
        use crate::native_typed::wire::ty_bytes;
        use serde_json::Value;
        let module = self.b.constant(&exact_plan::Value::str(tag));
        bindings.push(crate::prop_row(
            PropId::NativeViewModuleName,
            module,
            crate::IMPLIED,
        ));
        let view = crate::native_typed::declared(&self.cx, tag).unwrap_or_default();
        let (mut data, rows) = views(&self.cx);
        let at = leftovers.first().map_or_else(Span::default, |a| a.span);
        let mut attrs = vec![];
        for a in leftovers {
            attrs.extend([add(&mut data, a.name.as_bytes()), a.written as u32]);
        }
        let mut defaults = vec![];
        for (k, v) in &view.defaults {
            let (kind, value) = match v {
                Value::Null => (0, Expr::None(at)),
                Value::String(s) => (1, Expr::Str(s.clone(), at)),
                Value::Number(n) => (2, Expr::Number(n.as_f64().unwrap(), at)),
                Value::Bool(b) => (3, Expr::Bool(*b, at)),
                Value::Array(_) => (4, Expr::None(at)),
                Value::Object(_) => (5, Expr::None(at)),
            };
            attrs.extend([add(&mut data, k.as_bytes()), kind]);
            defaults.push(Attr {
                name: k.clone(),
                value,
                span: at,
                written: false,
            });
        }
        let req: Vec<_> = view
            .required
            .iter()
            .map(|s| add(&mut data, s.as_bytes()))
            .collect();
        let mut dst = vec![0; attrs.len() / 2 + 4];
        let status = cl_native_bindings(
            &data,
            &rows,
            tag.as_bytes(),
            &attrs,
            leftovers.len().try_into().unwrap(),
            &req,
            &mut dst,
        )
        .unwrap();
        let all: Vec<_> = leftovers.iter().copied().chain(&defaults).collect();
        let first = 4 + dst[0] as usize;
        for &idx in &dst[4..first] {
            let a = all[idx as usize];
            self.view_event(tag, &view.events[&a.name], a, handlers)?;
        }
        if status != 0 {
            let idx = dst[3] as usize;
            let (k, span) = if status == 11 {
                (&view.required[idx], at)
            } else {
                (&all[idx].name, all[idx].span)
            };
            return Err(binding_error(status, tag, k, "", "", span));
        }
        let mut asm = Asm::new();
        let mut depth = locals;
        let mut span = Span::default();
        for &idx in &dst[first..first + dst[1] as usize] {
            let a = all[idx as usize];
            span = a.span;
            let ty =
                contract_types::infer(&a.value, scope, &self.types.shapes).unwrap_or(Ty::Unknown);
            let literal = match &a.value {
                Expr::Str(s, _) => Some(s.as_str()),
                _ => None,
            };
            let decl = view.props.get(&a.name);
            let d = decl.map(String::as_str).unwrap_or_default();
            let step = cl_native_prop_step(
                d.as_bytes(),
                &ty_bytes(&ty),
                literal.unwrap_or_default().as_bytes(),
                decl.is_some(),
                literal.is_some(),
                false,
                false,
            )
            .unwrap();
            if step == 1 {
                return Err(binding_error(step, tag, &a.name, d, &ty.to_string(), span));
            }
            let schema = if step == 2 {
                self.prop_schema(
                    match &ty {
                        Ty::Option(t) => t,
                        _ => &ty,
                    },
                    0,
                )
            } else {
                None
            };
            asm.str(self.b.str(&a.name));
            if let Some(s) = &schema {
                asm.str(self.b.str(&s.to_string()));
                asm.list(2);
            }
            let t = crate::expr::compile(self, &mut asm, &a.value, scope, &mut depth)?;
            let result = cl_native_prop_step(
                &[],
                &ty_bytes(&t),
                &[],
                false,
                false,
                true,
                schema.is_some(),
            )
            .unwrap();
            if result != 0 {
                return Err(binding_error(result, tag, &a.name, "", "", span));
            }
        }
        asm.native_props(crate::expr::members(dst[1] as usize, span)?);
        bindings.push(crate::prop_row(
            PropId::NativeViewProps,
            self.b.code(asm),
            dst[2] != 0,
        ));
        Ok(())
    }
}
