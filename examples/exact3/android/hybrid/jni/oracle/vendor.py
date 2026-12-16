"""Check byte identity with motion and the same numeric writer used by media."""
import hashlib
from pathlib import Path

root=Path(__file__).resolve().parents[2]
vendor=root/"jni/vendor"
motion=root/"../../motion"
for file in sorted(vendor.rglob("*.lsrk")):
    if file.name=="support.lsrk":
        declarations=(motion/"types.lsrk").read_text()+(motion/"shared/motion_style_core.lsrk").read_text()
        for line in file.read_text().splitlines()[1:]:
            assert line in declarations,line
        continue
    source=(motion/"programs"/file.name if file.name=="gesture_commit.lsrk" else root/"media/vendor/num"/file.name)
    assert source.read_bytes()==file.read_bytes(),file
    print(file.relative_to(root),"matches",source.relative_to(root),hashlib.sha256(file.read_bytes()).hexdigest())
