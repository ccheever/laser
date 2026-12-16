"""Restrict cross-file visibility to the combined module when source joining."""
from pathlib import Path
import re

directory = Path(__file__).resolve().parents[1] / 'shared'


def data_module(path, source):
    """Keep generated Data internals module-local in the single-file build."""
    private = source.split('// Private copies of game/data declarations.\n')
    assert len(private) == 2 and 'pub ' not in private[1]
    names = re.findall(r'^(?:fn|record|const) (\w+)', private[1], re.M)
    return private_symbols(path, source, names)


def private_symbols(path, source, names):
    assert names and len(names) == len(set(names))
    # Only rewrite complete identifiers in code. The byte strings and
    # comments are data, and the Gds interface belongs to the provider.
    prefix = 'gc_' + path.stem + '_'
    symbols = {name: prefix + name for name in names}
    token = r'//[^\n]*|b"(?:[^"\\]|\\.)*"|\b\w+\b'
    return re.sub(token, lambda m: symbols.get(m[0], m[0]), source)


def internal(path):
    source = path.read_text()
    if path.parent != directory:
        return source
    # Exporting a function that borrows an arena is not a host ABI.
    # This projection leaves all bodies and record fields unchanged.
    if path.name == 'page_layout.lsrk':
        source = source.replace('@export_abi\n', '')
    assert '@export_abi' not in source
    # Shared siblings already appear once in the ordered manifest.
    for line in source.splitlines(keepends=True):
        if line.startswith('from '):
            dependency = line.split('"')[1]
            if dependency == 'data_codec.lsrk':
                assert (directory.parent/'history/vendor/game/data/wire.lsrk').is_file()
            elif dependency == 'save_parser.lsrk':
                assert (directory.parent/'saves/parse.lsrk').is_file()
            elif dependency == 'projection_ops.lsrk':
                assert (directory.parent/'looks/directory.lsrk').is_file()
            elif dependency == "maker_ops.lsrk":
                assert (directory.parent/"content/content.lsrk").is_file()
            elif dependency == "anchor_ops.lsrk":
                assert (directory.parent/"events/contacts.lsrk").is_file()
            elif dependency == "mail_ops.lsrk":
                assert (directory.parent/"delivery/values.lsrk").is_file()
            elif dependency == "break_ops.lsrk":
                assert (directory.parent/"frames/present.lsrk").is_file()
            elif dependency == "wake_ops.lsrk":
                assert (directory.parent/"frames/scopes.lsrk").is_file()
            elif dependency == "rig_ops.lsrk":
                assert (directory.parent/"views/policy.lsrk").is_file()
            elif dependency == "root_ops.lsrk":
                assert (directory.parent/"history/checkpoints.lsrk").is_file()
            elif dependency == "plan_ops.lsrk":
                assert (directory.parent/"saves/plan.lsrk").is_file()
            elif dependency == "capture_ops.lsrk":
                assert (directory.parent/"history/resources.lsrk").is_file()
            elif dependency == "pagehash_ops.lsrk":
                assert (directory.parent/"pages/changes.lsrk").is_file()
            elif dependency == "bake_ops.lsrk":
                assert (directory.parent/"content/look_read.lsrk").is_file()
            elif dependency == "loadcontent_ops.lsrk":
                assert (directory.parent/"content/content.lsrk").is_file()
            elif dependency == "summary_ops.lsrk":
                assert (directory.parent/"frames/shared.lsrk").is_file()
            elif dependency == "listing_ops.lsrk":
                assert (directory.parent/"content/authoring.lsrk").is_file()
            elif dependency == "identity_ops.lsrk":
                assert (directory.parent/"history/types.lsrk").is_file()
            elif dependency == "track_ops.lsrk":
                assert (directory.parent/"looks/tracks.lsrk").is_file()
            elif dependency == "anchorkey_ops.lsrk":
                assert (directory.parent/"views/view.lsrk").is_file()
            elif dependency == "pubshape_ops.lsrk":
                assert (directory.parent/"looks/name_work.lsrk").is_file()
            elif dependency == "blockbind_ops.lsrk":
                assert (directory.parent/"pages/blocks.lsrk").is_file()
            elif dependency == "tickets_ops.lsrk":
                assert (directory.parent/"pages/keycells.lsrk").is_file()
            elif dependency == "describe_ops.lsrk":
                assert (directory.parent/"content/authoring.lsrk").is_file()
            elif dependency == "scratchslot_ops.lsrk":
                assert (directory.parent/"world/scratch.lsrk").is_file()
            elif dependency == "scratchrun_ops.lsrk":
                assert (directory.parent/"world/dense/digest.lsrk").is_file()
            elif dependency == "adopted_ops.lsrk":
                assert (directory.parent/"saves/adopt.lsrk").is_file()
            elif dependency == "stagebatch_ops.lsrk":
                assert (directory.parent/"world/columns.lsrk").is_file()
            elif dependency == "worldbatch_ops.lsrk":
                assert (directory.parent/"world/staged.lsrk").is_file()
            elif dependency == "resourceedit_ops.lsrk":
                assert (directory.parent/"world/access.lsrk").is_file()
            elif dependency == "resbind_ops.lsrk":
                assert (directory.parent/"world/directory.lsrk").is_file()
            elif dependency == "spatial_ops.lsrk":
                assert (directory.parent/"pose/frame.lsrk").is_file()
            elif dependency == 'seal_hash.lsrk':
                assert (directory.parent/'content/content.lsrk').is_file()
            elif dependency == 'load_routes.lsrk':
                assert (directory.parent/'saves/routes.lsrk').is_file()
            elif dependency == 'read_ops.lsrk':
                assert (directory.parent/'reads/session.lsrk').is_file()
            elif dependency == 'data_shape.lsrk':
                assert (directory.parent/'base/data.join').is_file()
            else:
                assert dependency in (directory / 'join').read_text().splitlines()
            source = source.replace(line, '')
    if path.name in ('migrate.lsrk', 'shapes.lsrk', 'values.lsrk', 'diagnostics.lsrk', 'fields.lsrk', 'sort.lsrk'):
        source = data_module(path, source)
    if path.name in ('gdr_fields.lsrk', 'gdr_codec.lsrk'):
        # The derive owner also vendors private Data operations. Limit
        # their names to this sibling, retaining all public gdr_ names.
        names = re.findall(r'^(?:fn|record|const) (\w+)', source, re.M)
        source = private_symbols(path, source, names)
    return source.replace('pub fn ', 'fn ').replace('pub record ', 'record ')


def with_meter(world_types):
    """Use the shared meter's exact counter record in the World and Core joins."""
    pattern = r'^record GsPresentWork:\n(?:\t[^\n]*\n)+'
    original, = re.findall(pattern, world_types, re.M)
    published, = re.findall(pattern, internal(directory/'meter.lsrk'), re.M)
    if original != published:
        raise ValueError('Store meter and World disagree on GsPresentWork')
    # Preserve the line map for diagnostics. Standalone World clients
    # without shared/join continue to use their original Store source.
    return world_types.replace(original, '\n' * original.count('\n'), 1)


def joined(*, history=False, views=False, frames=False, delivery=False, events=False, meter=False, wire=True, looks=False, content=False, loadhooks=False, reads=False, saves=False, pages=False, world=False):
    """Project shared sources into a standalone group with the given dependencies.

    The default group has Store's original GsPresentWork and History
    diagnostic helpers. Set wire=False when omitting the Data codec.
    The root join reads the full manifest separately.
    """
    excluded = set()
    # Standalone groups omit the Pose math and World digest prelude.
    excluded.add("spatial.lsrk")
    if not content or not saves:
        excluded.add("loadcontent.lsrk")
        excluded.add("initialised.lsrk")
    if not frames or not reads:
        excluded.add("summary.lsrk")
    if not history or not loadhooks or not wire:
        excluded.add("identity.lsrk")
    if not pages:
        excluded.add("blockbind.lsrk")
        excluded.add("tickets.lsrk")
        excluded.add("ordkeys.lsrk")
    if not world:
        excluded.add("scratchslot.lsrk")
    if not world:
        excluded.add("scratchrun.lsrk")
    if not saves or not history:
        excluded.add("adopted.lsrk")
    if not world:
        excluded.add("stagebatch.lsrk")
    if not world:
        excluded.add("worldbatch.lsrk")
    if not world or not history or not wire:
        excluded.add("resourceedit.lsrk")
    if not world:
        excluded.add("resbind.lsrk")
    if not pages or not world:
        excluded.add("pagehash.lsrk")
    if not loadhooks or not wire:
        excluded.add("prepare.lsrk")
    if not history:
        excluded.add("roots.lsrk")
        excluded.add("capture.lsrk")
    if not views:
        excluded.add("anchorkey.lsrk")
        excluded.add("rigslot.lsrk")
    if not frames:
        excluded.add("breaks.lsrk")
        excluded.add("wake.lsrk")
        excluded.add("scopetable.lsrk")
        excluded.add("depusers.lsrk")
    if not delivery:
        excluded.add("mail.lsrk")
    if not events:
        excluded.add("anchors.lsrk")
    if not looks:
        excluded.add("pubshape.lsrk")
        excluded.add("pubvalue.lsrk")
        excluded.add("track.lsrk")
        excluded.add('projection.lsrk')
    if not content:
        excluded.add('seal.lsrk')
        excluded.add("maker.lsrk")
        excluded.add("describe.lsrk")
        excluded.add("listing.lsrk")
        excluded.add("bake.lsrk")
    if not loadhooks:
        excluded.add('loadhook.lsrk')
        excluded.add("paths.lsrk")
    if not reads:
        excluded.add('recording.lsrk')
    if not saves:
        excluded.add('parsed.lsrk')
        excluded.add("sections.lsrk")
    if not meter:
        excluded.add('meter.lsrk')
    if not wire:
        excluded.add('payloadread.lsrk')
        excluded.add('argwire.lsrk')
        excluded.add('resourcewire.lsrk')
    return ''.join(internal(directory / name) for name in (directory / 'join').read_text().splitlines()
                   if name not in excluded)
