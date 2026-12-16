"""Replay the pinned Metal presentation deque using the shared K record ABI."""
import re
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys

sys.path.insert(0, str(Path("oracle").resolve()))
from test_report import completed

base = Path("shared")
def modules():
    providers = {Path("shared.lsrk"), *base.glob("*.lsrk")}
    for group in ["native", "resources", "surfaces"]:
        providers.update(Path(group)/name for name in Path(group,"join.txt").read_text().splitlines())
    by_name = {p.name:p for p in providers}
    pending = [base/"gm_history.lsrk"]
    seen = set()
    while pending:
        src = pending.pop()
        if src in seen:
            continue
        seen.add(src)
        yield src
        pending.extend(by_name[name] for name in re.findall(r'^from "([^"]+)"',src.read_text(),re.M))


vectors = base/"history.tsv"


def observe(work, run):
    src = Path(os.environ["RUST_TREE"])/"gpu/metal/src"
    pacing = (src/"pacing.rs").read_text()
    surface = (src/"surface.rs").read_text()
    model = pacing[pacing.index("pub(super) const INSTRUMENT_FRAMES:"):pacing.index("/// How a layer's presentation is paced.")]
    start = surface.index("                    if log.len() == pacing::INSTRUMENT_FRAMES")
    end = surface.index("\n", surface.index("log.push_back(", start))
    code = """use std::collections::VecDeque;
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SubmissionId(u64);
mod pacing {
    use super::SubmissionId;
""" + model + """
}
fn record(log:&mut VecDeque<pacing::Presented>, submission:SubmissionId, shown:Result<(usize,f64),String>) {
""" + surface[start:end] + "\n}\n" + (base/"history.rs").read_text()
    (work/"history.rs").write_text(code)
    run(["rustc", "--edition=2024", work/"history.rs", "-o", work/"history"], "history-build.log")
    return run([work/"history"], "history-rust.log")


def replay(work, run, fast=False):
    for p in modules():
        shutil.copyfile(p, work/p.name)
    cases = work/"history_tests.lsrk"
    body = [(base/cases.name).read_text(), """pub fn test_shared_history_arrivals() -> bool:
	facets fuel
	var log=GmPresentationLog(lock: 42,entries: 3,head: 0,count: 0)
	var rows: Arena[GmPresented]=arena_new(0)
	if not gm_history_fill(edit data: rows,n: 600): return false"""]
    observations = vectors.read_text().splitlines()
    for line in observations:
        start, end, count, first, errors = map(int, line.split())
        body.append(f"\tif not gm_history_case(edit log:,edit rows:,start: {start},end: {end},"
                    f"count: {count},first: {first},errors: {errors}): return false")
    cases.write_text("\n".join(body+["\treturn true",""]))
    laser = os.environ["LASER"]
    wasm = work/"history.wasm"
    run([laser, "build", cases, "--target=wasm32", "--release", "--lean", "-o", wasm], "history-wasm-build.log")
    n = int(run(["node", "shared/history.mjs", wasm], "history-wasm.log"))
    assert n==2 and len(observations)==9
    if fast:
        return n
    result = json.loads(run([laser, "test", cases, "--json"], "history-test.log"))
    completed(result, cases)
    assert n==result["passed"]
    return dict(passed=n, arms=result["arms"], wasm32=n, snapshots=len(observations))


if __name__=="__main__":
    work = Path(os.environ["CARGO_TARGET_DIR"]).resolve()/"history"
    work.mkdir(parents=True,exist_ok=True)
    os.environ["TMPDIR"]=str(work)
    def run(cmd, log):
        result = subprocess.run(cmd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
        (work/log).write_text(result.stdout)
        if result.returncode:
            print(result.stdout[-1600:], file=sys.stderr)
            result.check_returncode()
        return result.stdout
    mode, = sys.argv[1:]
    assert mode in ["record","fast","replay","check"]
    if mode=="record":
        vectors.write_text(observe(work, run))
    if mode=="check":
        assert observe(work, run)==vectors.read_text()
    print(replay(work, run, mode=="fast"))
