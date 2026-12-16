"""Build independent copies of the paths from a test to a single faulty K body.

Share unmodified callees. A refusal requires a false return in the original
test, so a syntax error, trap or failed build cannot count as a killed fault.
"""
from pathlib import Path
import re

faults = [
    ("gc_sim_advance_around", "op==GC_VIEWS_TICK and ticked", "op==GC_VIEWS_TICK", "around_100"),
    ("gc_views_page_valid", "page.rows<=256", "page.rows<256", "page_find"),
    ("gc_views_page_space", "count>65536", "false", "page_store"),
    ("gc_views_page_space", "count>65536", "count>=65536", "page_store"),
    ("gc_views_same_lens", "shift_x or", "shift_x and", "comparison"),
    ("gc_lens_validate", "if not gc_views_finite(shift.x):",
     "if not gc_views_finite(shift.x) and gc_views_finite(shift.y):", "lens_384"),
    ("gc_lens_validate", "lens.fov_y<=zero",
     "(lens.fov_y<=zero and lens.near>zero)", "lens_384"),
    ("gc_views_restore", "id!=target", "id!=target and same_history", "rig_24"),
    ("gc_views_restore", "if not same_history:", "if not same_history and configured<=now:", "rig_24"),
    ("gc_kept_view_transfer", "if reason!=0: return reason",
     "if reason!=0 and gc_views_same_save(saved:, other:): return reason", "rig_24"),
    ("gc_sim_copy_audit", "live>0: return 8", "live>=0: return 8", "audit_64"),
    ("gc_sim_copy_audit", "allocated>=4 and live>0: return 8", "true: return 8", "audit_64"),
    ("gc_views_capacity_fits", "cross<=", "cross<", "audit_64"),
    ("gc_views_findings", "pages>=4", "pages>4", "findings_0"),
    ("gc_view_lit", "return true", "return false", "scene"),
    ("gc_views_anchor_find", "first>used", "first>=used", "anchor_admission"),
    ("gc_views_readers", "last or not only_last", "last and not only_last", "around_readers"),
    ("gc_views_same_save", "gc_views_match(bytes: saved, first: 0, needle: other)", "true", "bytes"),
    ("gc_views_anchor_find", "gc_views_match(bytes: names, first:, needle: name)", "true", "bytes"),
    ("gc_views_visit", "if plan==0:", "if plan==1:", "visit"),
    ("gc_views_look_name", "dst.len<18", "dst.len<=18", "lookup_name"),
    ("gc_views_findings", "findings[pos+1]=1", "findings[pos+1]=2", "findings_0"),
    ('gc_views_identity_slot', 'return id', 'return 0', 'ids_0'),
    ('gc_view_tick_ordered_instance', 'not gd_utf8(channel) or first>bytes.len', 'false', 'channel_utf8'),
    ('gc_view_tick_ordered_instance', 'not gd_utf8(channel) or', 'not gd_utf8(channel) and', 'channel_utf8'),
    ('gc_views_same_key', 'a.at.size.height!=b.at.size.height: return false', 'a.at.size.height!=b.at.size.height: return true', 'key_fields'),
    ('gc_views_attachment', 'not ready', 'true', 'policy_table'),
    ('gc_views_display', 'if installed:', 'if false:', 'policy_table'),
    ('gc_views_extent', 'result>zero', 'result>=zero', 'extent_0'),
    ('gc_views_extent', 'size-first-last', 'size-(first+last)', 'extent_0'),
    ('gc_views_ordinal', 'current+%1', 'current', 'ordinal_wrap'),
    ('gc_views_same_key', ' and p.prove_scratch==q.prove_scratch', '', 'key_fields'),
    ('gc_views_same_key', 'x.x!=y.x or', 'x.x!=y.x and', 'key_fields'),
    # target, original, replacement, failing test suffix
    ('gc_views_pixels', 'scale+half', 'scale-half', 'pixels_0'),
    ('gc_sim_copy_audit', 'allocated>=4 and live>0 and', 'allocated>4 and live>0 and', 'audit_0'),
    ('gc_sim_advance_around', 'op==GC_VIEWS_BEFORE and proceed',
     'op==GC_VIEWS_BEFORE or proceed', 'around_0'),
    ('gc_lens_validate', 'lens.height<=zero', 'lens.height<zero', 'lens_0'),
    ('gc_camera_new', 'reason==0', 'false', 'lens_0'),
    ('gc_sim_present', 'if different:', 'if not different:', 'proof_0'),
    ('gc_views_projection', 'if collapsed:', 'if false:', 'hold'),
    ('gc_views_restore', 'published>now', 'published>=now', 'private_rig'),
    ('gc_views_transfer', 'or not configured', 'and not configured', 'private_rig'),
    ('gc_views_anchor_store', 'name.len>names.len', 'name.len>=names.len', 'anchor_admission'),
    ('gc_view_resize', 'view.scale=scale', 'view.scale=1.0', 'resize_0'),
    ('gc_views_show', 'kept.before=kept.camera', 'kept.before=shot.camera', 'retry_0'),
    ('gc_views_apply', 'delta.kept+1', 'delta.kept+2', 'overlay_0'),
    ('gc_views_recover', 'unfinished and', 'false and', 'overlay_cancel'),
    ('gc_view_tick_ordered_instance', 'left<8', 'left<=8', 'overlay_cancel'),
]
for index in range(8, 13):
    faults.append(("gc_views_unpack_key", f"words[{index}]!=0", f"words[{index}]==0", "live_keys"))
for field in ("reduced_motion","increased_contrast","dark","prove_present","prove_scratch"):
    faults.append(("gc_views_settings", field+": false", field+": true", "initial"))
for field in ("attached","configured","published","stepped","showing","predecessor","moving","cut"):
    prefix = {"moving": "before: camera, ", "cut": "moving: false, "}.get(field, "")
    faults.append(("gc_view_new", prefix+field+": false", prefix+field+": true", "initial"))
for fn in ("gc_view_resize","gc_view_tick_cut_camera"):
    faults.append((fn, "return true", "return false", "initial"))
text = Path('tests.lsrk').read_text()
functions = {m[1]: m[0] for m in re.finditer(
    r'^fn (gc_\w+)\(.*(?:\n\t.*)*', text.replace('pub fn ', 'fn '), re.M)}
tests = {m[1]: m[0] for m in re.finditer(
    r'^pub fn test_gc_views_(\w+)\(.*(?:\n\t.*)*', text, re.M)}
call = re.compile(r'\b(gc_\w+)(?=\()')
for index, (target, old, new, case) in enumerate(faults):
    assert functions[target].count(old) == 1, (target, old)
    affected = {target}
    while True:
        extra = {name for name, body in functions.items()
                 if affected.intersection(call.findall(body))} - affected
        if not extra:
            break
        affected.update(extra)

    def clone(m):
        name = m[1]
        if name not in affected:
            return name
        alt = f'gc_views_fault_{index}_{name}'
        if name not in emitted:
            emitted.add(name)
            body = functions[name]
            if name == target:
                body = body.replace(old, new)
            print(call.sub(clone, body), '\n')
        return alt

    emitted = set()
    body = call.sub(clone, tests[case].replace('pub fn test_gc_views_'+case,
                                               f'fn gc_views_probe_{index}'))
    assert target in emitted
    print(body)
    print(f'pub fn test_gc_views_refuse_{index}_{target}() -> bool:')
    print(f'\treturn not gc_views_probe_{index}()')
