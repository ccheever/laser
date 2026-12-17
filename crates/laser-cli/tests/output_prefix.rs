//! @ref LLP 0036.003#revised-boundary — exercise the real generated pair,
//! including programs whose counts cannot be trusted by Rust.
use std::{fs, path::Path, process::Command};

const SOURCE: &str = "@export_abi
fn encode(src: Slice[u8], edit dst: Slice[u64]) -> u32:
  facets no_gc, fuel
  certify no_alloc
  if src.len==0: return 0
  let mode=as_u32(src[0])
  if mode==1:
    dst[1]=12
    return 2
  if mode==2: return 1
  if mode==3:
    dst[dst.len]=7
    return 1
  dst[0]=as_u64(mode)
  if mode==4:
    dst[0]=99
    return 1
  if mode==5: return 0
  if mode==6:
    dst[1]=as_u64(mode+4294967295)
    return 2
  if mode==7:
    dst[1]=8
    return 1
  if mode==12:
    dst[1]=8
    dst[0]=9
    return 3
  if mode==13:
    dst[4294967295]=7
    return 2
  for i in 1..<src.len:
    dst[i]=as_u64(src[i])
  return src.len
";

const DRIVER: &str = r#"
fn main() {
    use LaserError::*;
    let mut v = Vec::with_capacity(5);
    v.extend([99, 88]);
    for slot in v.spare_capacity_mut() { slot.write(u64::MAX); }
    let ptr = v.as_ptr();
    assert_eq!(encode_append(&[], &mut v, 0), Ok(0));
    assert_eq!(encode_append(&[8], &mut v, 0), Err(BoundsTrap));
    assert_eq!(encode_append(&[8,9], &mut v, 1), Err(BoundsTrap));
    for (mode, expected) in [
        (1, Err(ContractViolation)), (2, Err(ContractViolation)), (3, Err(BoundsTrap)),
        (4, Err(ContractViolation)), (5, Ok(0)), (6, Err(OverflowTrap)),
        (7, Err(ContractViolation)), (12, Err(ContractViolation)), (13, Err(BoundsTrap))
    ] {
        assert_eq!(encode_append(&[mode], &mut v, 3), expected, "mode {mode}");
        assert_eq!(v, [99,88]);
    }
    let too_many = v.capacity() - v.len() + 1;
    assert_eq!(encode_append(&[8], &mut v, too_many), Err(BoundsTrap));
    #[cfg(target_pointer_width="64")]
    assert_eq!(encode_append(&[8], &mut v, usize::MAX), Err(OverflowTrap));
    assert_eq!(encode_append(&[8,9,10], &mut v, 3), Ok(3));
    assert_eq!(v.as_ptr(), ptr);
    assert_eq!(v, [99,88,8,9,10]);
    let mut moved = Vec::with_capacity(7);
    moved.extend_from_slice(&v);
    assert_ne!(moved.as_ptr(), ptr);
    assert_eq!(encode_append(&[11], &mut moved, 2), Ok(1));
    assert_eq!(moved, [99,88,8,9,10,11]);
    let mut ordinary = [55;4];
    assert_eq!(encode(&[8,9], &mut ordinary), Ok(2));
    assert_eq!(ordinary,[8,9,55,55]);
}
"#;

fn build(dir: &Path, extra: &[&str], ok: bool) -> String {
    let lean = laser_verify::find_lean_check_bin()
        .unwrap()
        .canonicalize()
        .unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_laser"))
        .current_dir(dir)
        .env("LASER_CACHE_DIR", dir.join("cache"))
        .env("LASER_LEAN_CHECK", lean)
        .args(extra)
        .output()
        .unwrap();
    let log = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(out.status.success(), ok, "{extra:?}: {log}");
    log
}

fn link(dir: &Path, binding: &str, archive: &str) {
    link_driver(dir, binding, archive, DRIVER)
}
fn link_driver(dir: &Path, binding: &str, archive: &str, driver: &str) {
    let generated = fs::read_to_string(dir.join(binding).join("probe.rs")).unwrap();
    fs::write(dir.join("main.rs"), generated + driver).unwrap();
    let out = Command::new("rustc")
        .current_dir(dir)
        .args([
            "--edition=2024",
            "-O",
            "main.rs",
            "-L",
            archive,
            "-lstatic=probe",
            "-o",
            "run-probe",
        ])
        .output()
        .unwrap();
    let log = String::from_utf8_lossy(&out.stderr);
    if binding == archive {
        assert!(out.status.success(), "{log}");
        assert!(
            Command::new(dir.join("run-probe"))
                .status()
                .unwrap()
                .success()
        );
    } else {
        assert!(
            !out.status.success() && log.contains("laser_prefix_v1_"),
            "{log}"
        );
    }
}

#[test]
fn checked_publication() {
    let dir = std::env::temp_dir().join(format!("laser-output-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let source = dir.join("probe.lsrk");
    fs::write(&source, SOURCE).unwrap();
    let args = [
        "build",
        "probe.lsrk",
        "--release",
        "--json",
        "--emit-abi",
        "abi",
        "--prefix-output",
        "encode",
    ];
    for flag in [
        "--prefix-output",
        "--prefix-output=yes",
        "--guard-loops",
        "--guard-sums",
        "--tier1-only",
        "--owner",
        "--dev",
        "--asm",
        "--thin-lto",
        "--target=wasm32",
        "--symbol-prefix=x",
    ] {
        let mut a = args.to_vec();
        a.push(flag);
        build(&dir, &a, false);
    }
    build(&dir, &args[..7], false);
    let mut invalid = args;
    invalid[7] = "other";
    assert!(build(&dir, &invalid, false).contains("unknown output entry"));
    invalid = args;
    invalid[0] = "run";
    build(&dir, &invalid, false);
    invalid = args;
    invalid[2] = "--lean";
    build(&dir, &invalid, false);
    for (bad, why) in [
        (SOURCE.replace("dst[1]=12", "dst[1]=dst[0]"), "write-only"),
        (
            SOURCE.replace("dst[1]=12", "let alias=dst\n    dst[1]=12"),
            "cannot alias",
        ),
        (
            SOURCE.replace("certify no_alloc\n  ", ""),
            "certify no_alloc",
        ),
        (SOURCE.replace("@export_abi\n", ""), "standalone exported"),
        (
            SOURCE.replace("dst[1]=12", "dst[1]=as_u64(src[0])+as_u64(dst[0])"),
            "write-only",
        ),
        (
            format!(
                "{SOURCE}\n@export_abi\nfn caller(src: Slice[u8], edit dst: Slice[u64]) -> u32:\n  facets no_gc, fuel\n  return encode(src:, edit dst: dst)\n"
            ),
            "may not have callers",
        ),
        (
            format!(
                "fn fill(edit dst: Slice[u64]) -> u32:\n  facets no_gc\n  dst[0]=3\n  return 1\n\n{}",
                SOURCE.replace("dst[1]=12", "return fill(edit dst: dst)")
            ),
            "read-only arguments",
        ),
        (
            SOURCE.replace(
                "dst[1]=12",
                "let index=as_u64(src[0])+4294967293\n    dst[index]=7",
            ),
            "type mismatch",
        ),
        (
            format!(
                "{SOURCE}\n@export_abi\nfn encode_append(x: u32) -> u32:\n  facets no_gc\n  return x\n"
            ),
            "shadow",
        ),
    ] {
        fs::write(&source, &bad).unwrap();
        let log = build(&dir, &args, false);
        assert!(log.contains(why), "{why}: {log}");
    }
    assert_eq!(fs::read_dir(dir.join("abi")).unwrap().count(), 0);
    fs::write(&source, SOURCE).unwrap();
    for name in ["abi", "forced", "ordinary", "other"] {
        let file = format!("{name}/libprobe.a");
        let mut a = args.to_vec();
        a[5] = name;
        a.extend(["--static-lib", &file]);
        match name {
            "forced" => a.extend(["--force-all-checks", "--inline-records"]),
            "ordinary" => {
                a.drain(6..8);
            }
            "other" => fs::write(&source, SOURCE.replace("dst[1]=12", "dst[1]=13")).unwrap(),
            _ => {}
        }
        let log = build(&dir, &a, true);
        let c = fs::read_to_string(dir.join(name).join("probe.c")).unwrap();
        assert_eq!(log.contains("checked-prefix-v1"), name != "ordinary");
        assert_eq!(c.contains("index != laser_written"), name != "ordinary");
        if name == "forced" {
            assert!(c.contains("(const void *)laser_output.ptr"));
        }
    }
    link(&dir, "abi", "abi");
    link(&dir, "forced", "forced");
    for stale in ["ordinary", "forced", "other"] {
        link(&dir, "abi", stale);
    }
    fs::remove_dir_all(dir).unwrap();
}

// @ref LLP 0036.004#revised-trial — a cursor-dependent value can trap
// before any store. Both the status and the entire buffer are observable.
const SERIES: &str = "@export_abi
fn series(src: Slice[u8], edit dst: Slice[u64]) -> u32:
  facets no_gc, fuel
  certify no_alloc
  var n: u32=0
  if src.len<3: return 0
  let stop=as_u32(src[0])
  let limit=as_u32(src[1])
  if src[2]==1:
    dst[0]=88
    n+=1
  if src[2]==2: n=1
  let value: u32=4294967295-stop
  for j in 0..<limit:
    dst[n]=as_u64(value+(j+1))+as_u64(n)
    n+=1
  return n
";

const SERIES_DRIVER: &str = r#"
fn expected(stop:u32, count:u32, mode:u8, dst:&mut [u64])->Result<u32,LaserError> {
    let mut n=0usize;
    if mode==1 {
        *dst.first_mut().ok_or(LaserError::BoundsTrap)?=88;
        n+=1;
    }
    if mode==2 {n=1;}
    for j in 0..count {
        let x=(u32::MAX-stop).checked_add(j+1).ok_or(LaserError::OverflowTrap)?;
        let slot=dst.get_mut(n).ok_or(LaserError::BoundsTrap)?;
        if mode==2 {return Err(LaserError::ContractViolation);}
        *slot=u64::from(x)+n as u64;
        n+=1;
    }
    if mode==2 {return Err(LaserError::ContractViolation);}
    Ok(n as u32)
}
fn main(){
    for mode in 0..=2 {
        for count in 0..=16 {
            for stop in 0..=17 {
                let input=[stop,count,mode];
                for cap in 0..=18 {
                    let mut want=[u64::MAX;20];
                    let mut got=want;
                    let result=expected(stop.into(),count.into(),mode,&mut want[1..1+cap]);
                    assert_eq!(series(&input,&mut got[1..1+cap]),result,"{input:?} {cap}");
                    assert_eq!(got,want);
                    let mut v=Vec::with_capacity(20);
                    v.push(17);
                    let ptr=v.as_ptr();
                    let n=result.unwrap_or(0) as usize;
                    assert_eq!(series_append(&input,&mut v,cap),result.map(|k|k as usize));
                    assert_eq!(v.as_ptr(),ptr);
                    assert_eq!(v[0],17);
                    assert_eq!(v[1..],want[1..1+n]);
                }
            }
        }
    }
}
"#;

const WORD_DRIVER: &str = r#"
fn main() {
    #[cfg(target_pointer_width="64")]
    {
        let mut v=Vec::<usize>::with_capacity(16385);
        let ptr=v.as_ptr();
        let cap=v.capacity();
        for n in [0,1,8,16,16384,0,96] {
            v.clear();
            v.push(usize::MAX);
            assert_eq!(roots_append_usize(&mut v,n),Ok(n));
            assert_eq!(v[0],usize::MAX);
            assert!(v[1..].iter().copied().eq(0..n));
            assert_eq!((ptr,cap),(v.as_ptr(),v.capacity()));
            assert_eq!(roots_append_usize(&mut v,cap),Err(LaserError::BoundsTrap));
            assert_eq!(v.len(),1+n);
        }
    }
    let mut other=Vec::with_capacity(4);
    assert_eq!(roots_append(&mut other,4),Ok(4));
    assert_eq!(other,[0,1,2,3]);
}
"#;

#[test]
fn guarded_output_and_scalar_have_identical_failures() {
    let dir = std::env::temp_dir().join(format!("laser-range-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let file = dir.join("probe.lsrk");
    fs::write(&file, SERIES).unwrap();
    let base = [
        "build",
        "probe.lsrk",
        "--release",
        "--json",
        "--emit-abi",
        "trial",
        "--guard-ranges",
    ];
    build(&dir, &base, false);
    for extra in ["--guard-loops", "--guard-ranges", "--guard-ranges=true"] {
        let mut args = base.to_vec();
        args.extend(["--prefix-output", "series", extra]);
        build(&dir, &args, false);
    }
    for (from, to) in [
        ("n+=1", "n+=2"),
        ("n+=1", "n=n+%1"),
        ("dst[n]", "dst[n+0]"),
        ("0..<limit", "1..<limit"),
        ("n+=1", "n+=1\n    n+=0"),
    ] {
        fs::write(&file, SERIES.replace(from, to)).unwrap();
        let mut args = base.to_vec();
        args.extend(["--prefix-output", "series"]);
        let log = build(&dir, &args, true);
        assert!(log.contains("\"range_sites\":[]"), "{from} -> {to}: {log}");
    }
    for (name, source, entry, driver) in [
        ("series", SERIES, "series", SERIES_DRIVER),
        // Keep the explicit-cursor control after simplifying the example.
        (
            "cursor",
            "@export_abi
fn roots(edit dst: Slice[u64]) -> u32:
  facets no_gc, fuel
  certify no_alloc
  var n: u32=0
  for j in 0..<dst.len:
    dst[n]=as_u64(j)
    n+=1
  return n
",
            "roots",
            WORD_DRIVER,
        ),
        (
            "roots",
            include_str!("../../../examples/island_roots.lsrk"),
            "roots",
            WORD_DRIVER,
        ),
    ] {
        fs::write(&file, source).unwrap();
        for profile in ["scalar", "range", "forced"] {
            let out = format!("{name}-{profile}");
            let archive = format!("{out}/libprobe.a");
            let mut args = base[..6].to_vec();
            args[5] = &out;
            args.extend(["--prefix-output", entry, "--static-lib", &archive]);
            if profile != "scalar" {
                args.push("--guard-ranges");
            }
            if profile == "forced" {
                args.push("--force-all-checks");
            }
            let log = build(&dir, &args, true);
            let selected = name != "roots" && profile == "range";
            assert_eq!(log.contains("\"range_sites\":[]"), !selected, "{log}");
            let code = fs::read_to_string(dir.join(&out).join("probe.c")).unwrap();
            assert_eq!(code.contains("const size_t laser_start"), selected);
            if profile == "range" {
                // Compile both generated overload sets with the alloc crate
                // in a no_std consumer. The usual driver still runs below.
                let bindings = fs::read_to_string(dir.join(&out).join("probe.rs")).unwrap();
                fs::write(dir.join("host.rs"), format!("#![no_std]\n{bindings}")).unwrap();
                let result = Command::new("rustc")
                    .current_dir(&dir)
                    .args(["--edition=2024", "--crate-type=rlib", "host.rs"])
                    .output()
                    .unwrap();
                assert!(result.status.success(), "{}", String::from_utf8_lossy(&result.stderr));
            }
            link_driver(&dir, &out, &out, driver);
        }
        link_driver(
            &dir,
            &format!("{name}-range"),
            &format!("{name}-scalar"),
            driver,
        );
    }
    fs::remove_dir_all(dir).unwrap();
}

// @ref LLP 0036.005#publication-policy — selecting a verified writer
// certifies just its own source clauses. Publication still checks stores.
#[test]
fn result_claims_are_bound_to_the_checked_writer() {
    let dir = std::env::temp_dir().join(format!("laser-count-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let path = dir.join("probe.lsrk");
    let program = include_str!("../../../examples/island_roots.lsrk");
    let clause = "ensures result==dst.len";
    assert!(program.contains(clause));
    let args = [
        "build",
        "probe.lsrk",
        "--release",
        "--lean",
        "--json",
        "--emit-abi",
        "abi",
        "--prefix-output",
        "roots",
    ];
    fs::write(&path, program).unwrap();
    let mut forced = args.to_vec();
    forced.push("--force-all-checks");
    for cmd in [&args[..], &forced[..]] {
        assert!(build(&dir, cmd, true).contains("\"proved_ensures\":[1]"));
    }
    let c = dir.join("abi/probe.c");
    let good = fs::read(&c).unwrap();
    for (claim, why) in [
        ("ensures result==0", "roots ensures #1 is Unproved"),
        (
            "ensures result==dst.len\n  ensures result==1",
            "ensures #2 is Unproved",
        ),
        (
            "ensures result==dst.len or result==0",
            "ensures #1 is Unsupported",
        ),
        (
            "ensures result+0==dst.len",
            "requires a result or length comparison",
        ),
    ] {
        fs::write(&path, program.replace(clause, claim)).unwrap();
        for cmd in [&args[..], &forced[..]] {
            let log = build(&dir, cmd, false);
            assert!(log.contains(why) && log.contains("K line "), "{log}");
            assert_eq!(fs::read(&c).unwrap(), good);
        }
    }
    let two_exits = program.replace("  for j", "  if dst.len>0: return 0\n  for j");
    fs::write(&path, two_exits).unwrap();
    assert!(build(&dir, &args, false).contains("Unproved"));

    let other = program.replace("fn roots(", "fn other(");
    let false_claim = program.replace(clause, "ensures result==0");
    for both in [
        format!("{other}\n{false_claim}"),
        format!("{false_claim}\n{other}"),
    ] {
        fs::write(&path, both).unwrap();
        assert!(build(&dir, &args, false).contains("roots ensures #1 is Unproved"));
    }
    let (beam, _, _) = laser_syntax::compact::lower_mapped(program).unwrap();
    let ir = laser_ir::elaborate_source("probe", &beam);
    let opts = laser_emit_c::EmitOptions {
        symbol_prefix: "laser_prefix_v1_unchecked_".into(),
        ..Default::default()
    };
    let err = laser_emit_c::emit_output_prefix(&ir, "roots", opts, false, false)
        .err()
        .unwrap();
    assert!(err.contains("require Lean verification"), "{err}");
    fs::remove_dir_all(dir).unwrap();
}

// @ref LLP 0046.026#binding-regression — the same Rust name is visible in
// the tag conversion, the FFI wrapper and the outer prefix helper.
#[test]
fn result_sum_does_not_shadow_the_rust_return_type() {
    let dir = std::env::temp_dir().join(format!("laser-result-prefix-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    fs::write(
        dir.join("probe.lsrk"),
        format!("pub sum Result:\n  First\n  Second\n\npub sum Option:\n  Left\n  Right\n\n{SOURCE}"),
    )
    .unwrap();
    build(
        &dir,
        &[
            "build",
            "probe.lsrk",
            "--release",
            "--json",
            "--emit-abi",
            "abi",
            "--prefix-output",
            "encode",
            "--static-lib",
            "abi/libprobe.a",
        ],
        true,
    );
    link_driver(
        &dir,
        "abi",
        "abi",
        r#"
fn main() {
    assert!(Result::try_from(0).is_ok());
    assert!(Option::from_tag(0).is_some());
    let mut dst = Vec::with_capacity(2);
    assert_eq!(encode_append(&[8,9], &mut dst, 2), Ok(2));
    assert_eq!(dst, [8,9]);
}
"#,
    );
    fs::remove_dir_all(dir).unwrap();
}

#[path = "output_prefix/borrowed.rs"]
mod borrowed;
