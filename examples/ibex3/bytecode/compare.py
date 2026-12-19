"""Run the K decoder against Ibex3 without modifying the engine checkout."""

import argparse
import json
import hashlib
import re
import shutil
import subprocess
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent


def bridge(source):
    """Marshal only the enum declarations. Never read the Rust decoding logic."""
    variants = source.split("pub enum DecodedOp {", 1)[1].split("\n}", 1)[0]
    encode, decode = [], []
    for line in variants.splitlines():
        line = line.split("//")[0].strip()
        if not line:
            continue
        name, args = re.fullmatch(r"(\w+)(.*),", line).groups()
        if args == "(u8)":
            fields = [("v", "u8")]
        elif args:
            fields = [item.split(": ") for item in args.strip(" {}").split(", ")]
        else:
            fields = []
        pattern, values, writes = [], [], []
        assert len(fields) <= 6
        for slot, (field, ty) in zip("abcdef", fields):
            assert ty in ("u8", "u16", "u32", "i8", "i32", "usize")
            if ty == "usize":
                assert field == "target"
                slot = field
            pattern.append(field)
            prefix = "" if field == "v" else f"{field}: "
            values.append(f"{prefix}r.{slot} as {ty}")
            writes.append(f"r.{slot} = {field} as _;")
        form = "({})" if args == "(u8)" else " {{ {} }}" if args else ""
        pat = name + form.format(", ".join(pattern))
        val = name + form.format(", ".join(values))
        encode.append(f"DecodedOp::{pat} => {{ {' '.join(writes)} Opcode::{name} }},")
        decode.append(f"Opcode::{name} => DecodedOp::{val},")
    return """
fn flatten(inst: DecodedInst) -> k::Instruction {
    let mut r = k::Instruction { pc: inst.pc as u64, width: inst.len as u8,
        wire: inst.opcode as u8, ..Default::default() };
    r.op = match inst.op {
%s
    } as u8;
    r
}
fn expand(r: k::Instruction) -> DecodedInst {
    let op = match Opcode::from_u8(r.op).unwrap() {
%s
        _ => panic!("noncanonical operation {r:?}"),
    };
    DecodedInst { pc: r.pc as usize, len: r.width.into(),
        opcode: Opcode::from_u8(r.wire).unwrap(), op }
}
""" % ("\n".join(encode), "\n".join(decode))


def fixtures(engine, ibex3c, work):
    crate = engine / "crates/ibex-bc"
    apps = []
    for name in ("mini-react-runtime", "sloppy-react-dashboard"):
        output = work / f"{name}.ibc"
        subprocess.run([ibex3c, engine / f"bench/apps/{name}.tsx", "-o", output], check=True)
        apps.append(output)
    source = HERE / "decode.lsrk"
    for path in (HERE / "layout.rs", crate / "src/opcode.rs", crate / "src/spec.rs"):
        shutil.copy(path, work)
    subprocess.run(["rustc", "+1.99.1", "--edition=2024", "layout.rs"], cwd=work, check=True)
    subprocess.run([work / "layout"], cwd=work, check=True)
    table = "".join(f"\\x{b:02x}" for b in (work / "layout.bin").read_bytes())
    rows = source.read_text().split("const TABLE: Slice[u8]=\n", 1)[1].splitlines()
    for i in range(32):
        payload = table[64*i:64*(i+1)]
        if rows[i].split("//", 1)[0].strip() != f'b"{payload}"':
            raise ValueError(f"K opcode table differs at row {i}")
    if not rows[32].startswith("const "):
        raise ValueError("unexpected rows after the opcode table")
    return apps


def manifest(work, crate, symbols):
    (work / "Cargo.toml").write_text(f"""
[workspace]
[package]
name = "compare"
version = "0.0.0"
edition = "2024"
[[bin]]
name = "compare"
path = "main.rs"
[dependencies]
ibex-bc = {{ path = {json.dumps(str(crate))} }}
[features]
memory = []
placement = []
imports = []
selection = []
choices = []
[profile.release]
opt-level = 3
lto = "fat"
codegen-units = 1
strip = {'"none"' if symbols else '"symbols"'}
panic = "abort"
""")


def split_width(source, work):
    # @ref LLP 0049.010.000#one-body-for-proof-and-emission — keep the oracle intact.
    code = source.read_text()
    read = "TABLE.read_u16_le(as_u32(wire)<<1)&15"
    if code.count(read) != 2:
        raise ValueError("expected the count and PC walks")
    shutil.copy(HERE / "address.lsrk", work)
    path = work / "decode.lsrk"
    path.write_text('from "address.lsrk" import offset\n'
                    + code.replace(read, "encoded_width(wire:)") + """
fn encoded_width(wire:u8)->u32:
  facets no_gc
  certify no_alloc, bounds_eliminated
  let off=offset(wire:)
  return TABLE.read_u16_le(off)&15
""")
    return path


def opcode_window(source, work, variant, import_offset=False):
    # @ref LLP 0043.043.000#ibex3-trial — same table, offset and consumers.
    code = source.read_text()
    read = "TABLE.read_u16_le(as_u32(wire)<<1)"
    if code.count(read) != 3 or code.count(read + "&15") != 2:
        raise ValueError("expected the instruction, count and PC walks")
    code = code.replace(read + "&15", "opcode_width(wire)").replace(read, "opcode_word(wire)")
    # @ref LLP 0049.015.001#inline-trial — vary the producer independently.
    address = HERE / "address.lsrk"
    if import_offset:
        shutil.copy(address, work)
        code = 'from "address.lsrk" import offset\n' + code
        off = "offset(wire:)"
    else:
        code += "\n" + address.read_text().replace("pub fn offset", "fn offset").replace("facets no_gc", "facets no_gc, fuel")
        off = "offset(wire)"
    if variant == "borrowed":
        code += """
fn descriptor(table:Slice[u8], off:u32)->Slice[u8] from table:
  facets no_gc, fuel
  certify no_alloc, bounds_eliminated
  requires table.len>=2
  requires off<=table.len-2
  ensures result.len==2
  return table.tail(off).take(2)
"""
        row = f"descriptor(TABLE,{off})"
    else:
        row = f"TABLE.tail({off}).take(2)"
    # @ref LLP 0049.015.001#independent-bounds — demand both proofs in both forms.
    for name, result in (("word", "row.read_u16_le(0)"), ("width", "as_u32(row[0])&15")):
        code += f"""
fn opcode_{name}(wire:u8)->u32:
  facets no_gc, fuel
  certify no_alloc, bounds_eliminated
  let row={row}
  return {result}
"""
    path = work / "decode.lsrk"
    path.write_text(code)
    return path


def run(args, work):
    engine = args.ibex.resolve()
    crate = engine / "crates/ibex-bc"
    ibex3c = args.ibex3c or engine / "target/release/ibex3c"
    apps = fixtures(engine, ibex3c, work)
    laser = args.laser.resolve()
    source = HERE / "decode.lsrk"
    if args.split_width:
        source = split_width(source, work)
    if args.window:
        source = opcode_window(source, work, args.window, args.import_offset)
    subprocess.run([laser, "test", source], check=True)
    if args.placement:
        import placement
        placement.build(source, work, laser)
    if args.parts:
        if laser != (HERE.parents[2] / "target/release/laser").resolve():
            raise ValueError("proof extraction requires the matching release compiler")
        import results
        source, flag, field_fn = results.prepare(source, work, args.parts)
        mode = [flag]
        subprocess.run([laser, "test", source], check=True)
    else:
        mode = ["--force-all-checks"] if args.forced or args.placement else ["--lean"]
        if args.window and args.forced:
            mode.append("--lean")
    if args.inline:
        mode += ["--inline-record", "decode_inst"] if args.inline == "named" else ["--inline-records"]
    report = json.loads(subprocess.check_output([
        laser, "build", source, "--release", *mode, "--emit-abi", work,
        "--static-lib", work / "libdecode.a", "--json"
    ]))
    print({k: report[k] for k in ("elapsed_ms", "cache_hit", "checks_emitted",
                                  "checks_elided", "lean_approved", "lean_total") if k in report},
          "archive bytes", (work / "libdecode.a").stat().st_size, flush=True)
    if args.inline:
        hints = ["decode_inst"] if args.inline == "named" else []
        if report["trusted_inline_record_hints"] != hints:
            raise ValueError("unexpected inlining selections")
        generated = (work / "decode.c").read_bytes()
        normalized = generated.replace(b"__attribute__((always_inline)) uint32_t laser_decode_inst(",
                                        b"uint32_t laser_decode_inst(")
        normalized = normalized.replace(
            b"#if !defined(__clang__) && !defined(__GNUC__)\n#error Named record inlining needs always_inline support\n#endif\n",
            b"")
        print("normalized C", hashlib.sha256(normalized).hexdigest(), report["verification_mode"],
              "hints", hints, "mask", report["lean_ir"], flush=True)
    manifest(work, crate, args.inline or args.placement or args.parts)
    (work / "build.rs").write_text("""
fn main() {
    println!("cargo:rustc-link-search=native={}", env!("CARGO_MANIFEST_DIR"));
    println!("cargo:rustc-link-lib=static=decode");
    #[cfg(feature = "placement")]
    for variant in ["helper", "called", "placed", "replay"] {
        println!("cargo:rustc-link-lib=static={variant}");
    }
    println!("cargo:rerun-if-changed=libdecode.a");
}
""")
    for name in ("main.rs", "measure.rs", "flat.rs", "pairs.rs"):
        shutil.copyfile(HERE / name, work / name)
    if args.placement:
        shutil.copyfile(HERE / "placement.rs", work / "placement.rs")
    rust = crate / "src"
    (work / "bridge.rs").write_text(bridge((rust / "decode.rs").read_text()))
    # Keep the entire disassembler unchanged. Wire its crate imports in main.rs.
    shutil.copyfile(rust / "disasm.rs", work / "disasm.rs")
    fmt = (rust / "format.rs").read_text()
    readers = [re.search(rf"pub\(crate\) fn rd_u{bits}\(.*?\n}}", fmt, re.S)[0]
               for bits in (16, 32)]
    (work / "format.rs").write_text("pub use ibex_bc::ModuleView;\n" + "\n".join(readers))
    cmd = ["cargo", "+1.99.1", "build", "--release", "--offline", "--quiet"]
    if args.placement:
        cmd += ["--features", "placement"]
    exe = work / "target/release/compare"
    subprocess.run(cmd, cwd=work, check=True)
    if args.inline:
        # @ref LLP 0046.010#revision — verify the actual timed edge, retaining
        # the public single-row API. This listing probe targets macOS arm64.
        text = subprocess.check_output(["llvm-objdump",
            "--disassemble-symbols=_laser_decode_all,_laser_decode_inst", exe], text=True)
        parts = dict(re.findall(r"^[0-9a-f]+ <(_laser_decode_\w+)>:\n((?:[0-9a-f]+:.*\n)+)", text, re.M))
        body = parts["_laser_decode_all"]
        calls = len(re.findall(r"\bbl\s+.*<_laser_decode_inst>", body))
        # Fail if an indirect, tail or outlined call could also dispatch.
        transfers = re.findall(r"\b(?:bl|blr|br)\s+[^\n]*", body)
        tails = [line for line in body.splitlines() if re.search(r"\sb\s+", line)
                 and "<_laser_decode_all" not in line]
        if len(transfers) != calls or tails:
            raise ValueError(f"unexplained transfers {transfers}, {tails}")
        if calls != int(args.inline == "control") or "_laser_decode_inst" not in parts:
            raise ValueError(f"unexpected linked record call count {calls}")
        print("linked", hashlib.sha256(exe.read_bytes()).hexdigest(), "calls", calls,
              "batch bytes", len(body.splitlines()) * 4, "entry", body.splitlines()[0])
    if args.parts:
        results.inspect(source, flag, field_fn, report, exe)
    if args.placement:
        placement.inspect(exe)
    subprocess.run([exe, "check", *apps], check=True)
    if args.bench:
        for i in range(9):
            subprocess.run([exe, str(i), *apps], check=True)
        subprocess.run(cmd + ["--features", "memory"], cwd=work, check=True)
        if args.placement:
            placement.inspect(exe)
        subprocess.run([exe, "memory", *apps], check=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("ibex", type=Path)
    parser.add_argument("--ibex3c", type=Path)
    parser.add_argument("--laser", type=Path, default=HERE.parents[2] / "target/release/laser")
    selection = parser.add_mutually_exclusive_group()
    selection.add_argument("--inline", choices=["control", "named"])
    selection.add_argument("--parts", choices=["portable", "early", "late-portable", "late", "replay", "late-replay"])
    selection.add_argument("--placement", action="store_true")
    selection.add_argument("--split-width", action="store_true")
    selection.add_argument("--window", choices=["borrowed", "local"])
    parser.add_argument("--import-offset", action="store_true", help="use a sibling offset provider with either --window form")
    parser.add_argument("--forced", action="store_true")
    parser.add_argument("--bench", action="store_true")
    args = parser.parse_args()
    if args.import_offset and not args.window:
        parser.error("--import-offset requires --window")
    with tempfile.TemporaryDirectory(prefix="ibex-decode-") as work:
        run(args, Path(work))
