"""Check the same composition against three re-quoted, linked implementations."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "integral/outcomes"))
from run import build, digest_tool, lean, question, require, success

LASER = os.environ["LASER"]
STD = "[propext, Classical.choice, Quot.sound]"


def pipeline(w, name):
    w.mkdir()
    graph = HERE / (name + ".lsrm")
    src = HERE / ("doubled.lsrk" if name == "two" else "part.lsrk")
    build.run(w, w.parent / "oracle", str(name == "two").lower())
    unit, listing = question(w, src, graph, "checked")
    clients = build.run(w, LASER, "query", "region", src, graph, "--value-input",
                        "--caller", "checked", "--clients", "split,last")
    require(clients.startswith(unit), "different caller")
    (w / "Question.lean").write_text(clients)
    files = ["body", "question", "image", "Question.lean"]
    body, caller, image, proof = build.run(w, w.parent / "digest", *files).splitlines()
    print(name, "leaf", image, "with clients", proof, flush=True)
    for entry in ("checked", "split", "last"):
        log = build.run(w, LASER, "test-region", src, graph, "--replay", entry,
                        "--exact-body", "--caller", entry, "--json")
        (w / (entry + ".json")).write_text(log)
        j = json.loads(log)
        n = len((w / entry).read_text().splitlines())
        require(j["passed"] and j["test_only"] and not j["proved"] and not j["selectable"], "scope")
        require(j["direct_site_checked"] and j["caller"] == entry, "call site")
        require(0 < n == j["cases"] == j["expected_cases"] and j["region_calls"] > 0, "coverage")
        require(j["source_words"] == j["direct_linked_words"] == len(listing["code"]), "length")
        require(all(j[k] == listing[k] for k in ("source_blake3", "region_blake3")), "sources")
        require(j["direct_leaf_blake3"] == image and j["value_input_blake3"] == body, "body")
        if entry == "checked":
            require(j["caller_value_input_blake3"] == caller, "guarded caller")
        print(entry, n, "cases", j["region_calls"], "worker calls", flush=True)

    data = (w / "image").read_bytes()
    words = [int.from_bytes(data[i:i+4], "little") for i in range(0, len(data), 4)]
    with (w / "Question.lean").open("a") as q:
        q.write(f"\ntheorem image : Direct.trial.words = {words} := by decide +kernel\n")
    shutil.copy(HERE / "cfg" / (name + ".lean"), w / "Config.lean")
    for part in ("Question", "Prefix", "Clients", "Worker", "Config", "Arm", "Guard", "Main", "Controls"):
        path = w / (part + ".lean")
        if part not in ("Question", "Config"):
            shutil.copy(HERE / path.name, path)
        claims = []
        if part == "Main":
            claims = [("Resume.application", STD), ("Resume.contents", "[propext, Quot.sound]"),
                      ("Resume.bothCuts", STD)]
        success(*lean(w, path, export=True), claims)


def refusals(root):
    source = HERE / "part.lsrk"
    alias = root / "alias.lsrk"
    alias.write_text(source.read_text() + """
pub fn alias(edit dst: Slice[u32], cut: u32) -> u64:
\tfacets no_gc, fuel
\treturn last(src: dst, edit dst:, cut:)
""")
    result = subprocess.run([LASER, "check", alias], capture_output=True, text=True)
    require(result.returncode == 1 and "LSR1003" in result.stdout + result.stderr, "alias")
    for name, src, wrong in [("one", source, "two"), ("two", HERE / "doubled.lsrk", "one")]:
        result = subprocess.run([LASER, "test-region", src, HERE / (wrong + ".lsrm"),
                                 "--replay", root / name / "last", "--exact-body",
                                 "--caller", "last", "--json"], capture_output=True, text=True)
        verdict = json.loads(result.stdout)
        require(result.returncode == 1 and not verdict["passed"] and
                "dst[0]: graph" in verdict["error"] and "Pilot" in verdict["error"], verdict)
    print("Rejected alias and both mismatched graphs")


if __name__ == "__main__":
    root = Path(sys.argv[1]).resolve()
    root.mkdir()
    build.identity(root)
    digest_tool(root)
    build.run(root, "rustc", "-O", "--edition=2024", HERE / "oracle.rs", "-o", "oracle")
    for implementation in ("one", "rebound", "two"):
        pipeline(root / implementation, implementation)
    refusals(root)
