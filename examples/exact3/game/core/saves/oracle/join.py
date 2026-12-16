from pathlib import Path
import os
import sys

here = Path.cwd()
core = Path(os.environ.get("SAVES_CORE", here.parent))
sys.path.insert(0, str(core / 'oracle'))
from shared import internal
from base import loadcontent_provider, seal_provider, roots_provider, identity_provider, describe_provider, listing_provider
with Path(sys.argv[1]).open('w') as dst:
    # Tree owns the shared map in the aggregate build.
    for root, manifest in [(core, 'base/join'), (core, 'base/data.join'), (core / 'events', 'join'), (here, 'join')]:
        if root == here:
            # Content projections share the exact definitions used by the lead.
            hash_source=seal_provider.source(core)
            print(hash_source[hash_source.index('pub fn gc_content_hash('):],file=dst)
            maker=loadcontent_provider.source(core).replace('pub record ', 'record ')
            print('\n'.join(line for line in maker[maker.index('const GC_CONTENT_NONE:'):].splitlines() if not line.startswith('from ')),file=dst)
            history=roots_provider.source(core).replace('pub record ', 'record ')
            print(history[history.index('const GC_HISTORY_NONE:'):history.index('pub fn gc_checkpoint_tick')],file=dst)
            identity=identity_provider.source(core)
            print(identity[identity.index('pub record GcHistoryIdentityRead:'):].replace('pub record ', 'record '),file=dst)
            # Hash, text comparison, shared Data and the absent index are
            # already supplied by the load and seal projections above.
            for provider,start in [(describe_provider,'pub fn gc_authoring_description_digest('),
                                   (listing_provider,'fn gc_schema_compare(')]:
                body=provider.source(core)
                print(body[body.index(start):].replace('pub record ', 'record '),file=dst)
            for name in ('arguments.lsrk',  'payload.lsrk', 'registration.lsrk', 'argwire.lsrk', 'pending.lsrk', 'rebuild.lsrk', 'diagnostics.lsrk', 'records.lsrk', 'shapes.lsrk', 'values.lsrk', 'kind.lsrk', 'versions.lsrk', 'detached.lsrk', 'slot.lsrk', 'capability.lsrk', 'boundary.lsrk', 'capwire.lsrk',
                         'page_layout.lsrk','columnkind.lsrk','parsed.lsrk','anchors.lsrk',
                         'seal.lsrk','maker.lsrk','resourcewire.lsrk','resourceinfo.lsrk','loadhook.lsrk',
                         'paths.lsrk','prepare.lsrk','identity.lsrk','loanq.lsrk','sections.lsrk',
                         'factory.lsrk','loadcontent.lsrk','adopted.lsrk','describe.lsrk','listing.lsrk'):
                print(internal(core.resolve() / 'shared' / name), file=dst)
            for part in ('tree/index_types.lsrk', 'tree/vendor/game/data/index.lsrk', 'history/vendor/game/data/wire.lsrk'):
                print((core / part).read_text().rstrip(), file=dst)
        for part in (root / manifest).read_text().splitlines():
            if part and not part.startswith('#'):
                print((root / part).read_text().rstrip(), file=dst)
