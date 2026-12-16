from pathlib import Path
import shutil


def stage(dest):
    for path in Path("sources.order").read_text().split():
        if path.startswith("vendor/"):
            shutil.copy(path,dest)
    waits=Path("vendor/waits/condition.lsrk").read_text()
    (dest/"waits.lsrk").write_text('from "text.lsrk" import base_validate\n'+waits)
    shutil.copyfile("vendor/carriers/wake.lsrk",dest/"carriers.lsrk")
    shutil.copyfile("../host_edits/lookup.lsrk",dest/"host_edits.lsrk")
