"""R11: compare K with the unmodified Rust crate on generated inputs.

Builds oracle/fuzz.rs, with its batch modules in oracle/fuzz/, against
the cargo-built exact-governs and the joined K static library, then runs
every entry point on COUNT seeded inputs (one million by default). Rust items the comparisons need are private:
`discover::lex`, `discover::path_attribute`, `tree::Ignore::skips` and the
package map of `checks::Workspace`. For them the pinned file is
compiled as a module of the fuzzer, unchanged, with one accessor appended;
`private()` checks that each module starts with the pinned file byte for byte.
"""
import json, os, shutil, subprocess
from pathlib import Path

ENTRIES = ["cite", "is_number", "matches", "relative", "record", "checks",
           "copies", "owners", "discover_lex", "ignore", "targets",
           "path_attribute", "workspace", "render", "run"]

ACCESSORS = {
    "discover": '''
// Appended by oracle/fuzz.py: the private lexer, as (kind, text) pairs.
pub fn oracle_lex(text: &str) -> Vec<(u32, String)> {
    lex(text)
        .into_iter()
        .map(|t| match t {
            Token::Ident(s) => (1, s),
            Token::Attr(s) => (2, s),
            Token::Open => (3, String::new()),
            Token::Close => (4, String::new()),
            Token::Semi => (5, String::new()),
            Token::Other => (6, String::new()),
        })
        .collect()
}

// Appended by oracle/fuzz.py: the private `#[path]` reader.
pub fn oracle_path_attribute(attrs: &[String]) -> Option<String> {
    path_attribute(attrs)
}
''',
    "checks": '''
// Appended by oracle/fuzz.py: the private package map Workspace::read builds.
pub fn oracle_packages(root: &Path) -> Result<Vec<(String, PathBuf)>, String> {
    Workspace::read(root).map(|w| w.packages.into_iter().collect())
}
''',
    "tree": '''
// Appended by oracle/fuzz.py: the private ignore lists and `skips`.
pub fn oracle_ignore(root: &Path, name: &str) -> (Vec<String>, Vec<String>, bool) {
    let ignore = Ignore::read(root);
    let skip = ignore.skips(name);
    (ignore.names, ignore.suffixes, skip)
}
''',
}


def private(rust, out):
    for name, accessor in ACCESSORS.items():
        original = (rust / "cli/governs/src" / f"{name}.rs").read_bytes()
        module = out / f"stock_{name}.rs"
        module.write_bytes(original + accessor.encode())
        assert module.read_bytes()[:len(original)] == original


def build(s, rust, libs, run):
    out = s / "fuzz"
    if out.is_dir():
        shutil.rmtree(out)
    elif out.exists():
        out.unlink()
    out.mkdir()
    shutil.copy(Path(__file__).with_name("fuzz.rs"), out / "main.rs")
    # The batches, one module per family, beside the root.
    for module in sorted(Path(__file__).with_name("fuzz").glob("*.rs")):
        shutil.copy(module, out / module.name)
    shutil.copy(Path(__file__).parent / "adapter/kjson.rs", out / "kjson.rs")
    private(rust, out)
    flags = ["--edition=2021", "-O", "-Cpanic=abort", "-L", str(s)]
    for path in sorted(set(Path(x).parent for x in libs.values())):
        flags.extend(["-L", str(path)])
    for name in ["serde", "serde_json", "toml", "exact_governs", "exact_op", "exact_diag"]:
        flags.extend(["--extern", name + "=" + libs[name]])
    env = dict(os.environ, WORK_DIR=str(s))
    p = subprocess.run(["rustc", str(out / "main.rs"), *flags, "-o", str(out / "fuzz")],
                       cwd=rust, env=env, capture_output=True, text=True)
    run.append(dict(cmd="rustc $WORK_DIR/fuzz/main.rs (oracle/fuzz.rs, oracle/fuzz/*.rs + unmodified discover.rs, tree.rs, checks.rs) -o $WORK_DIR/fuzz/fuzz", exit=p.returncode))
    if p.returncode:
        raise RuntimeError(p.stderr[-4000:])
    return out / "fuzz"


def fuzz(program, s, count, threads, run, entries=ENTRIES):
    report = {}
    for entry in entries:
        cmd = [str(program), "--count", str(count), "--threads", str(threads), entry]
        p = subprocess.run(cmd, capture_output=True, text=True, env=dict(os.environ, WORK_DIR=str(s)))
        print(p.stderr.strip()[-3000:], flush=True)
        run.append(dict(cmd=f"$WORK_DIR/fuzz/fuzz --count {count} --threads {threads} {entry}", exit=p.returncode))
        if p.returncode:
            report[entry] = dict(compared=0, failed=p.stderr.strip()[-3000:])
            continue
        (name, n), = json.loads(p.stdout).items()
        report[entry] = dict(compared=n, seed_threads=threads)
    shutil.rmtree(s / "fuzz-roots", ignore_errors=True)
    return report
