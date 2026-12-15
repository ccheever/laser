"""A closed command fixture. Never invoke the system simulator."""
import json
import os
from pathlib import Path
import sys

args=sys.argv[1:]
assert args[0]=="simctl"
case=os.environ["DEVICE_CASE"]
log=Path(os.environ["TMPDIR"])/"calls"
prior=[json.loads(s) for s in log.read_text().splitlines()]
with log.open("a") as stream:
    print(json.dumps(args),file=stream)
verb=args[1]
nth=1+sum(row[1]==verb for row in prior)
if verb=="list":
    if args[2]=="devicetypes":
        print(Path(os.environ["INVENTORY"]).read_text())
    else:
        rows=[dict(udid=id, name="iPhone",state="Booted" if id=="held" else "Shutdown",
                   deviceTypeIdentifier=os.environ["DEVICE_TYPE"]) for id in ("held","human")]
        print(json.dumps({"devices":{os.environ["RUNTIME_ID"]:rows}}))
elif verb=="get_app_container" and case=="start":
    print(os.environ["TMPDIR"])
elif verb=="launch":
    print("app: 321" if case=="pure" else "invalid pid")
elif verb=="create":
    if case=="no-create": sys.exit(3)
    print("fixture-"+str(nth))
elif verb=="boot":
    if case=="discover":
        print("current state: Booted",file=sys.stderr)
        sys.exit(1)
    if case in ("fresh","cleanup","exhaust") or (case=="retry" and nth==1) or (case in ("recover","reinstall") and nth==2):
        sys.exit(6)
elif verb=="shutdown" and case in ("shutdown","dispose","cleanup"): sys.exit(7)
elif verb=="delete" and case in ("dispose","cleanup"): sys.exit(8)
elif verb=="spawn":
    if args[3]=="launchctl": print("state = running")
    elif args[3]=="log":
        print("Filtering the log data")
        print(json.dumps(dict(subsystem="org.exact.launch",eventMessage='{"ok":true}',processID=123)))
elif verb not in ("install","get_app_container","bootstatus","shutdown","delete","ui","openurl","io"):
    sys.exit(9)
