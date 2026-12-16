"""Expose private, pure Rust functions to the reference binary without editing the pin."""
from pathlib import Path


def reference(rust,target,work):
    src=rust/"engine/core-plan/src"
    def section(module,start,end):
        text=(src/(module+".rs")).read_text()
        i=text.index(start)
        return text[i:text.index(end,i)]
    catalog,=set(f.read_text().split("pub const HEADING_LEVEL: ")[1].splitlines()[0].rstrip(";")
                 for f in (target/"release/build").glob("exact-core-plan/**/out/catalog.rs"))
    code='''use exact_core_plan::vocab;
use exact_plan::Value;
use exact_core::{CoreFault, style_ir::BodyFont};
mod catalog { pub const HEADING_LEVEL: '''+catalog+'''; }
mod original {
use super::*;
'''
    code+=section("field","fn format_number(","/// Each row uses")
    code+=section("computed","pub(crate) fn parse_css_number_open(","pub fn math_px(")
    code+=section("theme","pub(crate) fn font_family_stack(","/// Carried string column")
    code+=section("translate","pub(super) fn href(","/// A named value")
    code+=section("state/root_font","#[derive(Clone, Copy, PartialEq)]","pub(super) struct RootFont")
    other=code+Path("oracle/random.rs").read_text()+"\n}\n"
    other+=Path("oracle/oracle.rs").read_text().split("fn main()")[0]
    other+=Path("oracle/compare.rs").read_text().replace("use exact_plan::builder::PlanBuilder;","").replace("use exact_core_plan::{THEME, theme_fixed_literal};","use exact_core_plan::theme_fixed_literal;")
    (work/"compare.rs").write_text(other)
    code+=Path("oracle/extra.rs").read_text()+"\n}\n"
    code+=Path("oracle/oracle.rs").read_text()
    (work/"reference.rs").write_text(code)
