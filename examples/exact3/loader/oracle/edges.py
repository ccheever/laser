"""K-only witnesses shared by the four-arm suite and focused mutation trials."""
from pathlib import Path

def edges(name=None):
    files=sorted(Path("oracle/audit").glob("*.lsrk"))
    text="\n".join(p.read_text() for p in files if name is None or p.stem==name)
    return text.replace("EXLS_BODY_VECTOR","x"*21814)
