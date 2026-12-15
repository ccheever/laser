TARGETS=["--lib","--test","dialogs","--test","defect_dropped_back_or_dismissal_focus"]
WASM_TEST_FLAGS=["--wasm-ld-arg=-zstack-size=524288"]
NAMES=["decode_dialog_tail_prefix","decode_dialog_tail","is_open","open_ids","has_pending_open",
       "open_dialog","close_dialog","reconcile","classify_press","update_hidden_roots",
       "encode_dialog_tail","blocks_background_node","clear_cache","is_commanded_dialog"]

def extra(pkg,oracle):
    with (pkg/"src/dialogs.rs").open("a") as out:
        out.write("\n"+(oracle/"boundaries.rs").read_text())

def loan(oracle):
    return "\nmod loan {\n"+(oracle/"adapter/loan.rs").read_text()+"\n}\n"

def prepare(pkg,oracle):
    p=pkg/"src/dialogs.rs"
    s=p.read_text()
    for name in NAMES:
        assert s.count("fn "+name+"(")==1
        s=s.replace("fn "+name+"(","fn orig_"+name+"(")
    s=s.replace("= decode_dialog_tail_prefix(slice)?","= orig_decode_dialog_tail_prefix(slice)?")
    p.write_text(s+loan(oracle)+(oracle/"answers.rs").read_text()+(oracle/"trace.rs").read_text())
    extra(pkg,oracle)
    return TARGETS

def trace_counts(work):
    p=work/"trace.txt"
    rows=p.read_text().splitlines()
    unique=sorted(set(rows))
    p.write_text("\n".join(unique)+"\n")
    return dict(observed=len(rows),unique=len(unique))

def install(pkg,oracle):
    p=pkg/"src/dialogs.rs"
    s=p.read_text()
    declarations=s[:s.index("impl DialogHostState")].replace("last_tail: Option<DialogTail>","last_tail: Vec<u8>")
    press=s[s.index("/// Classify how"):s.index("pub fn classify_press")]
    host=s[s.index("impl crate::Session"):s.index("    pub(crate) fn apply_dialog_commands")]
    host+=s[s.index("    pub(crate) fn post_native_dialog_event"):s.index("    pub(crate) fn try_press_dialog")]
    host+=s[s.index("    pub fn close_dialog_and_notify"):s.index("    pub fn request_close_dialog")]+"}\n"
    host="\n".join(line for line in host.splitlines() if not line.lstrip().startswith("///"))+"\n"
    p.write_text(declarations+press+loan(oracle)+(oracle/"adapter/dialogs.rs").read_text()+host+
                 (oracle/"adapter/commands.rs").read_text())
    boundary=("exact_android","ah_dialog_boundaries")
    sheets=("dialogs","closed_dialogs_stay_hidden")
    actions=("dialogs","imperative_show_modal_close_delivers")
    return {
        "ah_dialogs_decode_dialog_tail_prefix":("0",*boundary),
        "ah_dialogs_decode_dialog_tail":("0",*boundary),
        "ah_dialogs_is_open":("false",*boundary),
        "ah_dialogs_open_ids":("0",*boundary),
        "ah_dialogs_clear_cache":("false",*boundary),
        "ah_dg_blocks":("false",*boundary),
        "ah_dg_pending":("false",*boundary),
        "ah_dialogs_is_commanded_dialog":("true",*boundary),
        "ah_dialogs_open_dialog":("0",*sheets),
        "ah_dialogs_close_dialog":("0",*boundary),
        "ah_dialogs_reconcile":("0",*boundary),
        "ah_dialogs_classify_press":("0",*sheets),
        "ah_dg_roots":("false",*sheets),
        "ah_dialogs_encode_dialog_tail":("0",*sheets),
        "ah_dg_command":("0",*sheets),
        "ah_dg_pressed":("0",*sheets),
        "ah_dialogs_request_close_dialog":("0",*sheets),
        "ah_dg_decision":("false",*sheets),
        "ah_dialogs_activate_dialog_action":("0",*actions),
        "ah_dialogs_close_dialog_and_notify":("false",*actions),
        "ah_dialogs_dismiss_dialog":("0",*sheets),
    }
