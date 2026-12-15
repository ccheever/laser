fn call_cases(out: &mut std::fs::File) {
    use std::io::Write;
    for variant in 0..4 {
        for reversed in [false, true] {
            let attr = [
                "",
                " margin-top=x",
                " margin-top=y",
                " margin-top=x margin-bottom=y",
            ][variant];
            let args = if reversed { "y=2, x=1" } else { "x=1, y=2" };
            let src=format!("component App\n  view\n    column\n      Badge({args})\n      Badge(x=3, y=4)\ncomponent Badge\n  props\n    x: number\n    y: number\n  view\n    text \"Badge\"{attr}\n");
            let file = contract_syntax::parse(&src).unwrap();
            let checked = contract_types::check(&file, crate::is_module_tag).unwrap();
            let analysis = contract_analyze::check(&checked).unwrap();
            let plan =
                crate::lower_at_tier(&checked, &analysis, None, crate::ComponentTier::Frames)
                    .unwrap();
            assert_eq!(plan.component_defs.len(), 1);
            assert_eq!(plan.component_uses.len(), 2);
            let def = &plan.component_defs[0];
            let used = &plan.component_uses[0];
            let (reads, _) = component_reads(&file.components[1]);
            let flags: Vec<_> = ["x", "y"]
                .iter()
                .map(|n| u32::from(reads.contains(n)))
                .collect();
            let ids: Vec<_> = if reversed { vec![1, 0] } else { vec![0, 1] };
            writeln!(
                out,
                "call\t{}\t{}\t{}\t{}\t{}\t{}",
                words(&flags),
                words(&ids),
                def.props.len,
                used.args.len,
                plan.component_def_frames.len(),
                plan.component_use_frames.len()
            )
            .unwrap();
        }
    }
}
