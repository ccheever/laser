The private replay uses Game Data and Content from Laser commit
`62b8929371c625689ed24de88221b6daae80bf93`. These files supply test
dependencies only. They contribute no schema coverage.

* `game/data/` contains unchanged files from `examples/exact3/game/data/`.
  Only GDSeq is needed from types. The other five files run with the
  GDReader from core/base/data.join. Update these together if the lead
  changes the record.
* `description.rs` is the unmodified Rust projection from game/core/content/oracle/adapter.
* `description.lsrk` contains the function ranges in game/core/content
  from gc_content_hash up to GC_CONTENT_LIMIT in content.lsrk and from
  gc_authoring_description_digest up to GcContentListingResult in
  authoring.lsrk. Blank lines at the boundaries are normalized.

The join verifies sha256.txt before replay. Base helpers come directly
from the repository's published snapshot 007 and the lead's prelude.
