//! Project authored binders onto the K write-result checker.
use super::{bind_input, Collections, TypeError};
use crate::co::{ask, k};
use contract_syntax::Component;
impl Collections {
    pub(super) fn check_bindings(&self, component: &Component) -> Result<(), TypeError> {
        let loan = bind_input::Loan::new(component, self);
        let (site, message) = ask(k::ct_collections_binding, &loan.p, &loan.pool, "", "", "");
        if site == 0 {
            return Ok(());
        }
        Err(TypeError {
            id: "type-write-result-name",
            message,
            span: loan.sites[site as usize - 1],
        })
    }
}
