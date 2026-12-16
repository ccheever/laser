"""Keep the original panic locations and excerpts from each failed Rust target."""
from pathlib import Path
import os, re


def excerpts(log, name):
    text = log.read_text(errors="replace")
    for key in ("TMPDIR", "CARGO_TARGET_DIR", "RUST_TREE", "HOME"):
        if os.environ.get(key):
            text = text.replace(os.environ[key], "$" + key)
    for part in re.split(r"(?m)^ +Running ", text):
        if not part.strip():
            continue
        target = part.splitlines()[0].split(" (")[0]
        for case in re.finditer(r"(?m)^---- (.*?) stdout ----\n", part):
            message = re.split(r"(?m)^---- |^failures:$|^test result:", part[case.end():], 1)[0]
            lines = [s for s in message.splitlines() if s.strip() and not s.startswith("note: run with")]
            # The exhaustive feed test prints one JSON object per batch.
            # Retain the first report and the panic, even for hundreds of batches.
            panic = next((i for i, s in enumerate(lines) if "panicked at " in s), 0)
            if panic > 2:
                lines = lines[:2] + ["[...]"] + lines[panic:]
            yield f"[{name} / {target}] {case[1]}"
            for s in lines[:8]:
                yield s if len(s) <= 450 else s[:440] + " [...]"
            yield ""
        if "test result:" not in part:
            for line in part.splitlines():
                if line.startswith(("error:", "error[", "  process didn't exit successfully")):
                    yield line[:450]


def collect(labels):
    work = Path(os.environ["TMPDIR"])
    lines = [line for name in labels for line in excerpts(work/(name+".log"), name)]
    Path("oracle/failures.txt").write_text("\n".join(lines).rstrip()+"\n")
