//! @ref LLP 0046.044#a-bounded-hardware-trial — ordinary preflight
//! prevents bad inputs from ever reaching the native adapter. These
//! fixed, private probes provide shorter extents over real storage.
use super::*;
use laser_pilot::region::Region;

#[path = "writer_tests.rs"]
mod writer_tests;
#[path = "event_tests.rs"]
mod event_tests;
#[path = "procedure_tests.rs"]
mod procedure_tests;
#[path = "rows_tests.rs"]
mod rows_tests;

const PORTABLE: &str = r#"fn pair(edit xs:Slice[u64], i:u64)->u64:
  facets no_gc, fuel
  if i!=0 or xs.len<3: return 0
  let a=xs[0]
  xs[0]=xs[1]
  xs[1]=a
  return a
"#;
const GRAPH: &str = r#"machine arm64 pair:
  bind x0=base(xs)
  bind x1=i
  returns x7
  start:
    cmp w1,w1
    add x2,x0,x1,lsl #3
    ldp x3,x4,[x2]
    b.ne bad
    stp x4,x3,[x2],#24
    ldp x5,x6,[x2,#-16]!
    b.lo bad
    orr x7,x3,x3
    ret
  bad:
    mov x7,#0
    ret
"#;
const PROBE: &str = r#"
static void probe(uint64_t n,uint64_t extent,uint64_t index,int status,int changed){
    uint64_t a[4100]={17,23,3,7,11,5,99,71};
    uint64_t trace[16]={0};
    frame.bounds[0][0]=frame.reg[0][0]=(uintptr_t)&a[2];
    frame.bounds[0][1]=frame.bounds[0][0]+extent;
    frame.reg[1][0]=index;
    frame.reg[7][0]=41;
    if(laser_trial(&frame,n,trace)!=status) fail("wrong status");
    if(!status && frame.reg[7][0]!=3) fail("flags or result");
    if(status && frame.reg[7][0]!=41) fail("published a rejected result");
    if(status==1 && frame.remaining!=0) fail("unspent allowance");
    if(a[0]!=17 || a[1]!=23 || a[2]!=(changed?7:3) || a[3]!=(changed?3:7)
        || a[4]!=11 || a[5]!=5 || a[6]!=99 || a[7]!=71) fail("wrong store prefix");
    if(status!=2) for(size_t j=0;j<n;j++) if((trace[j]&65535)!=j) fail("wrong prefix");
}
int main(void){
    linked();
"#;

fn build_run(graph: &str, replace: Option<(&str, &str)>, probes: &str) -> Result<String, String> {
    let (beam, _) = laser_syntax::compact::lower_selection(PORTABLE).unwrap();
    let module = laser_ir::elaborate_k("region", &beam, &[], None).0;
    let mut g = Region::parse(&module, graph).unwrap();
    if graph == GRAPH {
        assert_eq!(g.trial_sample("[3,7,11] 0 => 3 [7,3,11]").unwrap().steps, 9);
    }
    let test = g.arm64_trial().unwrap();
    let mut asm = test.assembly;
    if let Some((old, new)) = replace {
        assert!(asm.contains(old));
        asm = asm.replacen(old, new, 1);
    }
    let stub = test.driver.split_once("int main(void)").unwrap().0;
    let tmp = Scratch::new().unwrap();
    fs::write(
        tmp.0.join("test.c"),
        format!("{stub}{PROBE}{probes}\nreturn 0;\n}}\n"),
    )
    .unwrap();
    fs::write(tmp.0.join("test.s"), asm).unwrap();
    assert!(
        Command::new("clang")
            .current_dir(&tmp.0)
            .args(["-std=c11", "-O2", "test.c", "test.s", "-o", "probe"])
            .status()
            .unwrap()
            .success()
    );
    with_input(
        &tmp.0.join("probe"),
        Duration::from_secs(10),
        std::process::Stdio::null(),
    )
}

#[test]
fn all_prefixes_and_checked_pair_writeback() {
    build_run(
        GRAPH,
        None,
        r#"
        for(int n=0;n<=9;n++) probe(n,32,0,n<9,n>4);
        probe(9,7,0,2,0);
        probe(9,15,0,2,0);
        probe(9,23,0,2,0);
        probe(9,24,0,0,1);
        probe(9,32,UINT64_C(1)<<61,2,0);
        probe(9,32,4,2,0);
        probe(9,32,5,2,0);
    "#,
    )
    .unwrap();
    let wide = GRAPH.replace("cmp w1,w1", "cmp w1,w1\n    ldr x9,[x0,#32760]");
    build_run(&wide, None, "probe(9,32,0,2,0);").unwrap();
    let pre = GRAPH.replace("[x2],#24", "[x2,#-16]!");
    build_run(&pre, None, "probe(9,32,1,2,0);").unwrap();
    let post = GRAPH.replace("[x2],#24", "[x2],#-8");
    build_run(&post, None, "probe(9,32,0,2,0);").unwrap();
    let offset = GRAPH.replace("[x2],#24", "[x2,#8]");
    build_run(&offset, None, "probe(9,23,0,2,0);").unwrap();
}

#[test]
fn reject_changed_linked_words_before_calling() {
    for pair in [
        ("b.lo Lrange", "b.ls Lrange"),
        ("b.ne Lpc9", "b.ne Lpc10"),
        ("#-16]!", "#-8]!"),
        ("cbz x19,Lempty", "nop"),
        ("msr nzcv,x17", "nop"),
        ("ldr x1, [x16, #1040]", "ldr x1, [x16, #1024]"),
        ("mov x0,x24", "mov x0,x23"),
    ] {
        let message = build_run(GRAPH, Some(pair), "return 1;").unwrap_err();
        assert!(message.contains("linked listing"), "{pair:?}: {message}");
    }
}

#[test]
fn fixed_displacements_at_both_ends() {
    let head = GRAPH.split_once("    cmp w1,w1").unwrap().0;
    let pair = format!(
        "{head}    ldp x3,x4,[x0,#-16]\n    ldp x5,x6,[x0,#-16]\n    add x7,x3,x6\n    ret\n"
    );
    build_run(
        &pair,
        None,
        r#"
        uint64_t trace[4], words[]={42,1,4,5};
        frame.bounds[0][0]=(uintptr_t)&words[1];
        frame.bounds[0][1]=frame.reg[0][0]=(uintptr_t)&words[3];
        if(laser_trial(&frame,4,trace) || frame.reg[7][0]!=5) fail("backwards fixed access");
        if(trace[0]!=(16ULL<<16) || trace[1]!=((16ULL<<16)|1)) fail("non-updating base changed");
        frame.reg[0][0]=(uintptr_t)&words[2];
        if(laser_trial(&frame,4,trace)!=2) fail("backwards underflow");
    "#,
    )
    .unwrap();
    let single = format!("{head}    ldr x7,[x0,#32760]\n    ret\n");
    build_run(
        &single,
        None,
        r#"
        uint64_t trace[2], words[4096]={0};
        words[4095]=123456;
        frame.bounds[0][0]=frame.reg[0][0]=(uintptr_t)words;
        frame.bounds[0][1]=(uintptr_t)(words+4096);
        if(laser_trial(&frame,2,trace) || frame.reg[7][0]!=123456) fail("maximum fixed access");
        frame.bounds[0][1]--;
        if(laser_trial(&frame,2,trace)!=2) fail("one byte short");
    "#,
    )
    .unwrap();
}

// @ref LLP 0046.044#check-an-exact-body-at-entry — independently predict
// the required extents of the vector + tail scan. Only the C entry
// checker runs here. There is no linked graph and no machine invocation.
#[test]
fn streaming_entry_uses_each_extent_and_the_physical_low_words() {
    let k = include_str!("../../../../../../examples/ibex3/bytecode/initial.lsrk");
    let graph = include_str!("../../../../../../examples/ibex3/bytecode/initial_vector.lsrm");
    let (beam, _) = laser_syntax::compact::lower_selection(k).unwrap();
    let module = laser_ir::elaborate_k("region", &beam, &[], None).0;
    let (_, trial) = Region::parse(&module, graph)
        .unwrap()
        .exact_candidate()
        .unwrap();
    let stub = trial.driver.split_once("int main(void)").unwrap().0;
    let probes = r#"
int main(void){
    for(uint64_t n=0;n<132;++n){
        for(int i=0;i<3;i++){
            frame.bounds[i][0]=frame.reg[i][0]=8192;
            frame.bounds[i][1]=8192+8*n;
            frame.reg[3+i][0]=poison(n);
        }
        frame.reg[6][0]=poison(n/4);
        if(entry()!=-1) fail("exact fit");
        for(int i=0;i<3;i++){
            if(n){
                frame.bounds[i][1]--;
                if(entry()!=2*i+1) fail("one byte short");
                frame.bounds[i][1]++;
            }
            frame.reg[i][0]--;
            if(entry()!=2*i) fail("below start");
            frame.reg[i][0]++;
        }
        frame.reg[6][0]=poison(n/4+1);
        if(entry()!=1) fail("group count");
        frame.reg[4][0]=poison(n+1);
        if(entry()!=-1) fail("length exit");
    }
    for(int i=0;i<3;i++){
        frame.reg[3+i][0]=poison(UINT32_MAX);
        frame.bounds[i][1]=8192+8ULL*UINT32_MAX;
    }
    frame.reg[6][0]=poison(UINT32_MAX/4);
    if(entry()!=32) fail("step budget overflow");
    return 0;
}
"#;
    check_entry(stub, probes);
}

// @ref LLP 0046.044.001#complete-a-traversal-before-reloading-a-field
// Probe the generated C directly, including inconsistent inputs the
// actual loader would never construct. Never execute the proposed body.
#[test]
fn a_field_traversal_counts_debits_and_requires_both_roots() {
    let k = include_str!("../../../../../../examples/ibex3/bytecode/handlers.lsrk");
    let graph = include_str!("../../../../../../examples/ibex3/bytecode/handlers.lsrm");
    let (beam, _) = laser_syntax::compact::lower_selection(k).unwrap();
    let module = laser_ir::elaborate_k("region", &beam, &[], None).0;
    let (_, trial) = Region::parse(&module, graph)
        .unwrap()
        .exact_candidate()
        .unwrap();
    let stub = trial.driver.split_once("int main(void)").unwrap().0;
    let setup = r#"
static void prepare(uint64_t words){
    frame.bounds[0][0]=frame.reg[0][0]=frame.reg[1][0]=4096;
    frame.bounds[0][1]=4096+(arg[0]=4*words);
    frame.reg[2][0]=frame.reg[3][0]=poison(words);
    frame.bounds[1][0]=frame.reg[4][0]=8192;
    frame.bounds[1][1]=8192+(arg[1]=64);
    frame.reg[7][0]=poison(8);
}
"#;
    check_entry(
        stub,
        &format!(
            "{setup}{}",
            r#"
int main(void){
    for(uint64_t n=0;n<=130;n+=2){
        prepare(n);
        if(entry()!=-1) fail("complete records");
        for(int r=0;r<2;r++){
            frame.reg[r][0]+=4;
            if(entry()!=36) fail("wrong field origin");
            frame.reg[r][0]-=4;
        }
        if(n){
            frame.reg[2][0]=poison(n-2);
            if(entry()!=36) fail("unvalidated suffix");
        }
    }
    prepare(UINT32_MAX-1);
    if(entry()!=32) fail("widening");
    prepare(2);
    frame.reg[2][0]=poison(0x80000002u);
    if(entry()!=36) fail("wrapped extent");
    return 0;
}
"#
        ),
    );
    // Two words and one debit must cover eight bytes, never four.
    let short = stub.replace("(__int128)c2*8", "(__int128)c2*4");
    assert_ne!(stub, short);
    check_entry(
        &short,
        &format!("{setup}\nint main(void){{prepare(2);return entry()!=36;}}"),
    );
}

fn check_entry(stub: &str, probes: &str) {
    let tmp = Scratch::new().unwrap();
    fs::write(tmp.0.join("entry.c"), format!("{stub}\n{probes}")).unwrap();
    assert!(
        Command::new("clang")
            .current_dir(&tmp.0)
            .args(["-std=c11", "-O2", "entry.c", "-o", "entry"])
            .status()
            .unwrap()
            .success()
    );
    assert!(
        Command::new(tmp.0.join("entry"))
            .status()
            .unwrap()
            .success()
    );
}

// @ref LLP 0046.044.003#limit-revision — compare the independent
// inequality directly against generated C. Never run a solver here.
#[test]
fn nested_limits_check_products_before_narrowing_and_cover_exits() {
    let k = include_str!("../../../../../../examples/ibex3/bytecode/carry.lsrk");
    let graph = include_str!("../../../../../../examples/ibex3/bytecode/solver_indexed.lsrm");
    let (beam, _) = laser_syntax::compact::lower_selection(k).unwrap();
    let module = laser_ir::elaborate_k("region", &beam, &[], None).0;
    let g = Region::parse(&module, graph).unwrap();
    let setup = r#"
static void prepare(uint64_t rows, uint64_t edges, uint64_t passes){
    for(int i=0;i<6;i++){
        frame.bounds[i][0]=frame.reg[i][0]=4096ULL*(i+1);
        arg[i]=(i==0 ? 16*rows : i==1 ? 8*edges : 32*rows);
        frame.bounds[i][1]=frame.bounds[i][0]+arg[i];
    }
    frame.reg[6][0]=passes;
    frame.reg[7][0]=poison(4*rows);
    frame.reg[15][0]=poison(2*edges);
    for(int i=9;i<=12;i++) frame.reg[i][0]=poison(4*rows);
}
int main(void){
    // @ref LLP 0046.044.004#avoid-a-redundant-scan — exercise
    // every shape in the shortcut and sample the linear pass term
    // at both endpoints and one interior position.
    if (STATIC_LIMIT==10000000) {
        for (uint64_t r=0;r<=1024;r++) for (uint64_t e=0;e<=1024;e++) {
            uint64_t limits[]={0, (r+2)/2, r+2};
            for (int j=0;j<3;j++) {
                uint64_t p=limits[j], cost=42+41*r+9*e+p*r*(61+30*e);
                prepare(r,e,p);
                if (entry()!=(cost>STATIC_LIMIT ? 32 : -1) || demand!=cost)
                    fail("shortcut charge");
            }
        }
    }
    prepare(1,1,2);
    if(entry()!=(STATIC_LIMIT<274 ? 32 : -1) || demand!=274) fail("two passes");
    prepare(1,1,UINT64_MAX);
    if(entry()!=(STATIC_LIMIT<193 ? 32 : -1) || demand!=193) fail("early exit");
    prepare(1,1,UINT64_MAX-1);
    if(entry()!=32 || demand<=UINT64_MAX) fail("wide total");
    prepare(2,1,UINT64_MAX-1);
    if(entry()!=32) fail("wide parent");
    prepare(1ULL<<29,1ULL<<30,1ULL<<35);
    if(entry()!=32) fail("wide product");
    prepare(1024,256,1ULL<<19);
    if(entry()!=(STATIC_LIMIT<4398046511104ULL ? 32 : -1)) fail("envelope");
    return 0;
}
"#;
    let mut previous = None;
    for ceiling in [192, 193, 273, 274, LIMIT, MAX_STATIC_STEPS] {
        let (proof, t) = g.exact_candidate_with_limit(ceiling).unwrap();
        check_entry(t.driver.split_once("int main(void)").unwrap().0, setup);
        let identity = (proof, t.words);
        assert_eq!(previous.get_or_insert(identity.clone()), &identity);
    }
}

#[test]
fn exact_ceiling_is_explicit_finite_and_test_only() {
    let parse = |s: &str| options(&s.split_whitespace().map(str::to_owned).collect::<Vec<_>>());
    assert_eq!(parse("--exact-body"), Some((false, Some(LIMIT), None)));
    assert_eq!(
        parse("--exact-step-limit 77 --json --exact-body"),
        Some((true, Some(77), None))
    );
    for bad in [
        "--caller run",
        "--exact-body --caller",
        "--exact-body --caller run --caller run",
        "--exact-body --caller run --exact-step-limit 10000001",
        "--exact-step-limit 8",
        "--exact-body --exact-step-limit",
        "--exact-body --exact-step-limit 0",
        "--exact-body --exact-step-limit 4398046511105",
        "--exact-body --exact-step-limit 18446744073709551616",
        "--exact-body --exact-step-limit 3 --exact-step-limit 4",
        "--exact-body --exact-body",
    ] {
        assert_eq!(parse(bad), None, "{bad}");
    }
}
include!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../examples/ibex3/bytecode/caller_bench.rs"
));

// @ref LLP 0046.044.004#review-revision — give both read views
// identical bytes even though they belong to distinct outer roots.
#[test]
fn live_call_rejects_a_different_root_or_a_write_outside_the_loan() {
    let src = concat!(
        include_str!("../../../../../../examples/direct/holdouts/swaps.lsrk"),
        include_str!("../../../../../../examples/direct/holdouts/twice.lsrk")
    );
    let code = include_str!("../../../../../../examples/direct/holdouts/swaps.lsrm");
    let (beam, _) = laser_syntax::compact::lower_selection(src).unwrap();
    let module = laser_ir::elaborate_k("region", &beam, &[], None).0;
    let mut region = Region::parse(&module, code).unwrap();
    let sample = region
        .caller_sample("twice", "[35,2,8] [9,0,1] [9,0,1] 3 => 33 [35,2,8]")
        .unwrap();
    assert_eq!(sample.calls, 2);
    let caller = laser_emit_c::emit::emit_region_caller(&module, "twice", "swaps").unwrap();
    let check = |old: &str, new: &str, why: &str| {
        let dir = Scratch::new().unwrap();
        let input = dir.0.join("cases");
        let mut bytes = 1u64.to_le_bytes().to_vec();
        bytes.extend_from_slice(&sample.bytes);
        fs::write(&input, bytes).unwrap();
        let mut trial = region.guarded_caller("twice").unwrap();
        assert_eq!(trial.driver.matches(old).count(), 1);
        trial.driver = trial.driver.replace(old, new);
        let error = execute(&dir, &trial, &input, 1, sample.steps, Some(&caller))
            .unwrap_err()
            .to_string();
        assert!(error.contains(why), "{error}");
    };
    check(
        "uint64_t j=number(), offset=number(), w=width[i];",
        "uint64_t j=number(), offset=number(), w=width[i]; if (j==1) j=2;",
        "loan origin or offset",
    );
    check(
        "    invoke(n);",
        "    invoke(n); ((uint64_t*)roots[0])[0]^=1;",
        "edit outside loan",
    );
    check(
        "    remaining=number();",
        "    remaining=number()-1;",
        "call 2, hardware case 1: unexpected region call",
    );
    check(
        "    remaining=number();",
        "    remaining=number()+1;",
        "missing region call",
    );
    check(
        "    arg[i]=width[i] ? values[i]*width[i] : values[i];",
        "    arg[i]=width[i] ? values[i]*width[i] : values[i]; if (i==0) ++arg[i];",
        "call argument",
    );
}

#[test]
fn caller_accepts_overlapping_reads_through_nested_tails() {
    let src = concat!(
        include_str!("../../../../../../examples/ibex3/bytecode/initial.lsrk"),
        r#"
fn shared(xs:Slice[u64])->u64:
  facets no_gc, fuel
  let part=xs.tail(1)
  let rest=part.tail(1)
  return initial(uses:rest,incoming:rest,after:rest)
"#
    );
    let code = include_str!("../../../../../../examples/ibex3/bytecode/initial.lsrm");
    let (beam, _) = laser_syntax::compact::lower_selection(src).unwrap();
    let module = laser_ir::elaborate_k("region", &beam, &[], None).0;
    let mut region = Region::parse(&module, code).unwrap();
    let caller = laser_emit_c::emit::emit_region_caller(&module, "shared", "initial").unwrap();
    let trial = region.guarded_caller("shared").unwrap();
    let dir = Scratch::new().unwrap();
    let input = dir.0.join("cases");
    let mut bytes = 2u64.to_le_bytes().to_vec();
    let mut steps = 0;
    for case in ["[3,5,0,0] => 0", "[3,5] => 0"] {
        let sample = region.caller_sample("shared", case).unwrap();
        bytes.extend(sample.bytes);
        steps += sample.steps;
    }
    fs::write(&input, bytes).unwrap();
    execute(&dir, &trial, &input, 2, steps, Some(&caller)).unwrap();
}

#[test]
fn caller_refuses_recursive_and_ambiguous_replacements() {
    let src = r#"fn count(x:u64)->u64:
  facets no_gc, fuel
  if x==0: return 0
  return count(x:x-1)

fn begin(x:u64)->u64:
  facets no_gc, fuel
  return count(x:x)
"#;
    let (beam, _) = laser_syntax::compact::lower_selection(src).unwrap();
    let mut module = laser_ir::elaborate_k("region", &beam, &[], None).0;
    let check = |m: &laser_ir::IrModule| {
        laser_emit_c::emit::emit_region_caller(m, "begin", "count").unwrap_err()
    };
    assert_eq!(check(&module), "recursive region call");
    module.functions[1].name = module.functions[0].name.clone();
    assert_eq!(check(&module), "ambiguous region test function");
}

// @ref LLP 0046.044.005#review-revision — change only the private
// test apparatus. Test before entry even when the result is unchanged.
#[test]
fn direct_registers_check_even_unused_bindings_and_link_targets() {
    let src = include_str!("../../../../../../examples/direct/holdouts/pressure.lsrk");
    let code = include_str!("../../../../../../examples/direct/holdouts/pressure.lsrm");
    let cases = include_str!("../../../../../../examples/direct/holdouts/pressure.cases");
    let (beam, _) = laser_syntax::compact::lower_selection(src).unwrap();
    let module = laser_ir::elaborate_k("region", &beam, &[], None).0;
    let mut region = Region::parse(&module, code).unwrap();
    let caller = laser_emit_c::emit::emit_region_caller(&module, "load_all", "mix").unwrap();
    let dir = Scratch::new().unwrap();
    let input = dir.0.join("cases");
    let mut bytes = 2u64.to_le_bytes().to_vec();
    let mut steps = 0;
    for line in cases.lines() {
        let sample = region.caller_sample("load_all", line).unwrap();
        steps += sample.steps;
        bytes.extend(sample.bytes);
    }
    fs::write(&input, bytes).unwrap();
    let (proof, candidate) = region.direct_caller("load_all", LIMIT).unwrap();
    let (other, framed) = region.exact_caller("load_all", LIMIT).unwrap();
    assert_eq!(proof, other);
    assert_eq!(candidate.words.len(), 5);
    assert!(framed.words.ends_with(&candidate.words));
    replay_certificate(&dir, &proof).unwrap();
    execute(&dir, &candidate, &input, 2, steps, Some(&caller)).unwrap();
    let check = |old: &str, new: &str, why: &str| {
        let (_, mut t) = region.direct_caller("load_all", LIMIT).unwrap();
        let s = if t.driver.contains(old) {
            &mut t.driver
        } else {
            &mut t.assembly
        };
        assert_eq!(s.matches(old).count(), 1, "{old}");
        *s = s.replace(old, new);
        let run = Scratch::new().unwrap();
        let actual = execute(&run, &t, &input, 2, steps, Some(&caller))
            .unwrap_err()
            .to_string();
        assert!(actual.contains(why), "{actual}");
    };
    let entry = "physical register at entry";
    check("a4=poison(v[4])", "a4=v[4]", entry);
    check("a6=poison(v[6]/1u)", "a6=poison(v[6]*8)", entry);
    check("a7=v[1]", "a7=v[2]", entry);
    check("a16=(Pair){v[0],v[1]}", "a16=(Pair){v[1],v[0]}", entry);
    check("a1=(uintptr_t)p[6]+v[4]*8ULL", "a1=(uintptr_t)p[6]", entry);
    check(
        "bl _laser_trial",
        "bl _laser_leave",
        "direct branch destination",
    );
    check(
        "bl _laser_enter",
        "bl _laser_leave",
        "direct branch destination",
    );
    check(
        "bl _laser_leave",
        "bl _laser_enter",
        "direct branch destination",
    );
    check("cbz x16,1f", "cbnz x16,1f", "direct observer condition");
    check("cbz x16,2f", "cbnz x16,2f", "direct observer condition");
    check("umov x13, v31.d[1]", "umov x13, v31.d[0]", "linked listing");
    check("result=k15;", "result=k14;", "physical register at return");
    check(
        "str d15,[x16,#1096]",
        "str d15,[x16,#1096]\nmov x17,#1\nstr x17,[x16,#936]",
        "caller state changed",
    );
}

// @ref LLP 0046.044.005#caller-storage — zero K arguments still
// need an addressable C storage object. The caller has a different
// arity and a distinct result register.
#[test]
fn direct_site_does_not_reserve_maximum_arity() {
    let src = r#"fn constant()->u64:
  facets no_gc, fuel
  return 17

fn add(x:u64)->u64:
  facets no_gc, fuel
  let y=constant()
  return x+%y
"#;
    let code = "machine arm64 constant:\n  returns x13\n  start:\n    mov x13,#17\n    ret\n";
    let (beam, _) = laser_syntax::compact::lower_selection(src).unwrap();
    let module = laser_ir::elaborate_k("region", &beam, &[], None).0;
    let mut region = Region::parse(&module, code).unwrap();
    let caller = laser_emit_c::emit::emit_region_caller(&module, "add", "constant").unwrap();
    assert!(caller.contains("values[1]={0}; const void *ptr[1]={0}"));
    let sample = region.caller_sample("add", "10 => 27").unwrap();
    assert_eq!(sample.calls, 1);
    let dir = Scratch::new().unwrap();
    let input = dir.0.join("cases");
    let mut bytes = 1u64.to_le_bytes().to_vec();
    bytes.extend(sample.bytes);
    fs::write(&input, bytes).unwrap();
    let (proof, t) = region.direct_caller("add", LIMIT).unwrap();
    replay_certificate(&dir, &proof).unwrap();
    execute(&dir, &t, &input, 1, sample.steps, Some(&caller)).unwrap();
}

// @ref LLP 0046.040.002.000#review-revision — foreign and trial
// callers must protect immutable inputs before any scratch write.
#[test]
fn validated_entry_rejects_partial_overlap_before_writes() {
    let source = r#"fn enough(xs:Slice[u32])->bool:
  facets no_gc, fuel
  return xs.len>=2

fn pick(xs:Slice[u32])->u32:
  validated enough(xs:)
  facets no_gc, fuel
  return xs[1]

fn run(xs:Slice[u32], edit a, edit b:Slice[u32])->u32:
  facets no_gc, fuel
  if not enough(xs:): return 0
  if a.len<2 or b.len<2: return 0
  a[0]=7
  b[1]=9
  return pick(xs:)
"#;
    let build = |s: &str| {
        let beam = laser_syntax::compact::lower(s).unwrap();
        let m = laser_ir::elaborate_k("checked", &beam, &[], None).0;
        assert!(!m.has_errors(), "{:?}", m.diagnostics);
        m
    };
    let private = build(source);
    let public = build(&source.replace("fn run", "@export_abi\npub fn run"));
    let portable = laser_emit_c::try_emit_module(&public, Default::default()).unwrap();
    let adapter = laser_emit_c::emit::emit_region_caller(&private, "run", "pick").unwrap();
    let probe = r#"
#include <assert.h>
static unsigned calls;
uint64_t laser_inner(const uint64_t *v,const void *const *p) {
    ++calls;
    return ((const uint32_t *)p[0])[1];
}
int main(void) {
    for (int i=0;i<4;++i) {
        uint32_t xs[]={3,5,6}, y[]={10,11,12}, z[]={13,14};
        uint32_t *a=i==0 ? xs : i==1 ? xs+1 : y;
        uint32_t *b=i==2 ? y+1 : z;
#ifdef TRIAL
        uint64_t v[]={2,2,2}, answer=0;
        void *args[]={xs,a,b};
        unsigned status=laser_outer(v,args,&answer);
#else
        uint32_t answer=0;
        unsigned status=laser_run((LaserSliceU32){xs,2},
            (LaserMutSliceU32){a,2},(LaserMutSliceU32){b,2},&answer);
        assert(laser_run((LaserSliceU32){xs,2},(LaserMutSliceU32){y,2},
            (LaserMutSliceU32){z,2},xs+1)==LASER_TRAP_CONTRACT);
#endif
        assert(xs[0]==3 && xs[1]==5 && xs[2]==6);
        if (i<3) {
            assert(status==LASER_TRAP_CONTRACT && !calls);
            assert(y[0]==10 && y[1]==11 && y[2]==12 && z[1]==14);
        } else {
            assert(!status && answer==5 && y[0]==7 && z[1]==9);
#ifdef TRIAL
            assert(calls==1);
#endif
        }
    }
}
"#;
    for c in [portable.c_source, format!("#define TRIAL\n{adapter}")] {
        let dir = Scratch::new().unwrap();
        fs::write(dir.0.join("test.c"), c + probe).unwrap();
        assert!(Command::new("clang").current_dir(&dir.0)
            .args(["-std=c11", "-O3", "test.c", "-o", "probe"])
            .status().unwrap().success());
        assert!(Command::new(dir.0.join("probe")).current_dir(&dir.0)
            .status().unwrap().success());
    }
}

// @ref LLP 0046.044.006#review-revision — entry precedes both
// exact call conventions. Keep the actual invoke and scan. Abort
// if either instrumented stand-in is reached on a late bad word.
#[test]
fn optional_fields_are_rechecked_before_each_exact_invocation() {
    let src = include_str!("../../../../../../examples/direct/linked_pairs.lsrk");
    let text = include_str!("../../../../../../examples/direct/linked_pairs.lsrm");
    let beam = laser_syntax::compact::lower(src).unwrap();
    let m = laser_ir::elaborate_k("pairs", &beam, &[], None).0;
    let g = Region::parse(&m, text).unwrap();
    for direct in [false, true] {
        let (_, trial) = if direct {
            g.direct_caller("digest", LIMIT)
        } else {
            g.exact_caller("digest", LIMIT)
        }
        .unwrap();
        let (setup, tail) = trial
            .driver
            .split_once("#ifdef CALLER\nextern uint64_t laser_probe")
            .unwrap();
        let (invoke, _) = tail.split_once("#define OUTER").unwrap();
        let stub = format!("{setup}\n#ifdef CALLER\nextern uint64_t laser_probe{invoke}")
            .replace("exit(1);", "exit(strcmp(why,\"entry refused\")!=0);")
            .replace("=physical(v,p,1);", "=(abort(),0);")
            .replace("if (TEST_BODY(&frame,0,NULL))", "if ((abort(),0))");
        assert!(stub.contains("int key=entry();"));
        check_entry(
            &stub,
            r#"
int main(void) {
    uint32_t data[]={UINT32_MAX-1,0, 3,UINT32_MAX, 6,2};
    arg[0]=sizeof data;
    frame.bounds[0][0]=(uintptr_t)data;
    frame.bounds[0][1]=(uintptr_t)(data+6);
    bind_frame();
    if (entry()!=-1) return 1;
    frame.reg[0][0]+=4;
    if (entry()<0) return 2;
    bind_frame();
    frame.reg[1][0]=poison(4);
    if (entry()<0) return 3;
    bind_frame();
    data[5]=1;
    if (entry()!=37) return 4;
    data[5]=6;
    if (entry()!=37) return 5;
#ifdef DIRECT
    uint64_t lengths[]={6};
    const void *views[]={data};
    invoke(1,lengths,views);
#else
    invoke(1);
#endif
    return 6;
}
"#,
        );
    }
}

// @ref LLP 0046.044.006#review-revision — replay the same claims
// against changed instructions. The answer oracle is deliberately absent.
#[test]
#[ignore = "requires pinned Lean and checks an exact image with word mutations"]
fn optional_field_proof_rejects_wrong_lanes_scales_and_sentinel_edges() {
    use std::fmt::Write;
    let src = include_str!("../../../../../../examples/direct/linked_pairs.lsrk");
    let text = include_str!("../../../../../../examples/direct/linked_pairs.lsrm");
    let beam = laser_syntax::compact::lower(src).unwrap();
    let m = laser_ir::elaborate_k("pairs", &beam, &[], None).0;
    // Carry the condition across one unrelated instruction.
    let code = text.replace("    b.eq skip", "    mov x5, #0\n    b.eq skip");
    let g = Region::parse(&m, &code).unwrap();
    let (mut proof, _) = g.direct_caller("digest", LIMIT).unwrap();
    let reuse = Region::parse(&m, &code.replace("check fields","reuse fields")).unwrap();
    let (same, _) = reuse.direct_caller("digest", LIMIT).unwrap();
    assert_eq!(same,proof);
    proof.push_str("\nnamespace Laser.RegionCredits\nset_option maxRecDepth 12000\nset_option maxHeartbeats 6000000\n");
    for (old, new) in [
        ("ldp w5, w4", "ldp w4, w5"),
        ("ldp w5, w4, [x3]", "ldp x5, x4, [x3]"),
        ("ldp w5, w4, [x3]", "ldp w5, w4, [x3], #8"),
        ("x0, x2, lsl #2", "x0, x2, lsl #1"),
        ("mov x5, #0", "cmp w4, w1"),
        ("mov x5, #0", "mov x4, #0"),
        ("cmn w4, #1", "cmn w5, #1"),
        ("cmn w4, #1", "cmn w4, #2"),
        ("b.eq skip", "b.ne skip"),
    ] {
        let bad = code.replace(old, new);
        let changed = Region::parse(&m, &bad).unwrap();
        let words: Vec<_> = changed
            .report()
            .instructions
            .iter()
            .map(|s| s.word)
            .collect();
        assert_ne!(
            words,
            g.report()
                .instructions
                .iter()
                .map(|s| s.word)
                .collect::<Vec<_>>()
        );
        writeln!(proof,"example : !(validImage {words:?} views clocks tests indexing graph claims) := by decide +kernel").unwrap();
    }
    proof.push_str("end Laser.RegionCredits\n");
    replay_certificate(&Scratch::new().unwrap(), &proof).unwrap();
}

// @ref LLP 0046.044.007#revision — saving only the most recent
// Boolean, or trusting a pointer across outer calls, fails this case.
#[test]
fn row_evidence_follows_immutable_arguments_and_complete_success() {
    let src = include_str!("../../../../../../examples/direct/linked_pairs.lsrk");
    let code = include_str!("../../../../../../examples/direct/linked_pairs.lsrm")
        .replace("check fields", "reuse fields");
    // Reset and reuse the same cursor after the recognized pass.
    // This second walk establishes no new property of the rows.
    let src = src.replacen("  return true", "  i=0\n  while data.len-i>=2:\n    invariant i<=data.len\n    i=i+2\n  if data.len==6: return false\n  if data.len==8: return data[data.len]==0\n  return true", 1);
    let src = format!(
        "{src}\n{}",
        r#"
fn visit(data:Slice[u32])->u64:
  validated links(data:)
  facets no_gc, fuel
  return gather(data:)

pub fn twice(a,b:Slice[u32], edit result:Slice[u32])->u64:
  facets no_gc, fuel
  if not links(data:a): return 77
  if not links(data:b): return 88
  if result.len!=0: result[0]=42
  return visit(data:a)+%visit(data:a)
"#
    );
    let checked = |s: &str| {
        let beam = laser_syntax::compact::lower(s).unwrap();
        laser_ir::elaborate_k("rows", &beam, &[], None).0
    };
    let m = checked(&src);
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    let mut g = Region::parse(&m, &code).unwrap();
    assert!(g.exact_candidate().is_err());
    let sample = g
        .caller_sample("twice", "[9,2,11,0] [5,0] [0] => 4 [42]")
        .unwrap();
    assert_eq!(sample.calls, 2);
    for s in [
        src.replace(
            "if not links(data:a): return 77",
            "if not links(data:b): return 77",
        ),
        src.replace("visit(data:a)", "visit(data:a.tail(0))"),
        src.replace("visit(data:a)", "visit(data:result)"),
    ] {
        assert!(checked(&s).has_errors(), "{s}");
    }
    let c = laser_emit_c::emit::emit_field_caller(&m, "twice", "gather", g.field_plan()).unwrap();
    let ordinary = laser_emit_c::emit::emit_region_caller(&m, "twice", "gather").unwrap();
    let (_, first) = g.exact_caller("twice", LIMIT).unwrap();
    let (_, second) = g.direct_caller("twice", LIMIT).unwrap();
    let id = field_link(&first, &c).unwrap();
    assert!(field_link(&second, &ordinary).is_err());
    assert_ne!(id, field_link(&second, &c).unwrap());
    for test in [&first, &second] {
        assert!(test.driver.contains("return 37;"));
        assert!(!test.driver.contains("uint32_t field;"));
    }
    // Distinct assembly, convention or caller must actually fail
    // to link, even if every high-level parameter has the same type.
    let alternative = code.replace("    b.eq skip", "    mov x5, #0\n    b.eq skip");
    let other = Region::parse(&m, &alternative)
        .unwrap()
        .direct_caller("twice", LIMIT)
        .unwrap()
        .1;
    let second_key = field_link(&second, &c).unwrap();
    let direct_caller = format!("{second_key}{c}");
    let dir = Scratch::new().unwrap();
    let link = |body: &Trial, unit: &str, success: bool| {
        let key = field_link(body, &c).unwrap();
        fs::write(dir.0.join("trial.c"), format!("{key}{}", body.driver)).unwrap();
        fs::write(dir.0.join("trial.s"), &body.assembly).unwrap();
        fs::write(dir.0.join("caller.c"), unit).unwrap();
        let result = Command::new("clang")
            .current_dir(&dir.0)
            .args([
                "-std=c11",
                "-O2",
                "-mno-red-zone",
                "caller.c",
                "trial.c",
                "trial.s",
                "-o",
                "trial",
            ])
            .output()
            .unwrap();
        let err = String::from_utf8_lossy(&result.stderr);
        assert_eq!(result.status.success(), success, "{err}");
        if !success {
            assert!(
                err.contains(if unit == ordinary {
                    "_laser_inner"
                } else {
                    "_laser_rows_"
                }),
                "{err}"
            );
        }
    };
    link(&second, &direct_caller, true);
    link(&first, &direct_caller, false);
    link(&second, &ordinary, false);
    link(&other, &direct_caller, false);
    let shifted = checked(&src.replacen("let link=data[i+1]", "let link=data[i]", 1));
    assert!(
        laser_emit_c::emit::emit_field_caller(&shifted, "twice", "gather", g.field_plan()).is_err()
    );
    let inner = r#"
static unsigned calls;
static const void *a0;
uint64_t laser_inner(const uint64_t *lengths,const void *const *ptr){
    if(ptr[0]!=a0 || lengths[0]!=4) __builtin_trap();
    ++calls;
    return 2;
}
int main(void){
    uint32_t a[]={9,2,11,0}, b[]={5,0}, out[]={0};
    a0=a;
    uint64_t n[]={4,2,1},answer=0;
    void *p[]={a,b,out};
    if(laser_outer(n,p,&answer)||answer!=4||calls!=2||out[0]!=42)return 1;
    a[3]=4;
    if(laser_outer(n,p,&answer)||answer!=77||calls!=2)return 2;
    a[3]=0;b[1]=1;
    if(laser_outer(n,p,&answer)||answer!=88||calls!=2)return 3;
    b[1]=0;p[2]=a+1;
    if(laser_outer(n,p,&answer)!=LASER_TRAP_CONTRACT||a[1]!=2||calls!=2)return 4;
    return 0;
}
"#;
    check_entry(&format!("{id}{c}"), inner);
    // Force a missed observation or a changed final field *after* the
    // K check. The independent observation must reject true in both.
    let check = "laser_covered = (laser_covered ==";
    assert_eq!(c.matches(check).count(), 1);
    for effect in [
        "if (laser_covered != 2)",
        "if (laser_covered == 2) ((uint32_t *)l_0.ptr)[3]=4;",
    ] {
        let damaged = c.replace(check, &format!("{effect} {check}"));
        check_entry(
            &format!("{id}{damaged}"),
            r#"
uint64_t laser_inner(const uint64_t *n,const void *const *p){__builtin_trap();}
int main(void){
    uint32_t a[]={9,2,11,0,13,0,15,0}, b[]={5,0}, out[]={0};
    uint64_t n[]={4,2,1},answer=0;
    void *p[]={a,b,out};
    if(laser_outer(n,p,&answer)!=LASER_TRAP_CONTRACT||out[0]!=0)return 1;
    // K false and a subsequent K trap take priority over a bad audit.
    a[3]=0;n[0]=6;
    if(laser_outer(n,p,&answer)||answer!=77||out[0]!=0)return 2;
    a[3]=0;n[0]=8;
    return laser_outer(n,p,&answer)!=LASER_TRAP_BOUNDS||out[0]!=0;
}
"#,
        );
    }
}

#[path = "vector_tests.rs"]
mod vector_tests;
