# Terminal audit response

The independent macOS arm64 run verified the four complete source files at revision 3b5476346 on compiler 2f0700f0. The follow-up uses Linux x86-64. The first two compiler rollouts during the audit left intermediate runs under 9d7587d8 and 91ed8193. The recorded gate uses 335a4d45 and its matching Lean checker. The table retains the reviewed statuses. Only the coordinator assigns rung 4.

## 1. Modal axes

The Rust harvest now queries 3×1 and 1×3 modal layers over a 5×5 target. It uses node 100 and scroller 200, including (2,0) and (0,2) in both orientations. The 72 new pointer vectors check the returned payload, outside-layer result and absent scroller. The generated comparison also exercises each of hit testing, scroller lookup and primary scroller selection one million times. The pointer_modal_axes seed exchanges the actual width and height arguments. The standalone replay rejects it.

## 2. F3 and cursor reports

The decoder harvest now includes CSI 1;16R, its neighbors and the same sequences with a pending cursor report. Without that expectation, 16 produces Control+Alt+Shift+F3 and 17 reports the cursor. The stream generator exercises the full modifier range. The keys_f3 seed narrows the upper bound to 15.

## 3. Rectangle overflow

The harness extracts the original CellRect declaration and methods from grid.rs and compiles them twice with rustc -O and overflow checks off and on. The initial K comparison trapped on 2147483648 for the maximum-column case. The 14 edge vectors now check both profiles, including negative edges, short-circuit conditions and shadowed targets. K wraps in the answering path. Its separate checked path identifies a reached overflow in Rust evaluation order. The adapter raises the matching panic in the checked test profile. The grid_checked_edge seed restores the erroneous checked addition.

I followed this through the partial grid port. A further 16 intersection vectors exposed an addition trap and exercise subtraction across the signed range. Release Rust takes the maximum with zero after wrapping the difference. Checked Rust evaluates both axis sums before subtracting. K now does both and distinguishes addition and subtraction failures. The focused grid replay went from 11/12 to 12/12. The grid_checked_difference seed restores checked subtraction. The profile comparison covers these methods, not a complete release build of the product.

## 4. Standalone decoder coverage

The committed vectors now cover parameters 65534, 65535, 65536 and 99999 and a modified @ that distinguishes the three-bit mask. The paste test exercises a complete scalar that fits exactly, a scalar that exceeds the remaining capacity and an undersized destination. The keys_parameter_cap, keys_paste_limit and keys_modifier_bits seeds are refused without a Rust source tree. No full-size paste literal is required.

## 5. Generated answers and mandatory calls

The generator now compares palette reduction for every 24-bit RGB input at both indexed depths. It also compares emitted foreground and background parameters, decimal digits, all three pointer functions, column conversion, offers, line widths, metrics and paste room. Metrics and offer references use the stock method bodies. Room is an internal capacity calculation checked against widened arithmetic and the Rust paste cap.

The full gate enumerates public bindings and requires every one to return successfully in an original test or in the separate answers.rs test. This includes the 16 exports absent from the old witness list. The original test obligations in adapter/required.txt remain mandatory and include the new checked geometry functions. A check on the scratch sources after adaptation rejects remaining VTE, Unicode segmentation or width calls in the decoder or measurement implementations.

## 6. Trace-only skip detections

The two original suites keep their own calls, skipped functions, exits and detection methods. The extra test checks actual results and changed buffers for all nine distinct functions behind the 13 earlier trace-only observations, as well as the missing exports and new profile and decoder entry points. Each supplemental bypass must write its marker, lose the successful return and fail an assertion. A trace alone cannot satisfy the supplemental control. The gate checks the observed trace-only set on each host. Supplemental tests never inflate original Cargo counts.

## 7. Slice comparisons

A new short-suffix case triggered a bounds trap in a slice comparison. All seven nonliteral sites and the matching K test helpers now use term_match. It checks the start and remaining length before reading bytes. The dynamic_offsets test includes short and exact suffixes. Comparisons against literal byte strings retain eq_at.

## 8. Counts, equivalent mutations and hosts

The earlier sample had 24 accepted positions after rechecking every ambiguous column. Its reasons file had 26 rows because it also retained equivalences from earlier work. The tables count different things. See research.md for the separate sample and recheck counts. Each reason in mutation-survivors.tsv describes an operator or group of identical substitutions at one source line.

For m9 the gate computes an invariant over all 47 width classes and 132 reachable states. Even allowing all classes after every state, every transition preserves a nonnegative lower bound. The largest possible increment times the maximum byte length fits u64 with room for the intermediate addition. Changing wrapping arithmetic to checked arithmetic cannot affect this table. The audit supplied macOS results for the earlier revision. The updated run here establishes Linux results only.

## Additional limits and reproducibility

The decoder adapter advances a usize position and lends at most 1 MiB plus a preceding byte and two lookahead bytes. Only these bounded offsets cross the u32 ABI. One million generated decoder comparisons also force windows of one to nine bytes across UTF-8 and escape sequences. A 4 GiB allocation was not tested.

The four vendored base files match snapshot 006 byte for byte. The gate prints each matching snapshot and requires the newest. Generated Unicode data is committed and independently regenerated for comparison. The build and replay modes need the compiler and a checkout with the published snapshots. The full gate also needs the pinned Rust tree and offline Cargo cache. All products go to scratch. See README.md for commands and evidence.json for the observed counts.

The second image sample exposed missing refusal tests for an unknown protocol and for absent or truncated pixel data. A pruned entry could also cost more than the total charge without a test observing the saturating subtraction. The image_edges test now supplies charges below, at and above cost, valid and invalid protocol tags with enough space, and both an exact pixel and incomplete buffers. The gate seeds all three faults. The extra assignment on equal charge cannot change the value.

One fresh pointer mutation enabled overflow checks only for the hyperlink plane. The release assertions now compare the same edge vector once as a node and once as a run over the node. A valid run must win. A wrapped miss must return zero when both planes miss. A changed field loop also stalled by decoding at the end of its last slice. K now checks forward progress after decoding each field scalar. The gate includes pointer_checked_run and paint_field_extent for these faults.

The fresh decoder sample also changed the lower CSI final from 64 to 65 and disabled or inverted the second-byte guard on four-byte UTF-8. Six additional stock decoder cases check CSI @ followed by text, both sides of F0 90 and F4 90, and a valid F1 sequence. The replay compares all replacement characters in order. Seeds keys_csi_first, keys_four_byte and keys_four_min repeat these faults.

The last grid sample added tests for short descriptors, invalid UTF-8, styled trailing blanks, continuation cells at the left margin and empty copy regions. All five grid rechecks fail. The complete second sample and the column-specific rechecks are in oracle/audit-sample.tsv and oracle/audit-rechecks.tsv. The 28 accepted positions all have equivalence explanations. No timeout is counted as a refusal.
