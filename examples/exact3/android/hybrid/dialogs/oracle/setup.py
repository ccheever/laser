TARGETS=["--lib","--test","dialogs","--test","defect_dropped_back_or_dismissal_focus"]
WASM_TEST_FLAGS=["--wasm-ld-arg=-zstack-size=524288"]
NAMES=["decode_dialog_tail_prefix","decode_dialog_tail","is_open","open_ids","has_pending_open",
       "open_dialog","close_dialog","reconcile","classify_press","update_hidden_roots",
       "encode_dialog_tail","blocks_background_node","clear_cache","is_commanded_dialog"]

def extra(pkg,oracle):
    with (pkg/"src/dialogs.rs").open("a") as out:
        tests=(oracle/"boundaries.rs").read_text()
        if 'pub(crate) struct Open {' in (pkg/"src/dialogs.rs").read_text():
            tests=tests.replace("s.hidden_roots.insert(6);","s.hidden_roots.publish(&[6],&[1]);")
            tests=tests.replace("s.open = vec![(4, 1), (3, 2), (7, 4)];","s.open.publish(&[4,1,3,2,7,4],0);")
            tests=tests.replace("s.deferred_invokers = vec![PendingInvokerTransition { target, command }];",
                                "s.deferred_invokers = Invokers::default(); s.deferred_invokers.push(PendingInvokerTransition { target, command });")
        out.write("\n"+tests+"\n"+(oracle/"turn_test.rs").read_text())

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
    declarations=s[:s.index("impl DialogHostState")].replace("last_tail: Option<DialogTail>","last_tail: Frame")
    press=s[s.index("/// Classify how"):s.index("pub fn classify_press")]
    host=(oracle/"adapter/turn.rs").read_text()
    declarations=declarations.replace("hidden_roots: BTreeSet<u32>","hidden_roots: Roots")
    declarations=declarations.replace("closed_in_pending_turn: BTreeSet<u32>","closed_in_pending_turn: Marks")
    declarations=declarations.replace("open: Vec<(u32, u32)>","open: Open")
    declarations=declarations.replace("deferred_invokers: Vec<PendingInvokerTransition>","deferred_invokers: Invokers")
    loans=loan(oracle)
    loans=loans[:loans.index("pub fn stack(")]+"""pub fn stack(v: &Open)->Vec<u32>{v.pairs().to_vec()}
"""+loans[loans.index("pub fn queue("):]
    loans=loans[:loans.index("pub fn queue(")]+"""pub fn queue(st: &DialogHostState)->Vec<u32>{st.deferred_invokers.pairs().to_vec()}
"""+loans[loans.index("pub fn commanded("):]
    loans=loans.replace("let order: BTreeSet<_> = s.all_reading_order().into_iter().collect();","let order=Roots::reading(&s.all_reading_order());")
    loans=loans.replace("let mut ids = order.clone();","let mut ids=order.ids();")
    loans=loans.replace("st.hidden_roots.iter().copied()","st.hidden_roots.ids()").replace("ids.insert(","ids.push(")
    loans=loans.replace("x[0] = ids.len()", "let ids=Roots::ordered(&ids); x[0] = ids.len()")
    banks=(oracle.parents[1]/"shared/oracle/live.rs").read_text()+(oracle/"adapter/banks.rs").read_text()
    p.write_text(declarations+press+loans+banks+(oracle/"adapter/invokers.rs").read_text()+(oracle.parents[1]/"shared/oracle/buffer.rs").read_text()+(oracle/"adapter/open.rs").read_text()+(oracle/"adapter/dialogs.rs").read_text()+host+
                 (oracle/"adapter/commands.rs").read_text())
    boundary=("exact_android","ah_dialog_boundaries")
    sheets=("dialogs","closed_dialogs_stay_hidden")
    actions=("dialogs","imperative_show_modal_close_delivers")
    marks=("exact_android","ah_turn_clock_and_marks")
    return {
        "ah_live_reset":("false",*boundary),
        "ah_live_publish":("false",*boundary),
        "ah_live_index":("u64::MAX",*boundary),
        "ah_live_has":("false",*boundary),
        "ah_index_reset":("false",*boundary),
        "ah_index_set":("u64::MAX",*marks),
        "ah_index_get":("u64::MAX",*marks),
        "ah_dg_post":("0",*actions),
        "ah_dg_tick":("0",*marks),
        "ah_dg_finish":("0",*marks),
        "ah_dg_suppressed":("false","dialogs","imperative_close_in_show_modal_press"),
        "ah_dg_capacity":("u64::MAX",*sheets),
        "ah_dialogs_decode_dialog_tail_prefix":("0",*boundary),
        "ah_dialogs_decode_dialog_tail":("0",*boundary),
        "ah_buffer_begin":("false",*boundary),
        "ah_buffer_view":("u64::MAX",*boundary),
        "ah_buffer_write":("false",*sheets),
        "ah_buffer_reserve":("u64::MAX",*sheets),
        "ah_invoker_view":("0",*boundary),
        "ah_invoker_defer":("0",*boundary),
        "ah_invoker_detach":("0",*sheets),
        "ah_modal_view":("0",*sheets),
        "ah_modal_publish":("0",*sheets),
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

CHANGES=[
    ("if reply!=1: return 0","if reply==1: return 0"),
    ("if now>last: return now","if now<last: return now"),
    ("if enabled: return 7","if enabled: return 6"),
    ("return enabled and marked","return enabled or marked"),
    ("let bytes=12+as_u64(data)","let bytes=11+as_u64(data)"),
    ("0x45584447","0x45584446"),
    ("if dst[0]!=s.len: return 0","if dst[0]>s.len: return 0"),
    ("if s[p+11]!=0","if s[p+11]==1"),
    ("if command==6 and not ah_dialogs_is_open","if command==6 and ah_dialogs_is_open"),
    ("if part==4 and commanded!=0","if part==3 and commanded!=0"),
    ("if 2*i==pos: continue","if 2*i!=pos: continue"),
    ("let j=pairs.len-2*i-2","let j=pos+2*i"),
    ("live[at+1]!=pairs[2*i+1]","live[at+1]==pairs[2*i+1]"),
    ("if table!=x[16]:\n\t\t\tdst","if table==x[16]:\n\t\t\tdst"),
    ("if x[p+14]!=0: return true","if x[p+14]!=0: return false"),
    ("if compare and p==prev","if compare and p==0"),
    ("if id!=root and x[a+6]!=0","if id!=root and x[a+6]==0"),
    ("dst[p]=10","dst[p]=32"),
    ("if deferred and blocked","if deferred or blocked"),
    ("if not accepted: return 1","if not accepted: return 0"),
    ("if closedby==0: return 1","if closedby==0: return 2"),
    ("generation==expected and allowed!=0","generation==expected and allowed==0"),
    ("if light:","if not light:"),
]
