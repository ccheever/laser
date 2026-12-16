include!("audit_ffi.rs");
fn main() {
    let mut failed = 0;
    let mut tested = 0;
    macro_rules! check {
        ($entry:ident ($($args:expr),*) == $expected:expr) => {{
            tested+=1;
            if ffi::$entry($($args),*).unwrap() != $expected {
                eprintln!("{}",stringify!($entry));
                failed+=1;
            }
        }};
    }
    check!(cp_direct(&[6, 1, 0, 0, 0, 40], 6) == 4294967297);
    check!(cp_needs_session(1, 0, 0, 0, 0, 0, 0, 0) == true);
    check!(cp_admission_usage(b"prop.hint") == 1);
    check!(
        cp_admission_driver(0, true, false, true, false, false, false, false, false, false) == 2
    );
    check!(cp_needs_data(0, 1) == true);
    check!(cp_uses_data(0, 0, b"opcode.Send", b"") == true);
    check!(cp_needs_failure_records(b"opcode.FailureResource") == true);
    check!(cp_admission_advice(256, 0, b"list.window-slot") == 1);
    check!(cp_admission_list_entry(&mut [0; 50]) == 50);
    check!(cp_require_supported(7, 0) == 7);
    check!(cp_admission_boot_refused(false, b"Fault", &mut [0; 24]) == 24);
    check!(cp_appkit_command(b"hideWindow") == true);
    check!(cp_needs_property_words(true, 15, false) == true);
    check!(cp_sets_root_font(b"command.setRootFontSize") == true);
    check!(cp_links_with_clipboard_writer(0, true) == 4);
    check!(cp_links_admitted_tables_mask(0) == 0x00007fffffffffff);
    check!(
        cp_links_selection(0, false, false, false, false, false, false, true, false, false) == 4
    );
    check!(core_admission_add(1, true, &mut []) == 10);
    check!(core_admission_count(b"x", 0, 1, 1, true, &mut [0; 2]) == 11);
    check!(cp_inspect_selected(524288, 524288, true) == true);
    check!(cp_links_admit_linked(42, true) == 42);
    check!(cp_admission_resource_gaps(false, false, false, 1, 0) == 1);
    check!(cp_admission_surface(b"terminal", true) == true);
    check!(cp_admission_timer(false, true) == 1);
    check!(cp_admission_segments(b"/a/:b") == 4294967297);
    check!(cp_admission_evaluator(4, true, true, false) == 2);
    check!(cp_admission_failure_gap(true, 1, true, true, false) == true);
    check!(cp_admission_lookup(b"command.copyText", 2, 0, 4, false, false, false, 1, 0) == 3);
    check!(cp_admission_binding_site(5, 1, 2) == 4294967298);
    check!(cp_admission_host(false, 1, 2) == 2);
    let links = ffi::CpLinks {
        product: 81,
        ..Default::default()
    };
    check!(
        cp_links_in_column(&links, 5)
            == ffi::CpLinks {
                style_column: 5,
                ..links
            }
    );
    check!(cp_admission_presenter(2, 0, 0) == 2);
    check!(cp_links_check_code(false, true, false) == 3);
    check!(cp_admission_review(b"x", false, 0, true, &mut [1, 0, 4294967296, 3, 0]) == 1);
    check!(cp_admission_instruction(1, u32::MAX, &mut [0], &mut []) == 10);
    check!(cp_admission_command(b"openURL", 4194304, 2, false, false, false, true) == 3);
    check!(
        cp_admission_send(
            b"modules", 0, 0, 0, 0, 0, false, false, false, false, false, false, false
        ) == 72
    );
    check!(cp_admission_binding_gap(16, true, true, false, true, false) == 1);
    check!(cp_lists_lookup(b"node.List") == 1);
    check!(cp_lists_repair_for(b"list.window-unlinked") == 1);
    check!(cp_lists_repair(2, 256, &mut [0; 128]) == 60);
    check!(cp_admission_repair(0, b"node.List", &[9u64 << 32], &mut [0; 50]) == 50);
    println!("{tested} {failed}");
    if failed != 0 {
        std::process::exit(1)
    }
}
