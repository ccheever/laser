from pathlib import Path
import re

def join():
    parts = []
    for line in Path("order").read_text().splitlines():
        source = Path(line).read_text()
        source = re.sub(r"^(?:  )+", lambda m: "\t" * (len(m[0])//2), source, flags=re.M)
        parts.append(re.sub(r'^from .* import .*$', '', source, flags=re.M))
    return "\n".join(parts)

if __name__ == "__main__":
    print(join())
