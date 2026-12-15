use crate::{cx::LowerCx, LowerError, Lowerer};
use cl_ffi::*;
use contract_syntax::{Attr, Expr};
use contract_types::Ty;
use exact_plan::{ActionsId, Code, EventKind};
use serde_json::Value as Json;
use std::collections::{BTreeMap, BTreeSet};
#[path = "schema.rs"]
mod schema;
#[path = "ty.rs"]
pub(crate) mod wire;
use crate::projection::*;

// DECLARATION

pub(crate) fn declared(cx: &LowerCx, tag: &str) -> Option<DeclaredView> {
    let (data, rows) = views(cx);
    let id = cl_native_typed_declared(&data, &rows, tag.as_bytes()).unwrap();
    cx.declared_views.values().nth(id as usize).cloned()
}

pub(crate) fn declarations(cx: &LowerCx) -> BTreeMap<String, DeclaredView> {
    let (_, rows) = views(cx);
    let mut ids = vec![0; rows.len()];
    let n = cl_native_typed_declarations(&rows, &mut ids).unwrap();
    let entries: Vec<_> = cx.declared_views.iter().collect();
    ids[..n as usize * 6]
        .chunks_exact(6)
        .map(|row| {
            let (tag, v) = entries[row[3] as usize];
            (tag.clone(), v.clone())
        })
        .collect()
}

pub(crate) fn used_extensions(cx: &LowerCx, nodes: &[contract_syntax::Node]) -> BTreeSet<String> {
    let (mut data, rows) = views(cx);
    let tags = tags(&mut data, contract_syntax::Node::walk(nodes));
    let mut dst = vec![0; tags.len()];
    let n = cl_native_typed_used_extensions(&data, &rows, &tags, &mut dst).unwrap();
    dst[..n as usize]
        .iter()
        .map(|&id| text(&data, id).to_owned())
        .collect()
}

pub(crate) fn declares_prop(cx: &LowerCx, tag: &str, name: &str) -> bool {
    let (data, rows) = views(cx);
    cl_native_typed_declares_prop(&data, &rows, tag.as_bytes(), name.as_bytes()).unwrap()
}
pub(crate) fn names_case(decl: &str, value: &str) -> bool {
    cl_native_typed_names_case(decl.as_bytes(), value.as_bytes()).unwrap()
}
pub(crate) fn fits(decl: &str, ty: &Ty) -> bool {
    cl_native_typed_fits(decl.as_bytes(), &wire::ty_bytes(ty)).unwrap()
}
pub(crate) fn receives(ty: &Ty, decl: &str) -> bool {
    cl_native_typed_receives(&wire::ty_bytes(ty), decl.as_bytes()).unwrap()
}

impl Lowerer<'_> {
    pub(crate) fn prop_schema(&self, ty: &Ty, depth: u32) -> Option<String> {
        let s = schema::Schema::from(ty, &self.types.shapes);
        let mut buf = vec![0; 256];
        loop {
            let n = cl_native_typed_prop_schema(&s.data, &s.nodes, depth, &mut buf).unwrap();
            match n {
                u32::MAX => buf.resize(buf.len() * 2, 0),
                0 => return None,
                _ => return Some(String::from_utf8(buf[..n as usize].to_vec()).unwrap()),
            }
        }
    }

    pub(crate) fn view_event(
        &mut self,
        tag: &str,
        args: &[String],
        a: &Attr,
        handlers: &mut Vec<(EventKind, ActionsId, Vec<Code>)>,
    ) -> Result<(), LowerError> {
        let mut data = vec![];
        let mut names = vec![];
        for (name, &i) in &self.action_names {
            names.extend([add(&mut data, name.as_bytes()), i.try_into().unwrap()]);
        }
        let ident = if let Expr::Ident(n, _) = &a.value {
            Some(n.as_str())
        } else {
            None
        };
        let name = ident.unwrap_or_default();
        let resolved =
            cl_native_typed_action(&data, name.as_bytes(), &names, ident.is_some()).unwrap();
        let action = (resolved >> 32) as u32;
        let idx = (action == 2).then_some(resolved as u32 as usize);
        let args: Vec<_> = args.iter().map(|d| add(&mut data, d.as_bytes())).collect();
        let mut params = vec![];
        if let Some(i) = idx {
            for t in &self.types.components[0].actions[i] {
                params.push(add(&mut data, &wire::ty_bytes(t)));
                params.push(add(&mut data, t.to_string().as_bytes()));
            }
        }
        let mut dst = vec![0; 256 + data.len() + name.len() + tag.len() + a.name.len() * 2];
        let result = cl_native_typed_view_event(
            &data,
            &args,
            &params,
            tag.as_bytes(),
            a.name.as_bytes(),
            name.as_bytes(),
            action,
            &mut dst,
        )
        .unwrap();
        let message = String::from_utf8(dst[..result as u32 as usize].to_vec()).unwrap();
        let id = match result >> 32 {
            0 => {
                let marker = self.b.constant(&exact_plan::Value::str(&message));
                handlers.push((EventKind::Message, self.actions[idx.unwrap()], vec![marker]));
                return Ok(());
            }
            1 => "lower-handler",
            2 => "lower-unknown-action",
            3 => "lower-handler-arity",
            4 => "lower-handler-type",
            _ => unreachable!(),
        };
        Err(LowerError {
            id,
            message,
            span: a.span,
        })
    }
}
