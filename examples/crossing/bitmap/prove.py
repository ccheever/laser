"""Run the application proof over both generated entries and the overflow control."""
import os
from pathlib import Path
import subprocess
import sys

HERE = Path(__file__).resolve().parent
TOOL = (HERE.parents[2]/"lean/LaserCheck/lean-toolchain").read_text().strip()
CARRY = HERE.parent/"boundaries/lanes/Carry.lean"


def prove(src, reject):
    # Reuse exactly the generic lane bound and its two supporting lemmas.
    # The later examples in Carry assume different packet numbers.
    shared, marker, _ = CARRY.read_text().partition("theorem forward ")
    assert marker and "theorem pop " in shared
    entry = (src/"native/caller.lean").read_text()
    (src/"Entry.lean").write_text(entry+"\n"+shared+"end Laser.Machine\n")
    env = dict(os.environ, LEAN_PATH=str(src), ELAN_TOOLCHAIN=TOOL)
    lean = ["lean","-j2","-M","2048","-DwarningAsError=true"]
    subprocess.run(lean+["-o","Entry.olean","Entry.lean"], cwd=src, env=env,
                   capture_output=True,text=True,check=True)
    schedule = "gold" if reject else src.name
    (src/"Schedule.lean").write_bytes((HERE/schedule/"Schedule.lean").read_bytes())
    subprocess.run(lean+["-o","Schedule.olean","Schedule.lean"], cwd=src, env=env,check=True)
    check = subprocess.run(lean+[HERE/"Pixels.lean"], cwd=src, env=env,
                           stderr=subprocess.STDOUT, stdout=subprocess.PIPE,text=True)
    (src/"proof.log").write_text(check.stdout)
    if reject:
        assert check.returncode != 0 and "128 ≤" in check.stdout, check.stdout[:500]
        assert "timeout" not in check.stdout
        subprocess.run(lean+[HERE/"Overflow.lean"],cwd=src,env=env,check=True)
        print("Refused the 128-word cap. See",src/"proof.log")
    else:
        assert check.returncode == 0, check.stdout[:500]
        claim = "'Laser.Machine.Caller.Pixels.pixels' depends on axioms: "
        assert check.stdout.strip() == claim+"[propext, Classical.choice, Quot.sound]"
        print(check.stdout.strip())


if __name__ == "__main__":
    assert __debug__
    for name in ["blue","gold"]:
        prove(Path(sys.argv[1]).resolve()/name,False)
    prove(Path(sys.argv[2]).resolve()/"overflow",True)
