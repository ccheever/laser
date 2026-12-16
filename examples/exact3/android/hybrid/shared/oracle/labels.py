"""Private label providers are joined once with the Android writer."""
from pathlib import Path


def labels(root):
    model = (root / "vendor/model/tags.lsrk").read_text()
    store = (root / "vendor/location/store.lsrk").read_text()
    study = (root / "vendor/location/study.lsrk").read_text()
    verdicts, = (s for s in model.splitlines() if s.startswith("const MODEL_VERDICTS:"))
    reason = study[study.index("fn loc_reason("):study.index("fn loc_reason_id(")]
    parts = verdicts + "\n" + store[:store.index("fn loc_append(")] + reason
    return "\n".join("\t" * ((len(s) - len(s.lstrip(" "))) // 2) + s.lstrip(" ") for s in parts.splitlines()) + "\n"


if __name__ == "__main__":
    print(labels(Path(__file__).resolve().parents[2]))
