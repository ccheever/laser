from pathlib import Path
import os, re

def join():
    parts = []
    for line in Path("order").read_text().splitlines():
        path = Path(line)
        if line.startswith("../") and os.environ.get("DIST_PEER"):
            path = Path(os.environ["DIST_PEER"])/line[3:]
        source = path.read_text()
        if line == "vendor/base/json.lsrk":
            source = "\n".join(m[0] for m in re.finditer(
                r"^(?:pub )?fn (?:base_unit|base_unquote|base_space)\b[^\n]*(?:\n+\t[^\n]*)*",source,re.M))
        source = re.sub(r"^(?:  )+", lambda m: "\t" * (len(m[0])//2), source, flags=re.M)
        parts.append(re.sub(r'^from .* import .*$', '', source, flags=re.M))
    return "\n".join(parts)

if __name__ == "__main__":
    print(join())
