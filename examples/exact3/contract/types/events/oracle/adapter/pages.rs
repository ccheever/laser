use crate::{
    checks, err,
    ev::{ask, k, reference, tag},
    infer, Ref, Scope, Shapes, Ty, TypeError,
};
use contract_syntax::{Component, Expr, ResourcePages, Span};
use exact_plan::Opcode;
use std::sync::Arc;
impl Shapes {
    /// Validate a continuation token.
    pub fn page_cursor(&self, pages: &ResourcePages) -> Result<Ty, TypeError> {
        let t = self.resolve_value(&pages.cursor_ty, "a pagination cursor")?;
        let (code, msg) = ask(k::ct_ev_pages, &[4, tag(&t)], &pages.cursor, "", "", "");
        if code != 0 {
            return err("type-resource-pages-cursor", msg, pages.cursor_ty.span());
        }
        self.bounded(&Ty::Option(Box::new(t.clone())), pages.cursor_ty.span())?;
        Ok(t)
    }
}
pub(super) fn indices(c: &Component) -> Arc<[u32]> {
    let mut p = vec![0];
    p.extend(c.resources.iter().map(|r| r.pages.is_some() as u32));
    let mut dst = vec![0; c.resources.len() * 4];
    let n = k::ct_ev_pages(&p, b"", b"", b"", b"", &mut dst).unwrap() as usize;
    dst[..n]
        .chunks_exact(4)
        .map(|r| u32::from_le_bytes(r.try_into().unwrap()))
        .collect()
}
impl Scope {
    fn bindings(&self, mode: u32, pages: &ResourcePages, page: &Ty, cursor: &Ty) -> Scope {
        let mut scope = self.clone();
        let mut dst = [0; 6];
        let n = k::ct_ev_pages(
            &[mode, pages.prev.is_some() as u32],
            b"",
            b"",
            b"",
            b"",
            &mut dst,
        )
        .unwrap() as usize;
        scope.push(
            dst[..n]
                .chunks_exact(3)
                .map(|r| {
                    let name = match r[0] {
                        0 => &pages.cursor,
                        1 => &pages.page,
                        _ => pages.prev.as_ref().unwrap(),
                    };
                    let t = if r[2] == 1 {
                        Ty::Option(Box::new(cursor.clone()))
                    } else {
                        page.clone()
                    };
                    (name.clone(), Ref::Param(r[1] as u32), t)
                })
                .collect(),
        );
        scope
    }
    /// Scope in which a request can read its optional cursor.
    pub fn page_args(&self, pages: &ResourcePages, cursor: &Ty) -> Scope {
        self.bindings(1, pages, &Ty::Unknown, cursor)
    }
    /// Scope for a page and its previous cursor.
    pub fn page_next(&self, pages: &ResourcePages, page: &Ty, cursor: &Ty) -> Scope {
        self.bindings(2, pages, page, cursor)
    }
    pub(super) fn paginated_resource(&self, name: &str) -> bool {
        let (kind, i) = reference(self, name);
        let mut p = vec![3, kind, i];
        p.extend_from_slice(&self.paginated);
        ask(k::ct_ev_pages, &p, "", "", "", "").0 == 1
    }
}
pub(super) fn check_next(
    pages: &ResourcePages,
    page: &Ty,
    scope: &Scope,
    shapes: &Shapes,
) -> Result<(), TypeError> {
    let cursor = shapes.page_cursor(pages)?;
    let inner = scope.page_next(pages, page, &cursor);
    let have = infer(&pages.next, &inner, shapes)?;
    let want = Ty::Option(Box::new(cursor));
    let yes = checks::accepts_expr(&want, &pages.next, &have, &inner, shapes);
    let (code, message) = ask(
        k::ct_ev_pages,
        &[5, yes as u32],
        &have.to_string(),
        &want.to_string(),
        "",
        "",
    );
    if code == 0 {
        Ok(())
    } else {
        err("type-resource-pages-next", message, pages.next.span())
    }
}
pub(super) fn opcode(id: u32) -> Option<Opcode> {
    Some(match id {
        1 => Opcode::HasMoreResource,
        2 => Opcode::CappedResource,
        3 => Opcode::PendingMoreResource,
        4 => Opcode::FailedMoreResource,
        5 => Opcode::FailureMoreResource,
        _ => return None,
    })
}
/// Read the opcode assigned to a page status function.
pub fn page_status(name: &str) -> Option<Opcode> {
    opcode(ask(k::ct_ev_pages, &[6], name, "", "", "").0)
}
pub(super) fn check_status(
    op: Opcode,
    name: &str,
    args: &[Expr],
    span: Span,
    scope: &Scope,
) -> Result<Ty, TypeError> {
    let paginated = matches!(args,[Expr::Ident(n,_)] if scope.paginated_resource(n));
    let mode = if op == Opcode::FailureMoreResource {
        5
    } else {
        0
    };
    let (code, msg) = ask(
        k::ct_ev_pages,
        &[7, mode, args.len() as u32, paginated as u32],
        name,
        "",
        "",
        "",
    );
    match code {
        5 => Ok(Ty::Bool),
        6 => Ok(Ty::Option(Box::new(Ty::Record("Failure".into())))),
        3 | 4 => err(
            "type-resource-pages-status",
            msg,
            if code == 3 { span } else { args[0].span() },
        ),
        _ => unreachable!(),
    }
}
