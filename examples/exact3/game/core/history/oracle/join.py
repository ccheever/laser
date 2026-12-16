"""Use the lead order. Select whole provider declarations called by History."""
from pathlib import Path
import re
import runpy


def parts(root, manifest='join'):
    return [root / n for n in (root / manifest).read_text().splitlines() if n and not n.startswith('#')]


def read(paths):
    return ''.join(f.read_text().rstrip() + '\n' for f in paths)


def production(core, group, extra='', graph=False):
    # Same transitive provider selection as queue/oracle/join.py. The lead
    # supplies the complete providers once in the crate-level build.
    body = read(parts(group)) + extra
    providers = read(parts(core, 'base/join') + parts(core / 'delivery')
                     + [core / 'world/world.lsrk', core / 'world/boundary.lsrk']
                     + parts(core / 'events') + parts(core / 'queue')
                     + [core / 'schema/registry.lsrk', core / 'vendor/game/data/traverse.lsrk'])
    # Use the lead's projection for the aggregate module. The separate
    # graph replay uses real imports from these same defining modules.
    shared = runpy.run_path(str(core / 'oracle/shared.py'))
    if not graph:
        providers += shared['joined'](history=True, views=True, delivery=True, saves=True, content=True, loadhooks=True)
    else:
        body = (group / 'oracle/imports.lsrk').read_text() + body
    providers += read([core / 'saves' / name for name in
                       ('head.lsrk', 'parse.lsrk', 'inspect.lsrk', 'plan.lsrk', 'routes.lsrk')])
    if not graph:
        providers += read([core / 'content' / name for name in
                           ('content.lsrk', 'look_rows.lsrk', 'command_value.lsrk', 'look_read.lsrk', 'authoring.lsrk')])
    if not graph:
        providers += read([core / 'views/policy.lsrk'])
    if extra:
        providers += read([core / 'schema/diagnostics.lsrk'])
    blocks = {}
    pattern = r'^(?:@export_abi\n)?(?:pub )?(?:fn|record|sum|const) (\w+).*\n(?:[\t ].*\n|\n|//.*\n)*'
    for m in re.finditer(pattern, providers, re.M):
        assert m[1] not in blocks, m[1]
        blocks[m[1]] = m[0]
    needed = set(re.findall(r'\w+', body)) | {'gc_sim_set_args', 'gc_queue_trace', 'gc_outbox_message',
                                              'gc_outbox_new', 'gc_delivery_new', 'gc_args_at',
                                              'gc_buffer_new', 'gc_look_rule', 'gc_payload_read',
                                              'gc_payload_pool', 'gc_payload_put', 'gc_payload_write',
                                              'gc_calls_present', 'gc_field_empty', 'gc_resize_empty',
                                              'gc_calls_view', 'gc_game_register_list', 'gc_rebuild_new',
                                              'gc_calls_new', 'gc_game_register_new', 'gc_events_store',
                                              'gc_events_release', 'gc_capability_checkpoint', 'gc_probe_new', 'gc_boundary_retire', 'gc_capability_find', 'gs_column_allocate', 'gs_column_write', 'gs_kind_empty', 'gs_kind_install', 'gs_stage_scalar', 'gds_fragment_scope', 'gds_fragment_write',
                                              'gc_content_empty_work', 'gc_seal_read', 'gc_seal_capture', 'gc_seal_blob',
                                              'gc_load_check', 'gc_load_accepts', 'gc_loadcontent_prepare', 'gc_registration_supplied', 'gc_content_add', 'gc_pending_argument_slice', 'gc_pending_edit_slice', 'gc_pending_remove_slice', 'gc_pending_copy_slice', 'gc_bake_read', 'gc_overlay_live', 'gc_overlay_read', 'gc_overlay_retire', 'gc_overlay_seal', 'gc_simread_new', 'gc_simread_empty', 'gc_simread_finish', 'gc_roots_new', 'gc_roots_open', 'gc_roots_drop', 'gc_roots_next', 'gc_roots_ack', 'gc_roots_finish', 'gc_captured_slot', 'gc_captured_hold', 'gc_captured_drop', 'gc_captured_finish', 'gc_factory_bind', 'gc_paths_new', 'gc_paths_commit', 'gc_identity_list', 'gc_identity_probe', 'gc_identity_read', 'gc_identity_write', 'gc_build_description'}
    while True:
        count = len(needed)
        for key in list(needed):
            if key in blocks:
                needed.update(re.findall(r'\w+', blocks[key]))
        if len(needed) == count:
            break
    prelude = ''.join(block for name, block in blocks.items() if name in needed)
    if graph:
        # GDReader comes from the same codec sibling used by argwire.
        for symbol in ['gd_fnv', 'gd_fnv1a', 'GDReader', 'GcSavesParsed', 'GcBlockResult', 'gc_lz_decompress', 'gc_saves_parse',
                       'GcTick', 'GcEntity', 'GcSpan', 'GcMessage', 'GcCueKey', 'GcCue',
                       'gc_delivery_message', 'gc_delivery_cue', 'gd_utf8', 'gc_saves_head', 'GcSavesHead']:
            prelude = prelude.replace(blocks[symbol], '')
        return (group / 'oracle/imports.lsrk').read_text() + prelude + read(parts(group)) + extra
    return prelude + body
