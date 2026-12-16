"""Keep only typed saved properties on the layout provider."""
from pathlib import Path
import shutil


def install_panes(directory, replace):
    shutil.copyfile(Path(__file__).with_name("pane_bridge.rs"), directory / "pane_bridge.rs")
    with (directory / "port.rs").open("a") as out:
        out.write('\ninclude!("pane_bridge.rs");\n')
    splits = directory / "splits.rs"
    replace(splits, "    pub(super) modal_bounds:", "\n", "")
    replace(splits, "    let has_modal_bounds =", "\n",
            """    let panes = state.session_port.as_ref().unwrap();
    let has_modal_bounds = panes.pane_count() != 0;""")
    replace(splits, "    let active_groups:", "    let sites = turn.split_sites",
            """    if has_modal_bounds {
        let groups: Vec<_> = projected.iter()
            .filter_map(|item| item.modal_group.map(|id| id as u64)).collect();
        panes.pane_retain(&groups);
    }

""")
    replace(splits, "            let modal_size = state", "            visit_bounds.insert",
            """            let modal_size = panes.pane_bounds(wire_group)
                .map(|(w, h)| (w, (!fit_content).then_some(h)));
""")
    settlement = directory / "settlement.rs"
    replace(settlement, "                    pane_styles_before = Some", "\n",
            """                    state.session_port.as_ref().unwrap().pane_begin()?;
                    pane_styles_before = Some(state.split_saved_styles.clone());""")
    replace(settlement, "        if let (Some(cap), Some(data)) = (cap, state.data.as_mut())", "\n",
            """        if pane_styles_before.is_some() {
            state.session_port.as_ref().unwrap().pane_finish(result.is_ok());
        }
        if let (Some(cap), Some(data)) = (cap, state.data.as_mut()) {""")


def install_geometry(state, directory, replace):
    shutil.copyfile(Path(__file__).with_name("split_bridge.rs"), directory / "split_bridge.rs")
    with (directory / "port.rs").open("a") as out:
        out.write('\ninclude!("split_bridge.rs");\n')
    replace(state, "    split_geometry: Option<exact_core_eval::routes::ViewportGeometry>,", "\n", "")
    mount = directory / "mount.rs"
    replace(mount, "        split_geometry: (p.router.is_some()).then_some(split_geom),", "\n", "")
    replace(mount, "    session.port.start_derives(p.derives.len())?;", "\n",
            """    session.port.start_derives(p.derives.len())?;
    session.port.split_initial(p.router.is_some().then_some(split_geom));""")
    replace(directory / "turns.rs", "        let geom = state.split_geometry.unwrap_or_default();", "\n",
            "        let geom = self.port.split_current().unwrap_or_default();")
    replace(directory / "settlement.rs", "                if let Some(geom) = state.split_geometry {", "\n",
            "                if let Some(geom) = state.session_port.as_ref().unwrap().split_current() {")
    replace(state, "        if self.plan.route_splits.is_empty() {", "\n    }",
            """        if !self.port.split_offer(geom, !self.plan.route_splits.is_empty()) {
            return Ok(());
        }
        let state = self.state.as_mut().unwrap();
        let saved = state.split_saved_styles.clone();
        let mut pane_trial = false;
        let result = self.core.turn(|turn| {
            self.port.pane_begin()?;
            pane_trial = true;
            splits::apply_column_styles(&self.plan, state, None, turn, geom)
        });
        if pane_trial { self.port.pane_finish(result.is_ok()); }
        self.port.split_finish(result.is_ok());
        if result.is_err() { state.split_saved_styles = saved; }
        result""")


def install_layout_batch(state, directory, replace):
    shutil.copyfile(Path(__file__).with_name("layout_bridge.rs"), directory / "layout_bridge.rs")
    with (directory / "port.rs").open("a") as out:
        out.write('\ninclude!("layout_bridge.rs");\n')
    replace(state, "        self.core.turn(|turn| {\n            for (slot, size) in sizes {", "\n    }",
            """        self.core.turn(|turn| port::layout_batch(turn, false, &[], &[], sizes.into_iter()))""")
    replace(state, "        self.core.turn(|t| {\n            for &id in leaving {", "\n    }",
            """        self.core.turn(|turn| port::layout_batch(turn, true, leaving, entering, core::iter::empty()))""")


def install_pane_props(directory, replace):
    splits = directory / "splits.rs"
    replace(splits, "    plan.str(route.detents)", "\n}",
            "    super::port::native::ffi::cp_styles_fit_content(plan.str(route.detents).as_bytes()).unwrap()")
    text = splits.read_text()
    for width in ("w", "r.width_px"):
        old = f"i32::try_from({width}.saturating_mul(64)).unwrap_or(i32::MAX)"
        assert text.count(old) == 1
        text = text.replace(old, f"super::port::native::ffi::cp_styles_column_units({width}).unwrap()")
    splits.write_text(text)
    adapter = Path(__file__).resolve().parents[3] / "styles/oracle/adapter/pane.rs"
    body = adapter.read_text().replace("crate::styles::ffi::", "super::port::native::ffi::")
    replace(splits, "        let next = self.overrides();", "\n    }", body.rstrip())
