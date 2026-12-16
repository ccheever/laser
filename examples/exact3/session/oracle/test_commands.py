"""Exercise the joined adapter installer without touching either source tree."""
import ast
import os
from pathlib import Path
import runpy
import shutil
import tempfile
from index import command_adapter


def main():
    rust=Path(os.environ["RUST_TREE"])/"session/src/cli.rs"
    original=rust.read_bytes()
    checks=Path("checks/oracle/adapter/__init__.py")
    published=checks.read_bytes()
    with tempfile.TemporaryDirectory(dir=os.environ["CARGO_TARGET_DIR"]) as td:
        root=Path(td)
        script=root/checks
        script.parent.mkdir(parents=True)
        script.write_bytes(published)
        command_adapter(root/"checks")
        ast.parse(script.read_text())
        assert script.read_text().count('report["joined_groups"].append("commands")')==1
        installed=root/"tree/session/src/cli.rs"
        installed.parent.mkdir(parents=True)
        shutil.copyfile(rust,installed)
        adapter=root/"oracle/cli_join.py"
        replaced=runpy.run_path(str(adapter))["install"](root/"tree")
        source=installed.read_text()
        assert "use exact_session::api" not in source
        assert source.count("pub(crate) fn not_saved(")==1 and "k_close::not_saved(left)" in source
        assert len(set(replaced))==len(replaced)==17
        for binding in ("refused","not_saved","clock","clock_time","settled_at","released","settle","turn_refusal","step","step_fields"):
            assert "ses_bindings::ses_lead_cli_"+binding+"(" in source
        for name in ("next","begin","show","set_token","set_style","leases","turns_recorded","close","inspect"):
            assert "k::ses_cli_"+name+"(" in source,name
        for line in ("fn edits_not_saved(", "fn report_reply_refusal(outcome: &mut Outcome, verdict: Verdict, cause: Option<&str>) {\n    outcome.result",
                     'word.strip_prefix(\'+\')', "turns.iter().fold(0.", "before.contains(&w.capability.ticket)", "rfind(|r| r.turn == t.index)", "String::from_utf8_lossy(&w.body)"):
            assert line not in source,line
        assert script.read_bytes()!=published and checks.read_bytes()==published
        assert rust.read_bytes()==original
        print("Installed",len(replaced),"command replacements in the scratch session")


if __name__=="__main__":
    main()
