"""Open the encoded plans with the real provider and replay the callback loan."""
from pathlib import Path
import shutil


def replay(text):
    lines = []
    end = []
    def line(s):
        lines.append("\t" + s)
    def case(name):
        lines.extend(end)
        end.clear()
        lines.extend(["", f"pub fn test_cp_cli_{name}() -> bool:"])
        line("facets no_gc, fuel")
    for row in text.splitlines():
        op, *fields = row.split()
        match op:
            case "plan":
                n, data = fields
                case(f"plan_{n}")
                line(f'let data=b"{data}"')
                line("var tables: Arena[PlanTable]=arena_new(0)")
                line("var cells: Arena[u64]=arena_new(0)")
                line("if not cp_cli_open(data:, edit tables:, edit cells:): return false")
                line("let plan=cp_admission_plan(tables:)")
                line("var dst: FixedArray[u32,3]=fixed_new()")
                end.append("\treturn true")
            case "node":
                i, wire, parent, outer = fields
                line(f"if not cp_admission_node(plan:, cells:, data:, id: {i}, edit dst: dst.as_mut_slice()): return false")
                line(f"if dst[0]!={wire} or dst[1]!={parent} or dst[2]!={outer}: return false")
            case "event":
                i, wire, action = fields
                line(f"let handler{i}=cp_admission_handler(plan:, cells:, data:, id: {i})")
                line(f"if handler{i}.event.wire!={wire} or handler{i}.action!={action}: return false")
            case "host":
                n, h, count = fields
                case(f"sites_{n}_{h}")
                line("var rows: Arena[CpRefusal]=arena_new(0)")
                line("var sites: Arena[CpAdmissionSite]=arena_new(0)")
                line("var cursor: u32=0")
                end.append(f"\treturn rows.len=={count} and cp_refusal_next(rows:, edit cursor:)==~0")
            case "row":
                i, uses, listed, size = fields
                line(f"if not cp_refusal_set(edit rows:, key: {i}, uses: {uses}, listed: {listed}): return false")
                end[:0] = [f"\tif cp_refusal_next(rows:, edit cursor:)!={i}: return false",
                           f"\tlet row{i}=rows.at({i})",
                           f"\tif row{i}.key!={i} or row{i}.uses!={uses} or row{i}.listed!={listed} or row{i}.count!={size}: return false"]
            case "add":
                i, tag, a, b = fields
                line(f"if not cp_refusal_add(edit rows:, edit sites:, key: {i}, site: cp_admission_site(tag: {tag}, primary: {a}, secondary: {b})): return false")
            case "read":
                i, j, tag, a, b = fields
                var = f"s{i}_{j}"
                line(f"let {var}=cp_refusal_site(row: rows.at({i}), sites:, index: {j})")
                line(f"if {var}.tag!={tag} or {var}.primary!={a} or {var}.secondary!={b}: return false")
            case _:
                raise ValueError(row)
    lines.extend(end)
    return "\n".join(lines)+"\n"


def fixtures(rust, work):
    src = (rust / "engine/core-plan/src/tests.rs").read_text()
    case = src.split("fn only_uikit_images_admit_the_error_handler() {", 1)[1]
    image = case.split('let source = r#"',1)[1].split('"#;',1)[0]
    (work / "error_image.contract").write_text(image)
    scroll = (rust / "engine/core-plan/tests/hello/scroll_overflow.rs").read_text()
    port = scroll.split('const PORT: &str = r#"',1)[1].split('"#;',1)[0]
    (work / "scroll.contract").write_text(port)
    shutil.copyfile(Path(__file__).with_suffix(".rs"),work / "cli_loans.rs")


def check(run, rust, work, flags, laser):
    fixtures(rust, work)
    run(2, "rustc", "--edition=2024", *flags, work / "cli_loans.rs", "-o",
        work / "cli_loans", cwd=rust)
    inputs = run(2, "./cli_loans")
    root = Path(__file__).resolve().parents[2]
    for name in ("records", "tables", "rows", "plan"):
        shutil.copyfile(root / "vendor/plan/shared" / f"{name}.lsrk", work / f"{name}.lsrk")
    for name in ("refusal_types", "refusals", "admission_plan_types", "admission_plan"):
        shutil.copyfile(root / "shared" / f"{name}.lsrk", work / f"{name}.lsrk")
    shutil.copyfile(root / "types.lsrk", work / "types.lsrk")
    shutil.copyfile(root / "oracle/wasm.js", work / "cli_wasm.js")
    body = Path(__file__).with_suffix(".lsrk").read_text() + replay(inputs)
    if body.count("pub fn test_cp_cli_") != 15:
        raise ValueError("incomplete CLI loan cases")
    (work / "cli_tests.lsrk").write_text(body)
    stats = {op: sum(line.startswith(op + " ") for line in inputs.splitlines())
             for op in ("plan", "node", "event", "host", "row", "add", "read")}
    if stats != dict(plan=3, node=8, event=2, host=12, row=11, add=4, read=4):
        raise ValueError(f"changed CLI loan corpus {stats}")
    run(2, laser, "test", "cli_tests.lsrk", cli_loans=stats)
    run(1, laser, "build", "cli_tests.lsrk", "--release", "--lean", "--target=wasm32", "-o", "cli.wasm")
    run(2, "node", "cli_wasm.js", "cli.wasm", "--suite", "cli_tests.lsrk", "15", cli_loans=stats)
