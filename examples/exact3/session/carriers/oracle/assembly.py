from pathlib import Path
import shutil


def assemble():
    imports, body = [], []
    for entry in Path("sources.order").read_text().split():
        if entry.startswith("vendor/"):
            continue
        for line in Path(entry).read_text().splitlines():
            if line.startswith("from "):
                imports.append(line.replace('"../shared/', '"'))
            else:
                body.append(line)
    return "\n".join(imports + body) + "\n"


def stage_imports(session, dest):
    shutil.copy(session / "types.lsrk", dest)
    for module in ("carrying", "starts", "app_startup", "module_factory",
                   "module_ask", "module_notice", "start_counter"):
        shutil.copy(session / "shared" / (module + ".lsrk"), dest)
