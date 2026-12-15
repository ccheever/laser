use crate::dynamic;
use exact_core_plan::{Links, SourceLinks, StyleColumn, FULL_THEME, SOURCES};
use exact_plan::Plan;

pub(super) const DATA: SourceLinks = SOURCES
    .with_members()
    .with_pages()
    .with_viewport()
    .with_host_facts()
    .with_page();

pub fn development(plan: &Plan, column: StyleColumn, accounts: bool) -> Links {
    static ACCOUNT_SOURCES: SourceLinks = DATA.with_accounts();
    let base = dynamic(column);
    let routes: Vec<_> = plan.routes.iter().map(|r| u8::from(r.tab)).collect();
    let desc = crate::bridge::ffi::cl_development(base.property_mask, &routes, accounts).unwrap();
    let data = match desc >> 32 {
        95 => base.data,
        127 => Some(&ACCOUNT_SOURCES),
        _ => panic!("unrecognized source or theme descriptor"),
    };
    Links {
        data,
        theme: Some(FULL_THEME),
        property_mask: desc as u32,
        ..base
    }
}
