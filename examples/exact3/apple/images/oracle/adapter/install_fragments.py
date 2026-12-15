"""Load the Rust fragments used only by the temporary adapter."""
from pathlib import Path
root=Path(__file__).resolve().parent
def fragment(name):
    return (root/name).read_text()
