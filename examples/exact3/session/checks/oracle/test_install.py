"""Different generated inputs must never select the same Cargo package."""
import os
from pathlib import Path
import re
import tempfile
from unittest.mock import patch
from importlib import import_module
installer=import_module("adapter.install")


def key(base,case,archive,interface):
    tree=base/case
    session=tree/"session"
    session.mkdir(parents=True)
    (session/"Cargo.toml").write_text('[package]\nname = "exact-session"\n[dependencies]\n')
    (tree/"Cargo.lock").write_text('[[package]]\nname = "exact-session"\ndependencies = [\n]\n')
    (tree/"libsession.a").write_bytes(archive)
    (tree/"session.rs").write_text(interface)
    with patch.object(installer,"overlays",return_value={}), patch.object(installer,"connect"):
        installer.install(tree,tree)
    output=session/"ses_bindings"
    pkg=re.search(r'^name = "(ses_bindings_\w+)"$',(output/"Cargo.toml").read_text(),re.M)[1]
    assert (tree/"Cargo.lock").read_text().count('"'+pkg+'"')==2
    assert 'package = "'+pkg+'"' in (session/"Cargo.toml").read_text()
    assert "static="+pkg in (output/"build.rs").read_text()
    assert (output/("lib"+pkg+".a")).read_bytes()==archive
    assert (output/"lib.rs").read_text()==interface
    return pkg


if __name__=="__main__":
    with tempfile.TemporaryDirectory(dir=os.environ["CARGO_TARGET_DIR"]) as stage:
        base=Path(stage)
        first=key(base,"checks",b"native","bindings")
        assert key(base,"repeated",b"native","bindings")==first
        assert key(base,"new-library",b"changed","bindings")!=first
        assert key(base,"new-interface",b"native","changed")!=first
        print("Cargo identities follow archive and generated interface across workspaces")
