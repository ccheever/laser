"""Compile private Rust predicates unedited alongside the public harness."""
def stage(tree, work, here):
    path = tree/'contract/lower/src'
    a = (path/'anatomy.rs').read_text()
    lib = (path/'anatomy/library.rs').read_text()
    controls = (path/'controls.rs').read_text()
    slot = (path/'anatomy/slot.rs').read_text()
    def item(text, name):
        pos = text.index(name)
        return text[pos:text.index('\n}',pos)+2]+'\n'
    def array(text,name):
        pos=text.index(name)
        return text[pos:text.index('];',pos)+2]+'\n'
    projection=package_filter(a)
    (work/'platform.rs').write_text((path/'anatomy/platform.rs').read_text()+'\n'+(here/'viewport_cases.rs').read_text())
    (work/'private.rs').write_text(
        'use exact_kernel_style::StyleId;\n'
        'use contract_syntax::{Attr,Component,Expr,Node,Span};\n'
        'use contract_lower::LowerError;\nmod platform;\npub fn viewport_cases() { platform::viewport_cases() }\n'
        'mod controls {use exact_kernel_style::StyleId;\n'
        +array(controls,'const NATIVE_ROWS:')+item(controls,'pub(crate) fn native_row(')+'}\n'
        +'use contract_lower::params; use contract_syntax::File;\n'
        +item(a,'pub(crate) fn param_lines(')+item(a,'pub(crate) fn unknown_params(')
        +projection+(here/'adapter/membership.rs').read_text()+(here/'membership.rs').read_text()
        +(here/'parameter.rs').read_text()
        +item(a,'fn holds(')+item(a,'fn control_rows(')+item(a,'fn word(')
        +(here/'adapter/input.rs').read_text()
        +item((path/'theme.rs').read_text(),'pub(crate) fn leaves<').replace('leaves(', 'reference_leaves(').replace('fn leaves<','fn reference_leaves<')
        +(here/'visits.rs').read_text()
        +(here/'adapter/view.rs').read_text()
        +lib[lib.index("type Labels<"):lib.index("/// What the button rules")]
        +item(a,'fn element(')+item(a,'fn element_spans(')
        +item((path/'anatomy/platform.rs').read_text(),'fn uses(')
        +(here/'view_cases.rs').read_text()
        +item(a,'fn reads(')+item(a,'fn holds_children(')+item(lib,'fn knob(')
        +"const UNKNOWN: char = '\\0';\n"
        +item(lib,'fn written(')+item(lib,'fn glues(')+item(lib,'fn part_glues(')
        +item(lib,'fn unquoted(')+item(lib,'fn word_spans(')
        +'mod policy {use super::{Attr,Expr,Span,Component,File,Node,LowerError,StyleId,holds,control_rows};\n'
        +'use contract_lower::tags; use contract_syntax::anatomy::{PartDecl,Mark};\n'
        +item(a,'fn native(')+item(a,'fn appearance<')+item(a,'fn element(')
        +item(a,'pub(crate) fn surviving<')+item(a,'fn classes(')
        +item(a,'pub(crate) fn rows_of(')+item(a,'fn rows(')
        +'use super::word; use contract_syntax::anatomy::Anatomy; use contract_lower::anatomy::GROUPS;\n'
        +item(a,'pub(crate) fn check(')+item(a,'fn names(parts:')+(here/'declarations.rs').read_text()
        +(here/'classes.rs').read_text().replace('mod slot_vectors {','mod slot_vectors {\n'+(here/'adapter/styles.rs').read_text())
        +'pub fn class_cases() {slot_vectors::cases()}\n'
        +'use super::AnatomyView; pub mod hosts { use super::*; use crate::placement;\n'
        +slot[slot.index('const ROWS:'):slot.index('/// The `display` values')]
        +slot[slot.index('fn is_svg('):slot.index('/// Each refusal of `c`')]
        +(here/'adapter/host_input.rs').read_text()+(here/'hosts.rs').read_text()+'}\n'
        +(here/'policy.rs').read_text()+'}\n'
        +'mod theme {pub(crate) use super::reference_leaves as leaves; pub mod scan {\n'
        +item((path/'theme/scan.rs').read_text(),'pub(crate) fn words(')
        +'} pub mod packages {\n'
        +next(row for row in (path/'theme/packages.rs').read_text().splitlines()
              if row.startswith('pub(crate) const LINE:'))+'}}\n'
        +item(slot,'fn line(')+(here/'location.rs').read_text()
        +item(slot,'fn placement<')
        +'#[derive(Debug,Clone,Default)]\n'+item(slot,'pub struct SlotChain {')
        +'#[derive(Debug,Clone,Default)]\n'+item(slot,'pub struct SlotChains {')
        +item(slot,'impl SlotChains {')+(here/'ir.rs').read_text()
        +array(lib,'const ROLES:')+item(lib,'fn text<')+item(lib,'fn has(')
        +item(lib,'pub(crate) struct Controls {')+item(lib,'fn check_control(')
        +(here/'private.rs').read_text()+(here/'reads.rs').read_text()
        +(here/'provider.rs').read_text()+(here/'written.rs').read_text()+(here/'literal.rs').read_text()+(here/'rounds.rs').read_text())
    (work/'vectors.rs').write_text((here/'vectors.rs').read_text())
    (work/'denied.rs').write_bytes((here/'denied.rs').read_bytes())
    (work/'snapshot.rs').write_bytes((here/'snapshot.rs').read_bytes())
    (work/'bench.rs').write_text((here/'bench.rs').read_text())


def package_filter(a):
    selection=a[a.index('pub(crate) fn platform('):]
    projection=("fn reference_packages(file: &File) -> Vec<(&Component, &str)> {\n"
                +selection[selection.index('    let components:'):selection.index('    platform::check(')]
                +"    components\n}\n")
    return projection
