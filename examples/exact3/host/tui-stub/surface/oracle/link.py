"""Limit scratch archive visibility to the ABI used by its caller."""
import subprocess


def localize(archive, owner=False):
    def symbols():
        text = subprocess.check_output(["nm","-g","--defined-only",archive],text=True)
        return {s.split()[-1] for s in text.splitlines() if " T " in s}
    before = symbols()
    public = ({s for s in before if s.startswith("laser_host_")} if owner
              else {"laser_tui_wire_message"})
    assert public and public <= before
    subprocess.run(["objcopy", *["--keep-global-symbol="+s for s in sorted(public)],
                    archive], check=True)
    assert symbols() == public
