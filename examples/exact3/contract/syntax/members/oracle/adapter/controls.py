"""Compile isolated call-K-then-return-stock faults into a disposable crate."""
import os
from pathlib import Path
import subprocess
import sys


def body(source, name):
    start = source.index("{", source.index("pub fn " + name + "("))
    end = start + 1
    depth = 1
    while depth:
        depth += (source[end] == "{") - (source[end] == "}")
        end += 1
    return start, end, source[start:end]


def seed():
    modules = {}
    for entry in Path("bindings.txt").read_text().splitlines():
        module, name = entry.split(".")
        modules.setdefault(module, []).append(name)
    keys = []
    for module, names in modules.items():
        rel = Path("contract/syntax/src") / (module + ".rs")
        path = Path("work") / rel
        assert path.resolve().is_relative_to(Path(os.environ["TMPDIR"]).resolve())
        source = path.read_text()
        stock = (Path(os.environ["RUST_TREE"]) / rel).read_text()
        if module == "anatomy":
            source += "\nuse crate::Expr;\n" + stock[stock.index("fn walk("):]
        if module == "idioms":
            source += "\n" + stock[stock.index("fn nearest_method("):stock.index("/// Why a list operation")]
        for name in names:
            start, end, adapted = body(source, name)
            original = body(stock, name)[2]
            key = module + "." + name
            if module == "test_steps" and name in ("word", "named"):
                selector = f'if $call {{"{key}.call"}} else {{"{key}.fetch"}}'
                keys.extend([key + ".call", key + ".fetch"])
            else:
                selector = f'"{key}"'
                keys.append(key)
            if key == "members.declared":
                adapted += ".collect::<Vec<_>>().into_iter()"
                original += ".collect::<Vec<_>>().into_iter()"
            discarded = adapted
            if name == "splice":
                discarded = adapted.replace("(host,at,block)", "(&mut host.clone(),at,block.clone())")
            if name == "take_marks":
                discarded = adapted.replace("marks(view)", "marks(&mut view.to_vec())")
            fault = ('{ if std::env::var("CS_FAULT").as_deref()==Ok(' + selector +
                     ') {let _k=' + discarded + '; ' + original + '} else { ' + adapted + ' } }')
            source = source[:start] + fault + source[end:]
        path.write_text(source)
    assert keys and len(set(keys)) == len(keys)
    Path("faults.list").write_text("\n".join(keys) + "\n")


def verify():
    reference = Path("answers.tsv").read_bytes()
    keys = Path("faults.list").read_text().splitlines()
    failures = []
    for key in keys:
        env = dict(os.environ, CS_FAULT=key, CS_ROUTES="fault.routes")
        ordinary = subprocess.run(["./fallback"], env=env, capture_output=True, check=True)
        assert ordinary.stdout == reference, key
        run = subprocess.run(["./fallback-probe"], env=env, capture_output=True)
        reason = "adapter ignored K result: "
        assert run.returncode and reason in run.stderr.decode(), (key, run.stderr)
        route = run.stderr.decode().split(reason)[1].splitlines()[0]
        failures.append(f"{key}\tidentical\t{route}\n")
    assert len({line.split("\t")[2] for line in failures}) == len(keys)
    Path("fallbacks.tsv").write_text("restored_body\tordinary_answers\trejected_at\n" + "".join(failures))
    print(len(keys), "adapter entries,", len(failures), "Rust fallbacks rejected")


if __name__ == "__main__":
    {"seed": seed, "verify": verify}[sys.argv[1]]()
