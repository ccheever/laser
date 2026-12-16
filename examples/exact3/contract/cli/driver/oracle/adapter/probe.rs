// Additional probe inputs for entries that are not in the display,
// launch, first-frame and historical snapshot vectors.
fn extra() {
    let src = "component App\n  view\n    text \"ok\"\n";
    let dir = std::env::current_dir().unwrap().join("probe-case");
    std::fs::create_dir_all(&dir).unwrap();
    let entry = dir.join("app.contract");
    let write = |file: &str, text: &str| std::fs::write(dir.join(file), text).unwrap();
    write("app.contract", src);
    let print = |p: Result<exact_plan::Plan, CompileError>| match p {
        Ok(p) => println!("{}", contract::plan_digest(&p.encode())),
        Err(e) => println!("{}", e.id),
    };
    print(contract::compile_inline(src));
    print(contract::compile_terminal(src));
    print(contract::compile_at_tier(
        src,
        contract::ComponentTier::Defs,
    ));
    print(contract::compile_warned(src).0);
    print(contract::compile_path(&entry));
    print(contract::compile_path_source(&entry, src));
    print(contract::compile_path_mapped(&entry).map(|x| x.0));
    print(contract::compile_path_for_verification(&entry).map(|x| x.0));
    print(contract::compile_path_source_mapped(&entry, src).map(|x| x.0));
    println!("{:?}", contract::compile_path_all(&entry, false).is_ok());
    println!(
        "{:?}",
        contract::compile_path_all_inline(&entry, true).is_ok()
    );
    println!(
        "{:?}",
        contract::compile_path_source_all(&entry, src, true).is_ok()
    );
    println!(
        "{:?}",
        contract::compile_path_all_with_warnings(&entry, true)
            .0
            .is_ok()
    );
    println!(
        "{:?}",
        contract::compile_web_source(&entry, None, false).0.is_ok()
    );
    let p = contract::compile(src).unwrap();
    println!("{:?}", contract::check_plan_target(&p, "web", None, &entry));
    println!("{:?}", contract::load_program(&entry).is_ok());
    println!(
        "{:?}",
        contract::load_program_for_verification(&entry).is_ok()
    );
    println!("{:?}", contract::check_properties_path(&entry, &[]).is_ok());
    println!(
        "{:?}",
        contract::check_suggestions_path(&entry, &[]).is_ok()
    );
    println!("{:?}", contract::shortcut_findings(&entry).is_ok());
    write(
        "icons.contract",
        "component Icon\n  view\n    text \"icon\"\n",
    );
    write(
        "ui.contract",
        "use Icon from \"./icons.contract\"\ncomponent Card\n  view\n    Icon()\n",
    );
    write(
        "app.contract",
        "use Card from \"./ui.contract\"\ncomponent App\n  view\n    column\n      Card()\n      Icon()\n",
    );
    let (written, refused) = contract::fix_uses(&entry).unwrap();
    println!("{} {}", written.len(), refused.len());
    write(
        "app.contract",
        "component App\n  view\n    column\n      image \"deck/nested/missing.svg\"\n",
    );
    contract::rerun_if_changed(&entry);
}
