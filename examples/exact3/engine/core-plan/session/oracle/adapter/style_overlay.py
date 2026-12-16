"""Supply the requested style loans in the disposable session."""
from pathlib import Path
import shutil


def install_styles(state, directory, replace):
    shutil.copyfile(Path(__file__).with_name("style_bridge.rs"), directory / "style_bridge.rs")

    def rewrite(path, old, new):
        source = path.read_text()
        assert source.count(old) == 1, (path, old)
        path.write_text(source.replace(old, new))

    rewrite(state, 'Box<dyn crate::BoundStyle>,', 'Box<port::StyleProvider>,')
    mount = directory / "mount.rs"
    replace(mount, "            let forms = if SELECT & crate::BOUND_STYLE",
            "            bindings.push((field, value", """            let forms = port::StyleProvider::prepare(
                SELECT, index, field, links.styles, p, &b,
            )?;
""")
    rewrite(mount, "                    forms.publish(\n                        p,",
            "                    forms.publish(\n                        SELECT, binding, p,")
    rewrite(mount, "                        value.as_ref().ok_or(CoreFault::TypeMismatch)?,",
            "                        value.as_ref(),")
    settlement = directory / "settlement.rs"
    replace(settlement, "                    Destination::Style(..) if SELECT",
            "                        &mut journal,\n                        view,", """                    Destination::Style(site, field, ref forms, view, id) => forms.publish(
                        SELECT, id, &self.plan, paint_rows, turn, site, field, value.as_ref(),
""")
    hooks = directory / "hooks.rs"
    rewrite(hooks, "                if let Ok(lit) = crate::code::Scan::default().literal(p.code(b.expr)) {",
            """                let literal = crate::code::Scan::default().literal(p.code(b.expr));
                let field = rule.field(b.written);
                let action = port::native::ffi::cp_style_replay(
                    literal.is_ok(), matches!(rule.style(), Some(P::DISPLAY)),
                    matches!(rule.style(), Some(P::GRID_COLUMNS)), field.is_some(),
                    run.is_some(), self.state.as_ref().is_some(),
                ).unwrap();
                if action == 1 {
                    let lit = literal.unwrap();""")
    replace(hooks, "                } else if matches!(rule.style(), Some(P::GRID_COLUMNS | P::DISPLAY))",
            "                    let body = lower(p.code(b.expr))?;", """                } else if action == 2 {
                    let field = field.unwrap();
                    let eval = run.unwrap();
                    let state = self.state.as_ref().unwrap();
""")
    replace(hooks, "        let baked = next_styles", "\n    }",
            Path(__file__).with_name("design_turn.rs").read_text().rstrip())
