# Design tokens

Run `./dtcg/check.sh` from Forma to compare the current reader with
the source crate. The stock example exposes private functions in a
scratch copy. It records the input, exact result or error, and work
spent. The check regenerates those vectors before running K on all
three test arms and in Wasm. The public importer still runs in Rust.

## Reader storage

The exchange reader supplies a sorted JSON tape. Each node begins
with a tag and an absolute end offset. Root starts at byte four.
Each object key ends at the first byte of its value. Offsets are
little-endian u32. Zero means absent. A pointer selects a node in
the original tape, including when the reference comes from a copy.

* `forma_dtcg_name` spells path segments, identifiers and kind tags.
* `forma_dtcg_node` looks up a location or reads its token form,
  token status through aliases, or alias and sub-value decision.
* `forma_dt_extend` walks both inheritance clauses in order. A frame
  keeps its incoming reference long enough to report cycles. The
  merge charges members and copied values separately and writes a
  new object after its inputs. The result packs the object's start
  and end offsets into a u64. A high word of one means an error and
  the low word gives the message size.
* `forma_dt_dump` copies a completed subtree to the output and
  rebases every internal end offset. No tape pointers cross requests.

On a short loan, discard the scratch and any partially written
answer. Retry from the original work state. The caller owns all
storage until it has consumed the result.
