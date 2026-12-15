"""Check the exact base sources used by the lead and all landed groups."""
from pathlib import Path
import os
import sys

API=Path(__file__).resolve().parents[1]


def published():
    # A standalone archive of the crate in this lane still uses the
    # published snapshots from the checkout at the integration revision.
    local=API.parents[1]/"base/snapshot"
    if local.is_dir():
        return local
    if "LANE_ROOT" in os.environ:
        return Path(os.environ["LANE_ROOT"])/"laser/examples/exact3/base/snapshot"
    return local


def check(api=API, snapshots=None):
    if snapshots is None:
        snapshots=published()
    versions=sorted((p for p in snapshots.iterdir() if p.is_dir() and p.name.isdigit()),
                    key=lambda p:int(p.name))
    if not versions:
        raise ValueError(f"No published base snapshots in {snapshots}")
    latest=versions[-1].name
    failures=[]
    matched={}
    for folder in sorted(api.glob("**/vendor/base")):
        for path in sorted(folder.rglob("*")):
            if not path.is_file() or path.name=="SNAPSHOT.md":
                continue
            name=path.relative_to(api).as_posix()
            relative=path.relative_to(folder)
            if relative.parts[0].isdigit():
                relative=Path(*relative.parts[1:])
            data=path.read_bytes()
            matches=[p.name for p in versions
                     if (p/relative).is_file() and (p/relative).read_bytes()==data]
            matched[name]=matches
            print(name,"matches base",", ".join(matches) or "NONE",flush=True)
            if not matches or (folder==api/"vendor/base" and latest not in matches):
                failures.append(name)
            elif latest not in matches:
                print(f"{name} needs a group refresh to base {latest}",file=sys.stderr)
    if "vendor/base/table.lsrk" not in matched:
        failures.append("vendor/base/table.lsrk")
    if failures:
        raise ValueError(f"Unpublished base content or obsolete lead file: {failures}")
    return {"latest":latest,"matches":matched}


if __name__=="__main__":
    check()
