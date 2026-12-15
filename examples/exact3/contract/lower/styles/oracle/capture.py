"""Run the pinned private helpers in a probe linked to contract-lower."""
from pathlib import Path
import os
import re
import shutil
import subprocess

here = Path(__file__).resolve().parent
tree = Path(os.environ['RUST_TREE']).resolve()
target = Path(os.environ['CARGO_TARGET_DIR']).resolve()
rust = tree/'contract/lower/src'


def section(path, first, stop):
    source = (rust/(path+'.rs')).read_text()
    start = source.index(first)
    return source[start:source.index(stop,start)]


def prepare(work):
    for name in ['atoms', 'decorations']:
        (work/(name+'.rs')).write_text(section(name,'pub(super) fn check_field','impl Lowerer'))
    atom=section('atoms','pub(crate) struct Declared','/// Refuse')
    atom+=section('atoms','fn scheme(', '    /// `atoms=')
    (work/'atom_form_body.rs').write_text(atom+"}\n")
    shutil.copyfile(here/'atom_form_cases.rs',work/'atom_form_cases.rs')
    atom=(rust/'atoms.rs').read_text()
    (work/'atom_faces_body.rs').write_text("impl Lowerer<'_> {\n"+atom[atom.index('    pub(super) fn bind_atom_faces('):])
    shutil.copyfile(here/'atom_faces_cases.rs',work/'atom_faces_cases.rs')
    decl=section('atoms','pub(crate) struct Declared','/// Refuse')
    bind=section('atoms','    pub(super) fn bind_atoms(', '    /// `atomFaces=')
    (work/'atom_names_body.rs').write_text(decl+"impl Lowerer<'_> {\n"+bind+"}\n")
    shutil.copyfile(here/'atom_names_cases.rs',work/'atom_names_cases.rs')
    shutil.copyfile(here/'adapter'/'atom_scopes.rs',work/'atom_scopes.rs')
    shutil.copyfile(here/'adapter/atom_inputs.rs',work/'atom_inputs.rs')
    atom_style=section("atoms/style","#[derive(Default)]","/// CSS's")
    finish=section("atoms/style","impl AtomStyle {","impl Lowerer")
    (work/'atom_finish_body.rs').write_text(atom_style+finish)
    shutil.copyfile(here/'atom_finish_cases.rs',work/'atom_finish_cases.rs')
    atom_style=(rust/'atoms/style.rs').read_text()
    (work/'atom_style_body.rs').write_text(atom_style[atom_style.index('use serde_json'):])
    shutil.copyfile(here/'atom_style_cases.rs',work/'atom_style_cases.rs')
    shutil.copyfile(here/'atom_json_cases.rs',work/'atom_json_cases.rs')
    shutil.copyfile(here/'adapter/atom_json_input.rs',work/'atom_json_input.rs')
    shutil.copyfile(here/'atom_paint_cases.rs',work/'atom_paint_cases.rs')
    atom_registry=section("atoms","fn scheme(","    /// `atomFaces=")
    (work/'atom_registry_body.rs').write_text(decl+atom_registry+"}\n")
    shutil.copyfile(here/'atom_registry_cases.rs',work/'atom_registry_cases.rs')
    paint=(rust/'decorations.rs').read_text()
    body=section('decorations',"impl Lowerer<'_> {",'    pub(super) fn bind_decorations(')
    (work/'paint_body.rs').write_text(body+"}\n"+paint[paint.index("const PAINT:"):])
    shutil.copyfile(here/'paint_cases.rs',work/'paint_cases.rs')
    table=section('decorations','        let mut table = Map::new();','        let value = Expr::Str')
    (work/'decor_body.rs').write_text("{\n"+table+"        table\n}\n")
    (work/'decor_input.rs').write_text((here/'adapter/decor_table.rs').read_text().split("pub struct Registry")[0])
    shutil.copyfile(here/'scope_cases.rs',work/'scope_cases.rs')
    binding=section('decorations','    pub(super) fn bind_decorations(', "/// What CSS's")
    (work/'decor_bind_body.rs').write_text("impl Lowerer<'_> {\n"+binding)
    shutil.copyfile(here/'decor_bind_cases.rs',work/'decor_bind_cases.rs')
    shutil.copyfile(here/'decor_json_cases.rs',work/'decor_json_cases.rs')
    (work/'words.rs').write_text(section('atoms/style','fn words(', 'fn refuse'))
    (work/'paragraph.rs').write_text(section('tags','pub(crate) fn paragraph','/// What a prop attribute'))
    pieces = [('pub(crate) fn rows(', 'pub(crate) fn component('),
              ('fn words(', 'fn border('),
              ('pub(crate) fn text_box_trim_refusal(', '/// A trim Exact'),
              ('fn is_symmetric_logical(', '/// Project an authored style')]
    (work/'shorthands.rs').write_text(''.join(section('shorthands',*pair) for pair in pieces))
    (work/'class_longhands.rs').write_text(section('class','fn longhands(', "impl Lowerer<'_>"))
    (work/'projection_input.rs').write_text((here/'adapter/class_projection.rs').read_text().split('pub(crate) fn longhands(')[0])
    (work/'four_sided.rs').write_text(section('values','pub(crate) fn four_sided(', '/// A literal style value'))
    (work/'pairs.rs').write_text(section('shorthands','pub(crate) const PAIRS:', 'fn is_symmetric_logical('))
    source=(rust/'class.rs').read_text()
    start=source.rindex("impl Lowerer<'_> {")
    assert 'fn may_hold_absolute(' in source[start:]
    (work/'absolute_body.rs').write_text(source[start:])
    (work/'absolute_input.rs').write_text((here/'adapter/absolute.rs').read_text().split('pub(crate) fn absolute(')[0])
    shutil.copyfile(here/'absolute_ref.rs',work/'absolute_ref.rs')
    shutil.copyfile(here/'absolute_cases.rs',work/'absolute_cases.rs')
    shutil.copyfile(here/'projection_cases.rs',work/'projection_cases.rs')
    (work/'class_mapped.rs').write_text(section('class',"pub(crate) fn rows_mapped<", "/// What `a`'s rows are"))
    (work/'select_input.rs').write_text((here/'adapter/class_select.rs').read_text().split('pub fn find(')[0])
    (work/'pair_input.rs').write_text((here/'adapter/class_pairs.rs').read_text().split('pub fn pairs(')[0])
    shutil.copyfile(here/'pair_cases.rs',work/'pair_cases.rs')
    (work/'merge_input.rs').write_text((here/'adapter/class_merge.rs').read_text().split('pub fn merge(')[0])
    shutil.copyfile(here/'merge_cases.rs',work/'merge_cases.rs')
    declaration=section('class','    pub(crate) fn declare_styles(', "    /// A node's class rows")
    (work/'declaration_body.rs').write_text('impl Lowerer {\n'+declaration+'}\n')
    hints=section('fields','pub(crate) fn placeholder_hint(', '/// CSS UI 4')
    hints+=section('lint','fn logical(', '/// A physical and a logical')
    hints+=section('lint','pub(crate) fn active_migration_hint(', 'pub(crate) fn unknown_attr(')
    hints+='pub(crate) fn css_hint('+(rust/'lint.rs').read_text().split('pub(crate) fn css_hint(')[1]
    (work/'declaration_hints.rs').write_text(hints)
    projected=(here.parents[1]/'tags/oracle/adapter/valued.rs').read_text()
    (work/'declaration_project.rs').write_text(projected[projected.index('pub(crate) fn project('):projected.index('pub(crate) fn requires_authored_value(')])
    shutil.copyfile(rust/'spelling.rs',work/'spelling.rs')
    (work/'index_input.rs').write_text((here/'adapter/class_index.rs').read_text().split('pub fn index(')[0])
    shutil.copyfile(here/'index_cases.rs',work/'index_cases.rs')
    shutil.copyfile(here/'declaration_cases.rs',work/'declaration_cases.rs')
    (work/'class_scroll.rs').write_text(section('class','pub(crate) fn scroll_sheet(', 'pub(crate) fn rows_mapped'))
    shutil.copyfile(here/'cover_cases.rs',work/'cover_cases.rs')
    shutil.copyfile(here/'single_cases.rs',work/'single_cases.rs')
    shutil.copyfile(here/'select_cases.rs',work/'select_cases.rs')
    (work/'class_body.rs').write_text(section('class','fn absent(', '/// `a` as one attribute per row'))
    (work/'class_input.rs').write_text((here/'adapter/class_defaults.rs').read_text().split('pub(crate) fn absent(')[0])
    (work/'anatomy.rs').write_text(section('anatomy','pub(crate) fn rows_of(', '/// Each refusal of'))
    shutil.copyfile(here/'class_cases.rs',work/'class_cases.rs')
    (work/'axes.rs').write_text(section('class','fn default_axes(', 'pub(crate) fn scroll_sheet'))
    parts = [('const RUNNER_ROWS:', "/// A node's attributes with its state parts folded."),
             ('fn admitted(', "/// `row`'s value split into its longhands"),
             ('pub(crate) fn row_name(', '/// The press row an')]
    (work/'state_parts_body.rs').write_text(section("states","const SIDES:", "/// A node's attributes with its state parts folded.")+section("states","fn longhands(", "/// `value` with each arm"))
    shutil.copyfile(here/'state_parts_cases.rs',work/'state_parts_cases.rs')
    (work/'state_press_body.rs').write_text(section("states","fn press_row(", "impl Lowerer<'_>"))
    (work/'state_press_input.rs').write_text((here/'adapter/state_press.rs').read_text().split("fn press_row(")[0])
    shutil.copyfile(here/'state_press_cases.rs',work/'state_press_cases.rs')
    choices=section("states","fn over(", "/// Whether `e` names a metric")+section("states","fn unset_in(", "/// The CSS name of a row")
    (work/'state_choose_body.rs').write_text(choices)
    reads=(rust/'disabled_look.rs').read_text()
    (work/'state_reads.rs').write_text(reads[reads.index('const PAINT:'):])
    fold=section("states","                    let (under, by_class, mut fold)", "\n                }\n            }\n        }\n        let disabled_look")
    (work/'state_fold_body.rs').write_text("{\n"+fold.replace("crate::selection::Choice", "Choice")+"\n}\n")
    shutil.copyfile(here/'state_fold_cases.rs',work/'state_fold_cases.rs')
    (work/'shorthand_font.rs').write_text(section('shorthands','fn font_clear(', '/// `text-box` ('))
    bind=section('shorthands',"impl Lowerer<'_> {", '/// Native interaction limits')
    (work/'shorthand_bind_body.rs').write_text(bind.replace("impl Lowerer<'_>","impl Lowerer"))
    shutil.copyfile(here/'shorthand_bind_cases.rs',work/'shorthand_bind_cases.rs')
    (work/'style_values_body.rs').write_text(section('shorthands','pub fn style_values(', '/// A computed value that builds'))
    shutil.copyfile(here/'style_values_cases.rs',work/'style_values_cases.rs')
    (work/'component_body.rs').write_text(section('shorthands','pub(crate) fn component(', '/// `scroll-timeline:'))
    (work/'component_input.rs').write_text((here/'adapter/component.rs').read_text().split('pub(crate) fn component(')[0])
    shutil.copyfile(here/'component_cases.rs',work/'component_cases.rs')
    (work/'border_body.rs').write_text(section('shorthands','fn border(', 'fn columns('))
    (work/'dotted.rs').write_text(section('theme/scan','pub(crate) fn dotted_name(', '/// `forma-unknown-token` or'))
    shutil.copyfile(here/'border_cases.rs',work/'border_cases.rs')
    order=section("states","        // Each folded longhand","        let disabled_look = parts.iter()")
    output="""let mut out=TRACE.with(|t|t.take());
    out.push(folded.len() as u8);
    for (_,_,span,_,class,_) in folded {out.extend([span.line as u8,class.into()]);}
    for (_,rows) in &looks {out.push(rows.len() as u8);out.extend(rows.iter().map(|r|r.span.line as u8));}
    out.resize(out.len()+2-looks.len(),0);
    Ok(out)"""
    (work/'state_order_body.rs').write_text("{\n"+order.replace("crate::selection::Choice", "Choice")+output+"\n}\n")
    shutil.copyfile(here/'state_order_cases.rs',work/'state_order_cases.rs')
    conditions=section("states","        // The conditions,","        // Each folded longhand")
    (work/'state_conditions_body.rs').write_text("{\n"+conditions+"Ok((disabled,checked))\n}\n")
    (work/'state_words.rs').write_text(section("values","pub(crate) fn aria_words(", "pub(crate) fn bool_words("))
    media=section("media","#[derive(Clone, Copy, PartialEq, Eq)]","pub(crate) fn check(")
    (work/'state_media.rs').write_text(media+next(line for line in (rust/'media.rs').read_text().splitlines() if line.startswith("const SESSION_OFFSETS:")))
    shutil.copyfile(rust/'values/prop_syntax.rs',work/'state_syntax.rs')
    shutil.copyfile(here/'state_conditions_cases.rs',work/'state_conditions_cases.rs')
    placement=section("states","        let disabled_look = parts.iter()", "\n    }\n}")
    (work/'state_place_body.rs').write_text("{\n"+placement+"\n}\n")
    shutil.copyfile(here/'state_place_cases.rs',work/'state_place_cases.rs')
    (work/'state_choose_input.rs').write_text((here/'adapter/state_choose.rs').read_text().split("pub(crate) fn choose(")[0])
    shutil.copyfile(here/'state_choose_cases.rs',work/'state_choose_cases.rs')
    route=section("states","        // Each part's row,","        // The conditions,")
    (work/'state_route_body.rs').write_text("{\n"+route+"let at=first.span; Ok(Some((at, parts, base)))\n}\n")
    shutil.copyfile(here/'state_route_cases.rs',work/'state_route_cases.rs')
    (work/'state_rules.rs').write_text(''.join(section('states',*pair) for pair in parts))
    (work/'entry.rs').write_text(section('theme','pub(crate) struct ThemeEntry', "/// The plan's `theme.kind`"))
    (work/'leaves.rs').write_text(section('theme',"pub(crate) fn leaves<'e>", '/// Whether every string'))
    token_source=(rust/'type_tokens.rs').read_text()
    (work/'binding_helpers.rs').write_text(section('lib','pub(crate) const IMPLIED:', 'pub(crate) struct Lowerer'))
    bindings=section('type_tokens','    pub(super) fn type_font(', "/// A type token's written")
    (work/'binding_body.rs').write_text('impl Lowerer {\n'+bindings)
    shutil.copyfile(here/'binding_cases.rs',work/'binding_cases.rs')
    stack=section('type_tokens','    pub(super) fn theme_stacks(', '    /// `font=` naming type')
    (work/'stack_body.rs').write_text('impl Lowerer {\n'+stack+'}\n')
    shutil.copyfile(here/'stack_cases.rs',work/'stack_cases.rs')
    shutil.copyfile(here/'adapter/stack_input.rs',work/'stack_input.rs')
    (work/'named_body.rs').write_text(token_source[token_source.index('pub(crate) fn tokens_named('):])
    shutil.copyfile(here/'adapter/named.rs',work/'named_stream.rs')
    shutil.copyfile(here/'named_cases.rs',work/'named_cases.rs')
    (work/'face_types.rs').write_text(section('lib','#[derive(Debug, Clone, PartialEq)]\nstruct DeclaredFont', '/// At most this many refusals'))
    (work/'face_body.rs').write_text(section('type_tokens','fn bundled_faces(', '/// The tokens of'))
    shutil.copyfile(here/'adapter/faces.rs',work/'face_data.rs')
    shutil.copyfile(here/'face_cases.rs',work/'face_cases.rs')
    (work/'type_rows.rs').write_text(section('type_tokens','fn longhands(', 'impl Lowerer'))
    (work/'lengths.rs').write_text(section('atoms/style','fn line_width(', "/// A shorthand's words"))
    (work/'frame_tokens.rs').write_text(section('keyframes','pub(crate) fn tokens(', '#[cfg(test)]'))
    shutil.copyfile(here/'tokens.rs',work/'tokens.rs')
    sides = (rust/'shorthands.rs').read_text()
    (work/'side_split.rs').write_text(sides[sides.index('pub(crate) fn computed_list<'):])
    shutil.copyfile(here/'sides.rs',work/'sides.rs')
    shutil.copyfile(here/'templates.rs',work/'templates.rs')
    shutil.copyfile(here/'branches.rs',work/'branches.rs')
    (work/'literal_functions.rs').write_text(
        section('shorthands','pub(crate) fn portable_literal(', '/// CSS `text-box-trim`')+
        section('shorthands','pub(super) fn literals(', "/// CSS's two-value"))
    shutil.copyfile(here/'adapter/choices.rs',work/'choice_input.rs')
    (work/'text_box.rs').write_text(section('shorthands','fn text_box(', 'fn decoration('))
    (work/'vertical.rs').write_text(section('shorthands','fn vertical_align(', 'fn words('))
    shutil.copyfile(here/'vertical_cases.rs',work/'vertical_cases.rs')
    (work/'timeline.rs').write_text(section('shorthands','fn timeline(', '/// `vertical-align`'))
    shutil.copyfile(here/'timeline_cases.rs',work/'timeline_cases.rs')
    (work/'check_text_box.rs').write_text(section('shorthands','pub(crate) fn check_text_box(', '/// Each literal a value'))
    shutil.copyfile(here/'trim_cases.rs',work/'trim_cases.rs')
    (work/'columns.rs').write_text(section('shorthands','fn columns(', '/// `font`: a platform'))
    shutil.copyfile(here/'column_cases.rs',work/'column_cases.rs')
    (work/'font.rs').write_text(section('shorthands','fn font(', 'const FONT_LONGHANDS'))
    shutil.copyfile(here/'font_cases.rs',work/'font_cases.rs')
    (work/'decoration.rs').write_text(section('shorthands','fn decoration(', 'impl Lowerer'))
    (work/'edits.rs').write_text(section('edits','use contract_syntax::Expr;', '/// The edit that fixes'))
    shutil.copyfile(here/'decoration_cases.rs',work/'decoration_cases.rs')
    (work/'state_choices.rs').write_text(section('states','pub(crate) fn metric_in(', '/// `value` as the cases'))
    shutil.copyfile(here/'state_choice_cases.rs',work/'state_choice_cases.rs')
    (work/'budget.rs').write_text(section('keyframes','use contract_syntax::{Expr, FnDecl, TemplatePart};', '/// A colour keyframe'))
    shutil.copyfile(here/'math_cases.rs',work/'math_cases.rs')
    shutil.copyfile(here/'adapter/fold_graph.rs',work/'fold_graph.rs')
    shutil.copyfile(here/'fold_cases.rs',work/'fold_cases.rs')
    shutil.copyfile(rust.parent/'tests/support/fold_cases.rs',work/'family_inputs.rs')
    shutil.copyfile(here/'budget_cases.rs',work/'budget_cases.rs')
    shutil.copyfile(here/'box_cases.rs',work/'box_cases.rs')
    shutil.copyfile(here/'choices.rs',work/'choices.rs')
    shutil.copyfile(here/'computed_cases.rs',work/'computed_cases.rs')
    shutil.copyfile(here/'adapter/computed.rs',work/'computed.rs')
    shutil.copyfile(here/'states.rs',work/'states.rs')
    shutil.copyfile(rust/'error.rs',work/'error.rs')
    shutil.copyfile(here.parents[1]/'tags/oracle/adapter/attrs.rs',work/'attrs.rs')
    shutil.copyfile(here/'capture.rs',work/'capture.rs')
    keys = re.findall(r'^        "([^"]+)" =>', section('shorthands','pub(crate) fn rows(', 'pub(crate) fn component('),re.M)
    assert len(keys)==17
    (work/'keys.txt').write_text('\n'.join(keys))
    # Harvest authored literal values as inputs, keeping expected splits in Rust.
    fixtures=set()
    for path in sorted((rust.parent/'tests').rglob('*.rs')):
        text=path.read_text().replace(chr(92)+'"', '"')
        for left, right in re.findall(r'\("(?:border|border-width|column-rule|padding)", "([^"]*)", "([^"]*)"\)',text):
            fixtures.update((left, right))
        fixtures.update(re.findall(r'\b(?:border|outline|text-box(?:-trim)?|column-rule|font|vertical-align|padding|gap|margin)="([^"\n]{0,120})"',text))
    (work/'fixtures.txt').write_text('\n'.join(sorted(fixtures)))
    (work/'short_words.rs').write_text(section('shorthands','fn words(', 'fn border('))
    compile_driver(work,'capture')
    data=subprocess.check_output([work/'capture'],cwd=work,text=True)
    (work/'answers.tsv').write_text(data)
    return data


def compile_driver(work,name,*args):
    paths=[target/'release/deps',*sorted(target.glob('release/build/*/*/out'))]
    deps=[arg for d in paths for arg in ('-L',f'dependency={d}')]
    for crate in ['contract_lower','contract_syntax','exact_kernel_style','exact_forma','exact_num','exact_plan','serde_json']:
        deps.extend(['--extern',f'{crate}={target}/release/lib{crate}.rlib'])
    subprocess.run(['rustc','--edition=2024','-O','-C','panic=abort',work/(name+'.rs'),
                    *deps,*args,'-o',work/name],cwd=tree,check=True)


if __name__=='__main__':
    prepare(Path.cwd())
