"""Route region loans through the session without changing Rust tests."""
from pathlib import Path
import shutil


def install_region_loans(state, directory, replace):
    shutil.copyfile(Path(__file__).with_name("region_bridge.rs"), directory / "region_bridge.rs")

    def rewrite(path, old, new, n=1):
        text = path.read_text()
        assert text.count(old) == n, (path, old, text.count(old))
        path.write_text(text.replace(old, new))

    replace(state, "    /// The kept occurrences", "\n}", """    rows: Option<(crate::KeptLinks, Box<dyn core::any::Any>)>,
    port: port::Port,""")
    replace(state, "impl MountedRegion {", "    /// Render every occurrence", """include!("state/region_bridge.rs");

impl MountedRegion {
""")
    replace(state, "    fn install_region(&mut self,", "\n}", "")
    rewrite(state, "match &region.rows {", "match region.kept() {")
    rewrite(state, ".region.as_ref()?.rows.is_some()", ".region.as_ref()?.kept().is_some()")
    rewrite(state, "self.rows.is_some()", "self.kept().is_some()")
    rewrite(state, "self.rows.is_none()", "self.kept().is_none()")
    replace(state, "        self.windows()\n            .and_then(|windows| windows.instances",
            "\n    }", """        region.instances(self.windows().and_then(|windows| windows.instances(&self.core, id)))""")

    mount = directory / "mount.rs"
    rewrite(mount, "            state.region = Some(MountedRegion {", """            let port = MountedRegion::register(
                state.session_port.as_ref().unwrap(), kept.is_some(),
                program.is::<list::forest::Payload>(), positions, RegionPosition { parent, cut },
            )?;
            state.region = Some(MountedRegion {""")
    rewrite(mount, "                rows: kept,\n                positions,",
            "                rows: kept,\n                port,")

    path = directory / "settlement.rs"
    rewrite(path, "region.rows.is_none()", "region.kept().is_none()")
    rewrite(path, "match &region.rows {", "match region.kept() {")
    rewrite(path, "region.rows.is_some()", "region.kept().is_some()", 2)
    rewrite(path, "region.rows.as_ref()", "region.kept()", 2)
    rewrite(path, "positions: region.positions,", "positions: region.member(7, 0) != 0,")

    feedback = directory / "list" / "feedback.rs"
    rewrite(feedback, "positions: region.positions,", "positions: region.member(7, 0) != 0,")
    rewrite(state, "    position: RegionPosition,\n", "")
    rewrite(mount, "                position: RegionPosition { parent, cut },\n", "")
    rewrite(state, "Some(self.state.as_ref()?.region.as_ref()?.position)", "self.port.region_position()")
    rewrite(state, "self.position.parent", "self.position().parent", 3)
    rewrite(path, "region.position.parent", "region.position().parent")
    rewrite(feedback, "region.position.parent", "region.port.region_position().unwrap().parent", 2)
    replace(state, "        for (id, name, _) in self.mounted.names.iter() {", "\n    }",
            """        let mut words = [0; 10];
        words[0] = 1;
        loop {
            assert_eq!(self.port.call(217, &mut words), 0);
            match words[0] {
                0 => return,
                1 => for (id, name, _) in self.mounted.names.iter() { f(id, name); },
                2 => {
                    let parent = SlotId {slot: words[1] as u32, generation: (words[1] >> 32) as u32};
                    for (id, name, _) in exact_core::keyed::text::named(&self.core, parent) { f(id, name); }
                }
                code => panic!("identifier source {code}"),
            }
            words[0] += 1;
        }""")

    rewrite(feedback, "region.rows.as_ref()?.1", "region.kept()?.1")
    rewrite(feedback, "region.rows.as_ref().map(", "region.kept().map(")
    rewrite(feedback, "links: region\n                .rows\n                .as_ref()",
            "links: region.kept()")

    install_region_dispatch(state.parent, replace, rewrite)


def install_region_dispatch(src, replace, rewrite):
    links = src / "links.rs"
    replace(links, "pub(crate) fn forest(", "pub type RegionRender =", """fn forest_loan(
    program: &dyn core::any::Any, op: u32,
) -> Result<Option<&exact_core_regions::template::Forest>, exact_core_eval::Trap> {
    let typed = program.downcast_ref();
    match state::region_abi::cp_session_kept_target(op, typed.is_some()).unwrap() {
        0 => Ok(Some(typed.unwrap())),
        1 => Ok(None),
        2 => Err(exact_core_eval::Trap::Malformed { pc: 0 }),
        code => panic!("unknown forest dispatch {code}"),
    }
}

pub(crate) fn forest(
    program: &dyn core::any::Any,
) -> Result<&exact_core_regions::template::Forest, exact_core_eval::Trap> {
    Ok(forest_loan(program, 0)?.unwrap())
}

""")
    replace(links, "        let forest: &exact_core_regions::template::Forest = program",
            "        forest.render(", "        let forest = forest(program)?;\n")
    rewrite(links, "forest(program).ok()?.rows_region()", "forest_loan(program, 1).unwrap()?.rows_region()")
    rewrite(links, "forest(program)?.occurrences(", "forest_loan(program, 2)?.unwrap().occurrences(")
    rewrite(links, "forest(program)?.occurrence(", "forest_loan(program, 3)?.unwrap().occurrence(")
    rewrite(src / "state.rs", "pub(crate) use port::native::ffi as clock_abi;",
            "pub(crate) use port::native::ffi as clock_abi;\npub(crate) use port::native::ffi as region_abi;")

    inspection = src / "inspection.rs"
    replace(inspection, "                    let edge_missing = SELECT & BOUND_STYLE",
            "                    // The entry's own selection", """                    let style_edge = rule.style();
                    let edge_table: Vec<u8> = links.product.into_iter()
                        .flat_map(|product| product.bound_edges.iter().flat_map(|id| id.to_le_bytes()))
                        .collect();
                    let edge_missing = match crate::state::region_abi::cp_session_edge(
                        SELECT, b.id.into(), links.product.is_some(),
                        style_edge.is_some_and(|p| p.border_width_side().is_some()),
                        style_edge.is_some_and(|p| p.border_style_side().is_some()),
                        &edge_table,
                    ).unwrap() {
                        0 => false,
                        1 => true,
                        _ => panic!("bad edge loan"),
                    };
""")
    field = src / "field.rs"
    replace(field, "    let descriptions = descriptions.filter(", "\n}", """    move |field, turn, node, value| {
        let semantic = matches!(field, Field::String(exact_core::scene_delta::StringProperty::SemanticTag));
        let style = match field {
            Field::HostStyle(id) => Some(id),
            _ => None,
        };
        let mut decl = None;
        let mut failure = None;
        let mut phase = 0;
        loop {
            phase = crate::state::region_abi::cp_repeated_step(
                SELECT, phase, semantic, style.is_some(), descriptions.is_some(),
                decl.is_some(), paint.is_some(), value.is_some(), failure.is_some(),
            ).unwrap();
            let result = match phase {
                1 => (descriptions.unwrap().mount)(plan, turn, node, value),
                2 => {
                    decl = turn.declaration(node);
                    continue;
                }
                3 | 4 => {
                    let none = Value::Option(None);
                    let val = if phase == 3 { value.unwrap() } else { &none };
                    paint.unwrap().publish_host_style(plan, decl.unwrap(), style.unwrap(), val, turn, node)
                }
                5 => publish::<SELECT>(
                    columns, field, turn, &mut Default::default(), node, value, None,
                ),
                6 => return Ok(()),
                7 => return Err(CoreFault::InvalidPlan),
                8 => return Err(failure.unwrap()),
                _ => panic!("invalid repeated field request"),
            };
            failure = result.err();
        }
    }""")
