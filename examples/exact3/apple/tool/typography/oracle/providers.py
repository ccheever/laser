"""Use intact declarations in the lead's dependency order, only in scratch."""
from pathlib import Path
import sys
sys.path.insert(0,str(Path("..").resolve()/"oracle"))
from projections import selected
sys.path.pop(0)

def providers():
    text=Path("../vendor/base/text.lsrk")
    snapshot=max(p for p in Path("../../../base/snapshot").iterdir() if p.name.isdigit())
    assert text.read_bytes()==(snapshot/text.name).read_bytes()
    print("Provider text matches base",snapshot.name,flush=True)
    parts=[selected(text.read_text(),"base_find base_scalar base_validate"),
           selected(Path("../vendor/apple/stamp/classify.lsrk").read_text(),"ast_heading"),
           selected(Path("../selection/properties.lsrk").read_text(),"at_selection_has_prop"),
           Path("../selection/styles.lsrk").read_text(),
           selected(Path("../devices/common.lsrk").read_text(),"at_devices_bad at_devices_put"),
           selected(Path("../devices/commands.lsrk").read_text(),"at_devices_arg at_simulator_free_first"),
           selected(Path("../devices/tree.lsrk").read_text(),"at_simulator_tree")]
    return "\n".join(parts)+"\n"
