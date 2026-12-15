"""A missing library call must be observable by the unchanged flex tests."""
import re
from adapter import seam_controls
from workspace import HERE, run


def harness(name, source, folder):
    """Instrument only the native test binding. Benchmarks use the emitted file."""
    if not (name.startswith("geo") and name.endswith("int")):
        return source
    group = name[3:-3] or "core"
    root = HERE/group
    paths = sorted(root.glob("*.lsrk")) if group == "core" else [
        root/p for p in (root/"SOURCES").read_text().splitlines()
    ]
    functions = set()
    for p in paths:
        functions.update(re.findall(r"^fn (fx_\w+)\(", p.read_text(), re.M))

    seeded = []
    def inject(match):
        label = match[1]
        if label not in functions:
            return match[0]
        seeded.append(label)
        return match[0] + '''
    static SKIP: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if *SKIP.get_or_init(|| std::env::var_os("FX_TEST_SKIP_K").is_some()) {
        eprintln!("skipped K ''' + label + '''");
        return Err(LaserError::Fail(13721));
    }'''
    body = re.sub(r"^pub fn (fx_\w+)\(.*?-> Result<.*?, LaserError> \{", inject, source.read_text(), flags=re.M)
    assert seeded, group
    path = folder/"guarded.rs"
    path.write_text(seam_controls.inject(body, group))
    return path


def reject_skip(cmd, work, env, label):
    # Run the same release artifacts twice. A failed build or a spurious
    # shell error does not establish that skipping a call was detected.
    cmd = list(cmd)
    cmd.insert(cmd.index("--"), "--no-fail-fast")
    p = run(*cmd, cwd=work, env={**env, "FX_TEST_SKIP_K":"1"},
            log=label+"-skip.log", success=False)
    skipped = sorted(set(re.findall(r"skipped K (fx_\w+)", p.stdout)))
    assert p.returncode and skipped and "test result: FAILED." in p.stdout, (label,p.stdout[-500:])
    print(label, "refused omitted K calls", skipped)
    return dict(command=" ".join(cmd), env={"FX_TEST_SKIP_K":"1"}, refused=True,
                observed_before_failure=skipped, shared=seam_controls.reject(cmd, work, env, label))
