use crate::{LowerError, Lowerer};
use contract_syntax::ResourcePages;
use contract_types::{Ref, Scope, Ty};
use exact_plan::{ResourcesId, bytecode::page_query_key};

impl Lowerer<'_> {
    pub(crate) fn lower_pages(
        &mut self,
        resource: ResourcesId,
        name: &str,
        pages: &ResourcePages,
        cursor: &Ty,
        scope: &Scope,
    ) -> Result<(), LowerError> {
        let binding = scope.lookup(name);
        let reference = match binding {
            Some((Ref::Resource(_), _)) => 2,
            _ => u32::MAX,
        };
        let item = match binding {
            Some((_, Ty::BoundedList(page, _))) => Some(page),
            _ => None,
        };
        let ty = if item.is_some() { 9 } else { u32::MAX };
        let (mut next, mut asm, mut key, mut id) = (None, None, None, None);
        let mut row = [0; 2];
        let mut ok = false;
        for stage in 0.. {
            let op = cl_ffi::cl_lower_pages(
                resource.0,
                reference,
                ty,
                pages.max_pages,
                stage,
                ok,
                &mut row,
            )
            .unwrap();
            crate::pack::reached("pages");
            match op {
                1 => {
                    next = Some(self.expr_code(
                        &pages.next,
                        &scope.page_next(pages, item.unwrap(), cursor),
                        0,
                    )?)
                }
                2 => {
                    asm = page_query_key(self.b.plan(), resource, next.unwrap()).ok();
                    ok = asm.is_some();
                }
                3 => key = Some(self.b.code(asm.take().unwrap())),
                4 => id = Some(self.ty_id(cursor)?),
                5 => {
                    self.b.resource_pages(
                        ResourcesId(row[0]),
                        id.unwrap(),
                        key.unwrap(),
                        next.unwrap(),
                        row[1],
                    );
                    return Ok(());
                }
                6 | 7 => {
                    let mut msg = [0; 256];
                    let n = cl_ffi::cl_sources_page_message(op, &mut msg).unwrap();
                    return crate::err(
                        if op == 6 {
                            "lower-pages-type"
                        } else {
                            "lower-pages-input"
                        },
                        std::str::from_utf8(&msg[..n as usize]).unwrap(),
                        pages.span,
                    );
                }
                _ => unreachable!(),
            }
        }
        unreachable!()
    }
}
