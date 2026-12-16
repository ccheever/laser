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
