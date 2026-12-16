"""Only declarations missing from the selection projection. Check byte identity before building."""
from pathlib import Path
import sys,os
parent=Path(os.environ.get("ADMISSION_PARENT","..")).resolve()
sys.path.insert(0,str(parent/"oracle"))
from projections import selected, declarations

supplement={
    "vendor/core/clock.lsrk":"cp_clock_minutes",
    "vendor/core/words.lsrk":"cp_native_ci cp_native_tables_is_alertdialog_role cp_native_tables_is_popover_command cp_native_tables_is_popover_hide_action cp_native_tables_uikit_refuses_popover_root cp_native_tables_uikit_admits_popover_close",
    "vendor/scene/reorder_payload.lsrk":"scene_utf8",
    "vendor/scene/walk_stub.lsrk":"scene_blank scene_authored",
    "vendor/schema/bars.lsrk":"sc_facts sc_span_valid sc_tree SC_UNSHOWN sc_heading sc_header",
}

def extra():
    return "// Intact declarations supplementing selection. Verified by oracle/project.py.\n"+"\n".join(
        selected(Path(path).read_text(),names) for path,names in supplement.items())

def standalone():
    # The lead includes these in selection. Use the same projections when testing alone.
    sources=["vendor/kernel/schema/common.lsrk","vendor/kernel/schema/control.lsrk",
             "vendor/engine/core_plan/sites/clock.lsrk","vendor/engine/core_plan/native/words.lsrk",
             "vendor/scene/walk_stub.lsrk","vendor/plan/types.lsrk","vendor/plan/entry.lsrk",
             "vendor/plan/reader.lsrk","vendor/plan/code/layout.lsrk","vendor/plan/code/decode.lsrk"]
    return selected((parent/"vendor/engine/core_plan/native/tables.lsrk").read_text(),"cp_presentation_selects")+"\n"+selected(Path(parent,sources[0]).read_text(),"SC_NONE sc_eq sc_utf8 sc_flag")+"\n"+"\n".join(declarations(Path(parent,p).resolve(),Path(parent,p).read_text()) for p in sources[1:])
