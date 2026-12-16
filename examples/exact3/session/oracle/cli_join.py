"""Install both implementations into one temporary session crate.

The writer supplies the connection protocol, dispatch policy and display
helpers. The lead supplies complete input and settlement loops, projections
and diagnostic builders. Joint compilation gives those functions a separate
ABI prefix. Keep one public Rust entry per original handler.
"""
import os
from pathlib import Path
import re
import runpy


def function(source,name):
    header=re.compile(r"^[ \t]*(?:(?:pub|pub\(crate\)) )?fn "+name+r"[(<]",re.M)
    matches=list(header.finditer(source))
    assert len(matches)==1,(name,len(matches))
    match,=matches
    end=source.index("\n}",match.end())+2
    return source[match.start():end]


def install(tree):
    cli=Path(tree).resolve()/"session/src/cli.rs"
    original=cli.read_text()
    root=Path(__file__).resolve().parent.parent
    lead=runpy.run_path(str(root/"cli/oracle/adapter/install.py"))
    names=lead["install"](tree)
    projected,modules=cli.read_text().split("\nmod k_close {",1)
    modules="mod k_close {"+modules
    cwd=Path.cwd()
    try:
        os.chdir(root/"commands")
        source=runpy.run_path("oracle/adapter/install.py")["project"](original)
    finally:
        os.chdir(cwd)
    source=source.replace("use crate::client::Client;","use crate::client::Client;\nuse ses_bindings as k;")
    # The group extracts app_at for use by both attach and undo.
    # Preserve it and project the no-app error in place.
    source=source.replace('explained(ids::SESSION_NO_APP, message).expected("an app directory")',
                          'k_close::refused(13,0,"",None)').replace('    let message = "no app.contract in the current directory";\n','')
    replaced=[]
    for name in [*names,"asked","find","clock","acted"]:
        if name=="edits_not_saved":
            assert "fn edits_not_saved(" not in source
            continue
        source=source.replace(function(source,name),function(projected,name))
        replaced.append(name)
    if "mod k_input {" in modules:
        source=source.replace(function(source,"scroll"),function(projected,"scroll"))
        replaced.append("scroll")
    source=(source+"\n"+modules).replace("ses_bindings::ses_cli_","ses_bindings::ses_lead_cli_")
    assert "k::ses_cli_next" in source and "ses_bindings::ses_lead_cli_step" in source
    cli.write_text(source)
    return sorted(replaced)
