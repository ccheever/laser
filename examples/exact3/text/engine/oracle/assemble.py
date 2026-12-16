"""Join only what is needed by record calls and the standalone backends."""
from pathlib import Path
import os
import re

here = Path(__file__).resolve().parents[1]
scratch = Path(os.environ["TMPDIR"])


def link_contracts(source):
    # Both public fmod functions check the magnitude before calling this
    # private helper. The vendored file is unchanged. Make the call domain
    # explicit in the joined program, without changing its arithmetic.
    old="fn base_m_mod(a,b: u64,p: u32) -> u64:\n\tfacets fuel"
    assert source.count(old)==1
    return source.replace(old,old+"\n\trequires b!=0 and (p==52 or p==23)")


def assembly_paths(*, windows=True):
    tables = here / "vendor/tables"
    units = ("gen_lb", "gen_bidi", "gen_grapheme", "gen_script",
             "trie", "lb", "bidi", "grapheme", "script")
    paths = [here / "vendor/base/007/text.lsrk",
             here / "vendor/base/007/libm/integral.lsrk",
             here / "vendor/base/007/libm/remainder.lsrk",
             here / "vendor/layout/unit/types.lsrk", here / "vendor/layout/unit/lib.lsrk",
             *(tables / (name+".lsrk") for name in units),
             here / "shared.lsrk", here / "core/work.lsrk", here / "core/pages.lsrk",
             here / "core/grapheme.lsrk", here / "core/linebreak.lsrk"]
    if windows:
        paths.append(here / "core/windows.lsrk")
    return paths


def assemble(*, windows=True):
    paths = assembly_paths(windows=windows)
    source = "\n".join(re.sub('^from "shared.lsrk" import .*$', '', p.read_text(), flags=re.M)
                       for p in paths)
    source = link_contracts(source)
    # Only the adapter uses these typed calls. Rust supplies validated chars and str.
    source = re.sub(r"^fn (te_grapheme_(?:step|advance|start|new)|te_work_due_chunk|te_break_(?:new|push|allows)|te_(?:push_)?token|te_lb_write|te_lb_restore|te_lb_unpack|te_tokens_step|te_parts_(?:new|index|last_index|add|take)|te_page_charges|te_next_chunk|te_table_step)\(",
                    r"@export_abi\npub fn \1(", source, flags=re.M)
    (scratch / "engine.lsrk").write_text(source)
    return source


if __name__ == "__main__":
    assemble()


def integrated():
    """Use the same portable flow functions at the Rust ABI and in the joint build."""
    from groups import fragment, members, sections
    from seams import files
    # Portable group operations may use any published sibling. Retain a
    # single copy of both the layout and engine declarations in the ABI.
    source = assemble()
    schema = (here/"shared.lsrk").read_text()
    layout = (here/"vendor/layout/shared.lsrk").read_text()
    assert source.count(schema) == 1 and layout not in source
    source = source.replace(schema, layout + "\n" + schema)
    source += "\n" + "\n".join(fragment(p) for p in files()) + "\n"
    source += fragment(here/"core/inline.lsrk") + "\n" + fragment(here/"core/edges.lsrk") + "\n"
    source += "\n".join(fragment(p) for g in ["flow", *sections()] for p in members(g))
    (scratch / "engine.lsrk").write_text(source)
    return source
