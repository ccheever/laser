"""Guard the Rust overlay against a missed replacement at the pinned source."""
import re

FOLDED = {"selects_style", "native_kind", "scene_table", "has_reorder_handle",
          "ancestor_nodes", "accessibility_rows", "names_role", "native_style_group"}
CALLERS = {
    "classifies_accounts": "self.0",
    "has_seek": "self.0",
    "swift": "swift_registry(",
    "emit": "emit_registry(",
    "style_refusals": "style_refusals_for_tier(",
    "style_refusals_for_tier": "style_refusals_for_product(",
}
INDIRECT = {
    "required_plan_links": "typed_links(",
    "required_collection_links": "typed_links(",
    "origin_open": "clock_entries(",
    "constructor": "at_origin_recipe(",
    "features": "at_origin_recipe(",
}
INLINE = "separator_keys_follow_the_authored_handler_without_selecting_fields"


def functions(source):
    # At this pin all free functions and impl methods use a closing
    # brace in the signature's column. Check the census on every run.
    result = {}
    for item in re.finditer(r"^(    |)(?:pub(?:\(crate\))? )?fn (\w+)\b", source, re.M):
        block = source[item.start():]
        end = re.search("^" + item[1] + r"\}", block, re.M)
        if not end or item[2] in result:
            raise ValueError(f"ambiguous selection function {item[2]}")
        result[item[2]] = block[:end.end()]
    return result


def audit(before, after):
    """Structural check only. Runtime bypass tests are independent."""
    old, new = functions(before), functions(after)
    if len(old) != 91 or old.keys() - new.keys() != FOLDED:
        raise ValueError("unexpected selection inventory")
    if any(token in after for token in ("STYLE_LABELS", "exact_origin_view_open", "PRESENTERS", "presenter!", "apple_links!", "link_table.rs", " NAMES[")):
        raise ValueError("retained the Rust presenter classification table")
    preserved = {name for name in old.keys() & new.keys() if old[name] == new[name]}
    if preserved != set(CALLERS) | {INLINE}:
        raise ValueError(f"unexpected unchanged selection bodies {sorted(preserved)}")
    for name, fragment in {**CALLERS, **INDIRECT}.items():
        if fragment not in new[name]:
            raise ValueError(f"changed selection forwarding path {name}")
    direct = old.keys() - FOLDED - preserved - INDIRECT.keys()
    for name in direct | {"clock_entries", "at_origin_recipe", "typed_links", "style_label"}:
        if "at_selection_" not in new[name]:
            raise ValueError(f"missing selection call in {name}")
    return {"original": len(old), "direct": sorted(direct), "indirect": INDIRECT,
            "folded": sorted(FOLDED), "preserved_accessors_and_calls": CALLERS,
            "preserved_test": INLINE}
