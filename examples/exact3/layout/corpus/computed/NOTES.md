# Computed group handoff

The isolated check links shared.lsrk and the lead's properties, nodes,
keys, declarations, session, readers and pages modules directly. The root
aggregate already discovers them. No declarations are duplicated.
The extra base table in join.txt resolves the lead's shared/keys.lsrk
dependency for the group integration build. Without it the merged build
failed with LSR0102 for the unknown K function `base_map_bytes`.

## For the lead

* Please expose a typed style provider for a borrowed node plus parent
  writing, display and text. Return 57 box and 15 text field payloads,
  fixed height, inherited number, font size, the ratio's raw component bits and
  the three named AuthoredPercentage words. Include a constructor for the
  inverse percentage conversion. For computed.rs, K now
  builds both banks and the label directory and computes used line height.
  The reader interface only selects offsets and companion IDs. See repro/reader_loan.lsrk
  for the two distinct width loans. For observe.rs the same provider
  must compute the child style using its actual parent.
* Browser I/O needs a lower-level provider for actual spawn, line write,
  line read, close and wait replies carrying job and sequence. The new
  controller supplies the order. The existing public Browser::computed
  and Browser::capture calls hide those operations, so the test overlay
  instruments the scratch provider. The pinned browser and Ahem font
  are still required for the 18 live cases.
* The declaration index now preserves replacement and sorted lookup for
  supplied keys and payloads. The sole collector is nested inside an
  ignored Rust test. Keep that test unchanged. A production collector
  needs a stream of declaration spellings and simpler Property values
  from styles. The current K index is tested against Rust BTreeMap.
* The published pages module covers the storage request for observe.rs.
  No change to LcNode or LcProperty is needed. The outstanding operation
  is a provider that accepts an element, a span of typed property handles
  and a parent style handle and returns the child's box and text handles.
  The page API stores indices. It cannot apply declarations or compute
  inherited fields. The provider also needs to supply the viewport style.
  The current adapter lends a directory and calls Node::computed on K's
  requested inputs. K retains the continuation across those calls.
* The shared u32 IDs and contiguous-list contract remain intact.
  A list outside the arena budget or a directory exhausting global IDs
  uses the separate u64 loan operation. This supports a wide document
  without changing the shared record ABI.

Declaration indexing still uses 256-row pages. K orders the rows and
compares keys across independently borrowed pages. The adapter retains
the outer merge for large tables.

The upstream paragraph-edge failure is unchanged. The parity consumer
reaches the lead's box page only. Neither test-only module has a Cargo
dependent.
