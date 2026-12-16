"""Exercise the publication state machine before any directory changes."""
case="a_changed_device_wrapper_rebuilds_through_the_snapshot_launcher"
entries={
    "wrapper":("publish_wrapper","device_inputs_tests.rs",case),
    "launcher":("archive_command","device_inputs_tests.rs",case),
}


def install(source,adapters,probes):
    body=(adapters/"wrapper.rs").read_text()
    start=source.index("impl DeviceWrapper {")
    end=source.index("fn archive_fresh(")
    # The receipt probe may have installed an instrumented archive_fresh
    # later in the module. Install this adapter before receipt probes.
    stock=source[source.index("fn publish_wrapper(",start):end]
    source=source[:start]+source[end:]
    start=source.index("pub(super) fn archive_command(")
    end=source.index("\n}",start)+2
    command=source[start:end]
    source=source[:start]+source[end:]
    if probes:
        step="""        phase = crate::at_bridge::at_catalogue_wrapper_step(phase, observed, file, mode, &actual, bytes)
            .expect("K wrapper publication");"""
        launcher="""    let request = k::at_catalogue_launch(&data, &cuts, cfg!(target_os = "macos"), &mut scratch, &mut job)
        .expect("K archive command");"""
        assert body.count(step)==body.count(launcher)==1
        body=body.replace(step,'''        let first = phase == 0;
        phase = if first && std::env::var_os("AT_SKIP_wrapper").is_some() { 0 } else {
            crate::at_bridge::at_catalogue_wrapper_step(phase, observed, file, mode, &actual, bytes)
                .expect("K wrapper publication")
        };
        if first && std::env::var_os("AT_REPLACE_wrapper").is_some() { phase = 0; }
        if first && std::env::var_os("AT_RETURN_RUST_publish_wrapper").is_some() {
            return at_stock_publish_wrapper(directory, digest, bytes);
        }''')
        body=body.replace(launcher,'''    let request = if std::env::var_os("AT_SKIP_launcher").is_some() { 1 } else {
        k::at_catalogue_launch(&data, &cuts, cfg!(target_os = "macos"), &mut scratch, &mut job)
            .expect("K archive command")
    };
    let request = if std::env::var_os("AT_REPLACE_launcher").is_some() { 1 } else { request };
    if std::env::var_os("AT_RETURN_RUST_archive_command").is_some() {
        return at_stock_archive_command(args, wrapper, key);
    }''')
        body+="\n"+stock.replace("fn publish_wrapper(","fn at_stock_publish_wrapper(",1)
        body+="\n"+command.replace("fn archive_command(","fn at_stock_archive_command(",1)
    return source+"\n"+body+"\n"
