"""Trim unrelated workspace members (including the git-only JS toolchain).
All fixtures, sources, dependency versions and profiles come from the pin.
"""
from pathlib import Path
import os, shutil, subprocess, re
root = Path(os.environ["RUST_TREE"]).resolve()
work = Path("work")
work.mkdir()
for child in root.iterdir():
    if child.name not in {"contract", "Cargo.toml", "Cargo.lock", ".git", "target", ".cargo"}:
        (work/child.name).symlink_to(child)
(work/"contract").mkdir()
for child in (root/"contract").iterdir():
    dst = work/"contract"/child.name
    if child.name in {"syntax", "validate", "lower", "types", "analyze", "cli"}:
        shutil.copytree(child,dst)
        # Keep all syntax users in this workspace. Dependencies outside
        # contract remain external, without their unrelated dev-dependencies.
        def external(m):
            if m[1]=="../../modules/schema":
                return 'path = "../../module-schema"'
            return 'path = "' + (child / m[1]).resolve().as_posix() + '"'
        manifest=dst/"Cargo.toml"
        manifest.write_text(re.sub(r'path *= *"(\.\./\.\./[^"]+)"',external,manifest.read_text()))
        if child.name=="cli":
            # The selected compiler integration targets do not link the
            # separate runtime test runner (which requires a git checkout).
            manifest.write_text(manifest.read_text().split("exact-core-engine =")[0])
    else:
        dst.symlink_to(child)
# Keep the driver's other syntax consumer on the very same adapter.
shutil.copytree(root/"modules/schema", work/"module-schema")
manifest=work/"module-schema/Cargo.toml"
manifest.write_text(manifest.read_text().replace("../../plan",(root/"plan").as_posix())
                    .replace("../../contract/syntax","../contract/syntax"))
config = re.sub(r"(?m)^.*\{ git = [^\n]+$", "", (root/"Cargo.toml").read_text())
(work/"Cargo.toml").write_text('[workspace]\nmembers = ["contract/syntax","contract/validate","contract/analyze","contract/types","contract/lower","contract/cli"]\nresolver = "2"\n' + config[config.index('[workspace.package]'):])
shutil.copyfile(root/"Cargo.lock",work/"Cargo.lock")
subprocess.run(["cargo","metadata","--offline","--format-version","1"],cwd=work,check=True,stdout=subprocess.DEVNULL)
def packages(folder):
    return set(re.findall(r'\[\[package\]\]\nname = .*\nversion = .*\n(?:source = .*\nchecksum = .*\n)?',(folder/"Cargo.lock").read_text()))
assert packages(work)<=packages(root)

# These unmodified driver modules are independent of the engine test runner.
tests = work/"contract/cli/tests"
modules = ["library_rules","scope_review","control_roles","refusal_remedies","diagnostic_edits","declared_source"]
# This one stand-alone case in the vocab module only calls compile(). Other
# cases in that module launch a TypeScript-enabled binary.
vocab=(tests/"it/vocab.rs").read_text()
start=vocab.index("#[test]\nfn contextual_attributes_are_refused_elsewhere()")
case=vocab[start:vocab.index("\n}\n",start)+3]
(tests/"tree_it.rs").write_text("".join(f'#[path = "it/{m}.rs"] mod {m};\n' for m in modules))
(tests/"tree_contextual.rs").write_text(case)
(tests/"tree_miswiring.rs").write_text('#[path = "it/miswiring.rs"] mod miswiring;\n')
