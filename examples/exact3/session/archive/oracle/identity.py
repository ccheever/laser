"""Fingerprint all inputs to the copied Wasm mutation driver."""
from pathlib import Path
from hashlib import sha256
import os
from assembly import providers


def fingerprint(root=Path(".")):
    files = [root / name for name in ("sources.order", "base.order", "oracle/seed.py",
                                      "oracle/assembly.py", "oracle/wasm.js")]
    for folder in ("", "vendor/base", "vendor/studio", "oracle"):
        files.extend(sorted((root / folder).glob("*.lsrk")))
    hashes = {str(f.relative_to(root)): sha256(f.read_bytes()).hexdigest() for f in files}
    hashes.update({"session/" + f.name: sha256(f.read_bytes()).hexdigest() for f in providers})
    hashes["pin"] = os.environ.get("K_PIN") or os.environ["LASER_PIN"]
    return sha256("".join(f"{key}\t{hashes[key]}\n" for key in sorted(hashes)).encode()).hexdigest()


if __name__ == "__main__":
    print(fingerprint())
