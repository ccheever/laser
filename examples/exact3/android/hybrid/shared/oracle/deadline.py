"""Use the engine provider's private time record verbatim in the joined unit."""
from pathlib import Path


def declaration(root):
    types = (root / "vendor/engine/api/types.lsrk").read_text()
    start = types.index("record EaDeadline:")
    return types[start:types.index("\n\n",start)] + "\n"


if __name__ == "__main__":
    print(declaration(Path(__file__).resolve().parents[2]))
