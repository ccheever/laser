"""Stage the lead's library or the resident group's eleven-group integration test."""
import hashlib
from pathlib import Path
import shutil

# Keep the same group set as the previous resident replay, in published order.
RESIDENT = {"checks","archive","sources","waits","carriers","transport",
            "jobs","editing","history","selection","resident"}


def stage(session, tmp, groups, focused):
    root = Path(tmp)/"exact3/session"
    root.mkdir(parents=True)
    providers = {}
    for name in groups + ["types.lsrk", "shared", "oracle", "registry_join.lsrk"]:
        if not focused or name not in ("checks", "editing"):
            (root/name).symlink_to(session/name)
            continue
        # Keep the group checks on byte identity. Only the private stage
        # uses current Contract and Forma dependencies pending a vendor sync.
        shutil.copytree(session/name, root/name)
        vendor = root/name/"vendor"
        for directory in vendor.iterdir():
            target = root.parent/directory.name
            if not target.exists() and (session.parent/directory.name).is_dir():
                target.symlink_to(session.parent/directory.name)
        for rel in (["contract/syntax/members/test_steps.lsrk"] if name=="checks" else
                    ["forma/edit/roles.lsrk","forma/edit/declarations.lsrk","forma/edit/packet.lsrk"]):
            upstream = session.parent/rel
            copy = vendor/rel
            if upstream.read_bytes() != copy.read_bytes():
                providers[str(Path(name)/"vendor"/rel)] = hashlib.sha256(upstream.read_bytes()).hexdigest()
                shutil.copyfile(upstream, copy)
        if name=="editing" and "editing/vendor/forma/edit/packet.lsrk" in providers:
            # These private diagnostic helpers moved to Forma's wide module.
            # The rest of that module is the separate streaming API.
            wide = session.parent/"forma/edit/wide.lsrk"
            body = wide.read_text().split("fn forma_edit_agree(",1)[0]
            assert "fn forma_edit_wide_error(" in body
            providers["forma/edit/wide.lsrk"]=hashlib.sha256(wide.read_bytes()).hexdigest()
            (root/name/"wide.lsrk").write_text(body)
            with (root/name/"sources.order").open("a") as order:
                order.write("wide.lsrk\n")
    return root, providers
