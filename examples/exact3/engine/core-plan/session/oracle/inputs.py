"""Use the clock-limit test's original component and delta sequence."""
from pathlib import Path
import json
import re
import shutil


def fixtures(rust, work):
    src = rust / "engine/core-plan"
    clock = (src / "tests/state.rs").read_text().split("fn the_clock_limit_holds_with_and_without_state()",1)[1]
    declared, = re.findall(r'("component App(?:\\.|[^"\\])*")', clock)
    (work / "state.contract").write_text(json.loads(declared))
    deltas = re.findall(r"s\.advance\(([^)]+)\)", clock)
    assert deltas and "MAX - 1." in clock and "/apps/hello/app.contract" in clock
    (work / "deltas.rs").write_text("[" + ",".join(deltas) + "]")
    routes = (src / "tests/routes.rs").read_text()
    route = re.search(r'contract::compile\(("routes nav(?:\\.|[^"\\])*")\)', routes)
    (work / "route.contract").write_text(json.loads(route[1]))
    source = (src / "tests/expressions.rs").read_text()
    numeric = source.split("fn division_is_ieee_and_a_non_finite_quotient_refuses_the_turn()", 1)[1]
    contract, = re.findall(r'let source = r#"(.*?)"#;', numeric, re.S)
    (work / "division.contract").write_text(contract)
    timers = (src / "src/state/timers.rs").read_text()
    rekey = timers.split("fn reschedule_live_due_preserves_rekeyed_repeating_timer_phase()", 1)[1]
    contract = re.search(r'contract::compile\(\s*r#"(.*?)"#', rekey, re.S)
    (work / "rekey.contract").write_text(contract[1])
    pages = (src / "src/state/list/work_tests/page_tests.rs").read_text()
    feed, = re.findall(r'const FEED: &str = r#"(.*?)"#;', pages, re.S)
    (work / "page.contract").write_text(feed)
    visible = pages.split("fn a_visible_failure_read_must_match_the_failed_end_of_the_feed()", 1)[1]
    (work / "visible.contract").write_text(visible.split('r#"', 1)[1].split('"#;', 1)[0])
    hooks = (src / "src/state/hooks.rs").read_text()
    if "self.port.component_chain(" in hooks:
        # The overlay exposes the private method for direct differential reads.
        chain = "fn read_chain(s:&Session,_:&Plan,id:SlotId)->Vec<u32>{s.component_use_chain(id)}"
    else:
        start = hooks.index("    fn component_use_chain(")
        end = hooks.index("\n    }", start) + len("\n    }")
        method = hooks[start:end]
        chain = ("struct OriginalChain<'a>{core:&'a exact_core::CoreSession,plan:&'a Plan}\n"
                 "impl OriginalChain<'_> {\n" + method + "\n}\n"
                 "fn read_chain(s:&Session,p:&Plan,id:SlotId)->Vec<u32>{"
                 "OriginalChain{core:s.core(),plan:p}.component_use_chain(id)}")
    (work / "chain.rs").write_text(chain + "\n")
    # Exercise the actual guard prefix independently of the lowered
    # evaluator. Even in the overlay, take this oracle from the pin.
    import os
    pinned = (Path(os.environ["RUST_TREE"]) / "engine/core-plan/src/state/hooks.rs").read_text()
    start = pinned.index("        if self.depth == 64", pinned.index("    fn derive(&mut self,"))
    end = pinned.index("        let Ok(steps)", start)
    enter = pinned.index("        self.depth += 1;", end)
    (work / "budget.rs").write_text("""
use exact_core_eval::Trap;
struct Budget<'a> { plan: &'a Plan, depth: u8, remaining: u32 }
impl Budget<'_> {
    fn enter(&mut self, index: u32, pc: usize) -> Result<(), Trap> {
""" + pinned[start:end] + pinned[enter:pinned.index("\n", enter)] + """
        let _ = row;
        Ok(())
    }
}
""")
    for name in ["harvest.rs", "queues.rs", "turns.rs", "live.rs", "site.rs", "canonical.rs", "components.rs", "visits.rs", "order.rs", "parameters.rs", "pages.rs"]:
        shutil.copy(Path(__file__).with_name(name), work)
    shutil.copy(Path(__file__).with_name("adapter") / "params.rs", work)
    shutil.copy(Path(__file__).with_name("adapter") / "window.rs", work)


def harvest(run, rust, work):
    fixtures(rust, work)
    return project(run, rust, work, False) + project(run, rust, work, True)


def dependencies(run, rust, appkit):
    flags = ["--cfg", "cp_appkit"] if appkit else []
    wrapper = Path(__file__).with_name("appkit_host.py").resolve() if appkit else None
    log = run(2, "cargo", "build", "--locked", "--offline", "--message-format=json-render-diagnostics",
              "-p", "exact-core-link", "-p", "contract", cwd=rust, wrapper=wrapper)
    files = [Path(f) for line in log.splitlines() if line.startswith("{")
             for f in json.loads(line).get("filenames", []) if f.endswith((".rlib", ".so", ".dylib"))]
    for name in ["contract", "exact_plan", "exact_core", "exact_core_data", "exact_core_eval", "exact_core_regions", "exact_core_plan", "exact_core_link"]:
        matches = [p for p in files if re.fullmatch("lib" + name + "(-[a-f0-9]+)?.rlib", p.name)]
        if len(matches) != 1:
            raise ValueError(f"{name} produced {matches}")
        flags.extend(["--extern", f"{name}={matches[0]}"])
    return [*flags, *sorted({f"-Ldependency={p.parent}" for p in files})]


def project(run, rust, work, appkit):
    flags = dependencies(run, rust, appkit)
    run(2, "rustc", "--edition=2024", *flags,
        work / "harvest.rs", "-o", work / "harvest", cwd=rust)
    return run(2, "./harvest")


def generated(run, rust, work):
    flags = dependencies(run, rust, False)
    code = (rust / "engine/core-plan/src/code.rs").read_text()
    scan = code[code.index("use exact_plan::{bytes::Reader"):code.index("/// Distinct action bodies")]
    scan += code[code.index("#[derive(Clone, Copy, Debug)]\npub(crate) enum Value"):code.index("/// Rank settled roots")]
    (work / "scan.rs").write_text(scan)
    shutil.copy(Path(__file__).with_name("generate.rs"), work)
    run(2, "rustc", "--edition=2024", "-Copt-level=2", *flags, work / "generate.rs",
        "-L", work / "abi", "-lstatic=session", "-o", work / "generate", cwd=rust)
    return list(map(int, run(2, "./generate").split()))
