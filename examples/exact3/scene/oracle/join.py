from pathlib import Path
import os
src=Path(__file__).resolve().parents[1]
modules="vendor/base/text vendor/base/codec vendor/schema/types types revision reorder_payload pixel_grid pixel_grid_tests symbol walk_stub producer presented_stack entry_index authored_inert_work bytes exgl record_layout codegen_layout layout_source wire_source motion_source shadow_source exgl_source sides read snapshot publication shadow motion row_pairs native_build debug_table native_source tier vector_build text".split()
vectors="navigation keys payload roles styles trace frames tabs exgl layouts apply wire pairs image_pairs traits tiers catalogue measure positions placements rich emit features refresh publication visits ui motion_source shadow_source exgl_source".split()

def assemble(replay=True):
    with open("scene.lsrk","w") as joined:
        for module in modules:
            print((src/(module+".lsrk")).read_text(),file=joined)
    if not replay: return
    with open("replay.lsrk","w") as joined:
        print(Path("scene.lsrk").read_text(),file=joined)
        print((src/"oracle/base_tests.lsrk").read_text(),file=joined)
        print((src/"oracle/boundaries.lsrk").read_text(),file=joined)
        print((src/"oracle/replay.lsrk").read_text(),file=joined)
        for name in vectors:
            data=Path(f"{name}.bin").read_bytes()
            assert data
            literal="".join(f"\\x{byte:02x}" for byte in data)
            print(f'@export_abi\nfn test_scene_vector_{name}() -> bool:\n\tfacets no_gc, fuel\n\treturn scene_replay_{name}(b"{literal}")\n',file=joined)

if __name__=="__main__":
    assemble()
