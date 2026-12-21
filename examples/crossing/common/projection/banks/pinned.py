"""Rebuild the published P reader and checker in a private directory."""
# @ref LLP 0049.017.014#chunk-contracts
from pathlib import Path
import os
import subprocess as sp
import sys

P = "7e8188a2d081b87250e0f4b27ff0a3074f252253"
# Published staging blobs from the December 20 P reports.
INPUTS = {
    "bootstrap.py": "41696d5511d77a056eea2eb235c7e6f77d252dc8",
    "laser.py": "d72291e8a9ca5fc8497cd70ada0f2ab606dd06b4",
    "carried.rs": "d30cf663a2de700d80c0526c349b5b3c3cf76efb",
    "file/host.patch": "61f9073a5118cb73fde94492149d8c24d317aa91",
    "file/refine.rs": "8031b44a39a35418592b3e75165ec36459fe9c04",
    "lookup/edits.rs": "10a46668dabf7893c3e4e9562d36a31b292c2ba6",
    "lookup/trace.patch": "8023028d63c4832b9dc9a1caf356287c865cfecf",
    "retain/Retention.lean": "df747d2603fec2cdd71dc294a5d9bb5b056de503",
    "retain/retain.c": "33aa1ac7226af49c2ff70e2d061a73f8cba6c677",
    "retain/retain.h": "70324a0a24437ea0d266eb746d2aa3a3573cf651",
    "retain/snapshots.lsrp": "fc6648fb8f25d1a062bb9bf0dbdbe5786eb0c2c2",
    "retain/test.py": "7e61131a6c3ecbed9af71bbab4e96403637a51fe",
    "retain/threads.c": "9b5b846bb8fae771b06702c8b6bc5c3f7ffd3ff4",
}


def checkout(repo, dst):
    sp.run(["git", "clone", "--shared", "--no-checkout", "--quiet", repo, dst], check=True)
    sp.run(["git", "restore", "--source="+P, "--worktree", "--", "p"], check=True, cwd=dst)
    for path, blob in INPUTS.items():
        data = sp.check_output(["git", "cat-file", "blob", blob], cwd=dst)
        local = dst/"p"/path
        local.parent.mkdir(exist_ok=True, parents=True)
        local.write_bytes(data)
    env = os.environ.copy()
    env.pop("CARGO_TARGET_DIR", None)
    sp.run([sys.executable, "-B", "p/bootstrap.py"], cwd=dst, env=env, check=True)


def generate(root, out):
    laser = [sys.executable, "-B", root/"p/laser.py"]
    src = root/"p/retain/snapshots.lsrp"
    proof = out/"proof"
    sp.run([*laser, "check", src, "--stats", "--proof", proof], cwd=out, check=True)
    roots = "publish acquire release length copy close drained heldBank address".split()
    for mode, suffix in [("header", "h"), ("c", "c")]:
        args = [a for r in roots for a in ("--root", r)]
        (out/("snapshots."+suffix)).write_bytes(sp.check_output(
            [*laser, mode, src, *args, "--replay", proof], cwd=out))


if __name__ == "__main__":
    repo, folder = (Path(p).resolve() for p in sys.argv[1:])
    checkout(repo, folder/"pinned")
    generate(folder/"pinned", folder)
