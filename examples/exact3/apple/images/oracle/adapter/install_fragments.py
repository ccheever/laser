from pathlib import Path
root=Path(__file__).resolve().parent
def fragment(name):
    return (root/name).read_text()

