# Terminal audit response

## Round 2 on compiler 3214567e

The independent review confirmed four complete files at rung 3. The changes below retain the original Rust tests and all earlier vectors.

### A. Calling K and ignoring its answer

[trace.py](oracle/adapter/trace.py) still requires a successful binding return and checks a bypass for each function in each original suite. The supplemental [answers test](oracle/answers.rs) still has to fail on the corresponding skips. Neither control alone rejects a caller that discards a correct result.

[perturb.py](oracle/adapter/perturb.py) now changes the scalar or edited outputs **after a successful call**. It checks that the selected function ran, returned and was changed. A missing trace cannot satisfy this control. The original Rust test must fail or a downstream result must differ twice from a repeatable baseline. Observations include projected metrics, RGB, saved scroll offsets, retained row count, cursor reply and returned suffix length. The evidence records the test, exit and detection method. A changed result proves a dependency for that invocation. It does not prove every caller reads every field.

I reseeded a2 in the disposable adapted tree. I left the K call and substituted the stock white-space and axis-offer calculation, including the original expression for columns. All 55 Rust cases and the witness requirement still passed. The entry was still covered by the direct answer test. The new control rejected the seed with `successful K result discarded or unobserved: term_measure_offer`. Forcing term_pointer_overflows to return true fails an original Rust test.

### B. Lock-only modifiers

The [stock harvest](oracle/harvest.rs) now includes CSI 32 with modifiers 1, 64, 65, 66, 129, 193 and 194. Modifier 65 gives a plain space. Neighboring chords exposed a missing Space spelling in the K test projection. The first focused replay passed 6 of 7 tests and the full replay passed 106 of 107. The fix in [keys_test.lsrk](oracle/keys_test.lsrk) handles the projected name. The stored answer is unchanged. The keys_space_lock fault changes the mask from 63 to 127, as in n7.

### C. One-character color hint

With TERM empty and NO_COLOR absent, COLORTERM equal to 1 gives Ansi16. The harvest covers empty, one- and two-byte hints, including the disabled setting. The color_hint fault changes the threshold from greater than zero to greater than one, as in n8.

### D. Surrogate upper endpoint

CSI code points 55295, 55296, 57342, 57343 and 57344 with modifier 5 straddle both endpoints. Rust drops 57343. The keys_surrogate_end fault makes the bound exclusive, as in n4. These cases are committed to [vectors.txt](oracle/vectors.txt). The three named faults run against fixed answers without relying on random hits.

### Long text and offers

[measure.lsrk](measure.lsrk) and [the adapter](oracle/adapter/clusters.rs) carry segmentation state, calculate widths across reverse loans, and preserve absolute u64 positions, wrap limits and row counts. The old packed limit marks when to recover the full K column count. Only bounded fields take the short path. The generated comparison tests 1,000,001 streaming inputs, varying both scalar-aligned loan boundaries and cluster batch boundaries. Direct K tests cross the 32-bit byte and column limits and exercise short destinations. The width bound proof now covers valid UTF-8 up to the native Rust str length.

The optional large probe described in [README.md](README.md#verification) consumes an actual 4,294,967,299-byte str with a limit of 2^33 columns. Stock and adapted iterators yielded identical triples, including (4294967295, "ab", 2) and (4294967298, "c", 1). Its sparse contents keep resident memory low on Linux. The separate column test initializes a carried count near 2^32.

### Additional checks and partial work

The four base files match the newest published snapshot 007 byte for byte. The gate verifies this by content. The Rust comparison checks NaNs by class, signed zeros by bits and the four signed-zero input pairs for the scroll clamp. [profiles.py](oracle/profiles.py) compiles original and adapted bodies with overflow checks on and debug assertions off, then with the settings reversed. Both matched on 85 observations, including pointer and rectangle faults, repeated link insertion and replies after a caught anchor overflow.

The inline partial row now includes the outstanding query queue and cursor anchor. The original caller still composes live grids and applies host updates. The new queue tests cover empty and full requests, FIFO order, a negative anchor and both arithmetic faults. A mixed-history test covers probes for authored IDs and eviction of an anonymous first row.

I swept keys, color, measure and inline with 40 faults each, two jobs, a focused first stage and a full K replay fallback. Of 160 substitutions, 145 were refused immediately or by the fallback. Rechecking all matching columns after adding tests gave 12 refusals and four equivalent changes at 16 positions. The [reasons](mutation-survivors.tsv) include each remaining position. The complete retained set covers 680 substitutions and 83 rechecked positions, 62 refused and 21 equivalent. One additional reason covers the reviewer’s m9. Unchanged modules retain their earlier samples and compiler pins. [sweeps.py](oracle/sweeps.py) validates the combined records and digests. The new digest manifest records this checkout’s assembled inputs. It does not claim historical sweeps ran under the current compiler.

### Clean archive verification

The Linux x86-64 gate on source commit 4090f08e70 used 3214567e49a7c269f30b969994aa3e2fde1541a2 and Rust fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f. All 95 archived files had identical SHA-256 lists before and after the run. The [evidence](evidence.json) records 1,224 Lean approvals, 820 residual checks, 4,127 fixed vectors, 111 replay tests on each native arm and Wasm, 91,227,361 generated comparisons in 49 groups and 87 refused semantic faults. The separate library build and native replay passed without a Rust tree.

Stock and adapted exact-terminal passed 55 tests each. Of those, 52 returned from K. All three llp-terminal tests passed through K. The Ibex feature suite passed 55 tests and the separate carrier matched 128 calls. The integrated runs exercised 76 of 107 exports. All 57 supplemental answer skips failed an assertion.

All 108 package/function pairs passed the successful-return control. Rust tests failed for 100 changes and 8 changed downstream results. Of the 23 original trace-only skips, 16 now fail a Rust test when their answer changes and 7 change a downstream result.

## Round 1 history

The independent macOS arm64 run verified the four complete source files at revision 3b5476346 on compiler 2f0700f0. The follow-up uses Linux x86-64. The first two compiler rollouts during the audit left intermediate runs under 9d7587d8 and 91ed8193. The recorded gate uses 335a4d45 and its matching Lean checker. The table retains the reviewed statuses. Only the coordinator assigns rung 4.

### 1. Modal axes

The Rust harvest now queries 3×1 and 1×3 modal layers over a 5×5 target. It uses node 100 and scroller 200, including (2,0) and (0,2) in both orientations. The 72 new pointer vectors check the returned payload, outside-layer result and absent scroller. The generated comparison also exercises each of hit testing, scroller lookup and primary scroller selection one million times. The pointer_modal_axes seed exchanges the actual width and height arguments. The standalone replay rejects it.

### 2. F3 and cursor reports

The decoder harvest now includes CSI 1;16R, its neighbors and the same sequences with a pending cursor report. Without that expectation, 16 produces Control+Alt+Shift+F3 and 17 reports the cursor. The stream generator exercises the full modifier range. The keys_f3 seed narrows the upper bound to 15.

### 3. Rectangle overflow

The harness extracts the original CellRect declaration and methods from grid.rs and compiles them twice with rustc -O and overflow checks off and on. The initial K comparison trapped on 2147483648 for the maximum-column case. The 14 edge vectors now check both profiles, including negative edges, short-circuit conditions and shadowed targets. K wraps in the answering path. Its separate checked path identifies a reached overflow in Rust evaluation order. The adapter raises the matching panic in the checked test profile. The grid_checked_edge seed restores the erroneous checked addition.

I followed this through the partial grid port. A further 16 intersection vectors exposed an addition trap and exercise subtraction across the signed range. Release Rust takes the maximum with zero after wrapping the difference. Checked Rust evaluates both axis sums before subtracting. K now does both and distinguishes addition and subtraction failures. The focused grid replay went from 11/12 to 12/12. The grid_checked_difference seed restores checked subtraction. The profile comparison covers these methods, not a complete release build of the product.

### 4. Standalone decoder coverage

The committed vectors now cover parameters 65534, 65535, 65536 and 99999 and a modified @ that distinguishes the three-bit mask. The paste test exercises a complete scalar that fits exactly, a scalar that exceeds the remaining capacity and an undersized destination. The keys_parameter_cap, keys_paste_limit and keys_modifier_bits seeds are refused without a Rust source tree. No full-size paste literal is required.

### 5. Generated answers and mandatory calls

The generator now compares palette reduction for every 24-bit RGB input at both indexed depths. It also compares emitted foreground and background parameters, decimal digits, all three pointer functions, column conversion, offers, line widths, metrics and paste room. Metrics and offer references use the stock method bodies. Room is an internal capacity calculation checked against widened arithmetic and the Rust paste cap.

The full gate enumerates public bindings and requires every one to return successfully in an original test or in the separate answers.rs test. This includes the 16 exports absent from the old witness list. The original test obligations in adapter/required.txt remain mandatory and include the new checked geometry functions. A check on the scratch sources after adaptation rejects remaining VTE, Unicode segmentation or width calls in the decoder or measurement implementations.

### 6. Trace-only skip detections

The two original suites keep their own calls, skipped functions, exits and detection methods. The extra test checks actual results and changed buffers for all nine distinct functions behind the 13 earlier trace-only observations, as well as the missing exports and new profile and decoder entry points. Each supplemental bypass must write its marker, lose the successful return and fail an assertion. A trace alone cannot satisfy the supplemental control. The gate checks the observed trace-only set on each host. Supplemental tests never inflate original Cargo counts.

### 7. Slice comparisons

A new short-suffix case triggered a bounds trap in a slice comparison. All seven nonliteral sites and the matching K test helpers now use term_match. It checks the start and remaining length before reading bytes. The dynamic_offsets test includes short and exact suffixes. Comparisons against literal byte strings retain eq_at.

### 8. Counts, equivalent mutations and hosts

The earlier sample had 24 accepted positions after rechecking every ambiguous column. Its reasons file had 26 rows because it also retained equivalences from earlier work. The tables count different things. See research.md for the separate sample and recheck counts. Each reason in mutation-survivors.tsv describes an operator or group of identical substitutions at one source line.

For m9 the gate computes an invariant over all 47 width classes and 132 reachable states. Even allowing all classes after every state, every transition preserves a nonnegative lower bound. The largest possible increment times the maximum byte length fits u64 with room for the intermediate addition. Changing wrapping arithmetic to checked arithmetic cannot affect this table. The audit supplied macOS results for the earlier revision. The updated run here establishes Linux results only.

### Additional limits and reproducibility

The decoder adapter advances a usize position and lends at most 1 MiB plus a preceding byte and two lookahead bytes. Only these bounded offsets cross the u32 ABI. One million generated decoder comparisons also force windows of one to nine bytes across UTF-8 and escape sequences. A 4 GiB allocation was not tested.

The four vendored base files match snapshot 006 byte for byte. The gate prints each matching snapshot and requires the newest. Generated Unicode data is committed and independently regenerated for comparison. The build and replay modes need the compiler and a checkout with the published snapshots. The full gate also needs the pinned Rust tree and offline Cargo cache. All products go to scratch. See README.md for commands and evidence.json for the observed counts.

The second image sample exposed missing refusal tests for an unknown protocol and for absent or truncated pixel data. A pruned entry could also cost more than the total charge without a test observing the saturating subtraction. The image_edges test now supplies charges below, at and above cost, valid and invalid protocol tags with enough space, and both an exact pixel and incomplete buffers. The gate seeds all three faults. The extra assignment on equal charge cannot change the value.

One fresh pointer mutation enabled overflow checks only for the hyperlink plane. The release assertions now compare the same edge vector once as a node and once as a run over the node. A valid run must win. A wrapped miss must return zero when both planes miss. A changed field loop also stalled by decoding at the end of its last slice. K now checks forward progress after decoding each field scalar. The gate includes pointer_checked_run and paint_field_extent for these faults.

The fresh decoder sample also changed the lower CSI final from 64 to 65 and disabled or inverted the second-byte guard on four-byte UTF-8. Six additional stock decoder cases check CSI @ followed by text, both sides of F0 90 and F4 90, and a valid F1 sequence. The replay compares all replacement characters in order. Seeds keys_csi_first, keys_four_byte and keys_four_min repeat these faults.

The last grid sample added tests for short descriptors, invalid UTF-8, styled trailing blanks, continuation cells at the left margin and empty copy regions. All five grid rechecks fail. The complete second sample and the column-specific rechecks are in oracle/audit-sample.tsv and oracle/audit-rechecks.tsv. The 28 accepted positions all have equivalence explanations. No timeout is counted as a refusal.
