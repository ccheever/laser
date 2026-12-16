# Core integration

This group owns the crate root. Run `./check.sh` with the port environment
and RUST_TREE set to Exact3. `./check.sh build` uses K alone.
`./check.sh bench` measures a batch of Tick encodes and decodes into
reused eight-byte storage. Compare paired elapsed ns and peak RSS,
alternating order after warmup. Treat this as a baseline only.

## Interface and owners

The table specifies names, including pending provider work. Each borrowed
alias keeps its defining group's ownership and release rules in
[the plan](../PLAN.md). A re-export introduces no second store or callback.
The joined library supplies shared declarations once. Native-only,
development and doctest gates follow lib.rs.

| Root item | K contract | State owner |
|---|---|---|
| Tick(pub u64), Player(pub u8) | GcTick.value, GcPlayer.value in types.lsrk | receiving simulation or caller |
| Data::encode, decode, shape | gc_data_encode_tick, gc_data_decode_tick, gc_data_shape_tick and corresponding _player functions | caller lends Writer tail or Reader rest, K returns written extent or decoded value and progress |
| SavedField::INLINE | GC_TICK_INLINE, GC_PLAYER_INLINE | constant |
| Default, Clone, Copy | zero and by-value record copy | caller |
| Eq, PartialEq, StructuralPartialEq, Ord, PartialOrd | gc_integration_cmp_tick and gc_integration_cmp_player, unsigned value comparison | caller |
| Hash | typed word write by Rust's derive | host supplies the arbitrary Hasher |
| Debug | gc_integration_debug | K renders the formatted tuple, host lends a byte buffer and writes to Formatter |
| TRACK_WGSL | GC_TRACK_WGSL, gc_integration_shader | immutable UTF-8 shader bytes |
| authoring | gc_authoring_* | content |
| development | gc_development_* | events |
| engine | gc_engine_* | schema |
| publish | gc_publish_* | looks |
| sampling | gc_sampling_* | motion |
| LookPart | GcLookPart | content |
| LookRows | GcLookRows | content |
| Restart | GcRestart | looks |
| Publication | GcPublication | looks |
| Publish | GcPublish | looks |
| Scratch | GcScratch (specialize) | world |
| ScratchMismatch | GcScratchMismatch | world |
| Staging | GcStaging | world |
| Unstaged | GcUnstaged | world |
| RollKey | GcRollKey (specialize) | delivery |
| CHANCE_ID | GC_CHANCE_ID | delivery |
| DeadlineFault | GcDeadlineFault | motion |
| Keep | GcKeep | motion |
| first_difference | gc_first_difference | tools |
| first_difference_shallow | gc_first_difference_shallow | tools |
| Difference | GcDifference | tools |
| Section | GcSection | tools |
| Children | GcChildren | tree |
| HierFault | GcHierFault | tree |
| HierWork | GcHierWork | tree |
| LinkRule | GcLinkRule | tree |
| ParentRefused | GcParentRefused | tree |
| WorldMatrix | GcWorldMatrix | tree |
| InputFault | GcInputFault | events |
| ContactSlot | GcContactSlot | events |
| Inbound | GcInbound | events |
| Input | GcInput | events |
| InputEvent | GcInputEvent | events |
| InputKind | GcInputKind | events |
| PlayerInput | GcPlayerInput | events |
| Pointer | GcPointer | events |
| PointerPhase | GcPointerPhase | events |
| Ray | GcRay | events |
| TrackFault | GcTrackFault | looks |
| Change | GcChange | looks |
| Curve | GcCurve | looks |
| LookChange | GcLookChange | looks |
| Looks | GcLooks | looks |
| Owner | GcOwner | looks |
| Phase | GcPhase | looks |
| Track | GcTrack | looks |
| TrackValue | GcTrackValue (specialize) | looks |
| Cue | GcCue | delivery |
| CueKey | GcCueKey | delivery |
| CueKind | GcCueKind | delivery |
| Delivery | GcDelivery | delivery |
| Message | GcMessage | delivery |
| Outbound | GcOutbound | delivery |
| Policy | GcPolicy | delivery |
| list | gc_list | pose |
| Transform | GcTransform | pose |
| WorldPose | GcWorldPose | pose |
| GlobalOut | GcGlobalOut | frames |
| Instance | GcInstance | frames |
| Key | GcKey | Store |
| Out | GcOut | frames |
| Present | GcPresent | frames |
| PresentFault | GcPresentFault | Store |
| PresentMismatch | GcPresentMismatch | frames |
| PresentReport | GcPresentReport | frames |
| PresentSeed | GcPresentSeed | frames |
| PresentWork | GcPresentWork | Store |
| Settings | GcSettings | frames |
| Read | GcRead | reads |
| WorldInstance | GcWorldInstance | reads |
| ContentFault | GcContentFault | schema |
| Boundary | GcBoundary | schema |
| By | GcBy | schema |
| ByEngine | GcByEngine | schema |
| ByGame | GcByGame | schema |
| Capability | GcCapability (specialize) | schema |
| Cleared | GcCleared | schema |
| ColumnEntry | GcColumnEntry | schema |
| Cost | GcCost | schema |
| Derived | GcDerived (specialize) | schema |
| GameBundle | GcGameBundle (specialize) | schema |
| GameQuery | GcGameQuery (specialize) | schema |
| List | GcList | schema |
| Look | GcLook (specialize) | schema |
| LookEntry | GcLookEntry | schema |
| Rebuild | GcRebuild (specialize) | schema |
| Registration | GcRegistration | schema |
| Resource | GcResource (specialize) | schema |
| ResourceEntry | GcResourceEntry | schema |
| Saved | GcSaved (specialize) | schema |
| SimError | GcSimError | schema |
| Writable | GcWritable (specialize) | schema |
| WrittenBy | GcWrittenBy (specialize) | schema |
| AnyResource | GcAnyResource (specialize) | world |
| Res | GcRes | world |
| ResMut | GcResMut | world |
| assemble_autosave | gc_assemble_autosave | saves |
| compact_save | gc_compact_save | saves |
| AutosaveDelta | GcAutosaveDelta | archives |
| AutosaveError | GcAutosaveError | archives |
| AutosaveStats | GcAutosaveStats | archives |
| AutosaveTracker | GcAutosaveTracker | archives |
| FrozenSnapshot | GcFrozenSnapshot | archives |
| LoadError | GcLoadError | saves |
| SaveHeader | GcSaveHeader | saves |
| AdoptOutcome | GcAdoptOutcome | saves |
| AdoptRefusal | GcAdoptRefusal | saves |
| BackgroundSaver | GcBackgroundSaver | archives |
| SaverStatus | GcSaverStatus | archives |
| Checkpoint | GcCheckpoint | history |
| CopyAudit | GcCopyAudit | history |
| CopyFinding | GcCopyFinding | history |
| Description | GcDescription | history |
| ForkBudget | GcForkBudget | history |
| ForkRefused | GcForkRefused | history |
| Game | GcGame (specialize) | history |
| Identity | GcIdentity | history |
| InputRecording | GcInputRecording | queue |
| Lifetime | GcLifetime | history |
| Refused | GcRefused | history |
| Sim | GcSim | history |
| Camera | GcCamera | views |
| Insets | GcInsets | views |
| KeptView | GcKeptView | views |
| Lens | GcLens | views |
| Rect | GcRect | views |
| Rig | GcRig (specialize) | views |
| RigTick | GcRigTick | views |
| Shot | GcShot | views |
| Size | GcSize | views |
| View | GcView | views |
| ViewId | GcViewId | views |
| ViewReport | GcViewReport | views |
| ViewTick | GcViewTick | views |
| World | GcWorld | world |
| first_order_dependence | gc_first_order_dependence | tools |
| OrderDependence | GcOrderDependence | tools |
| Script | GcScript | tools |
| Warning | GcWarning | tools |
| WarningKind | GcWarningKind | tools |
| RowChange | GcRowChange | tools |
| WatchId | GcWatchId | tools |
| Awake | GcAwake | tools |
| Marked | GcMarked | tools |
| Running | GcRunning | tools |
| Waiting | GcWaiting | tools |
| MapFault | GcMapFault | pages |
| prune_dead_entities | gc_prune_dead_entities | pages |
| EntityMap | GcEntityMap | pages |
| PagedDifference | GcPagedDifference | Store |
| PagedMap | GcPagedMap | pages |
| PagedMut | GcPagedMut | Store |
| PagedPage | GcPagedPage | Store |
| PagedResource | GcPagedResource (specialize) | pages |
| PagedVec | GcPagedVec | Store |
| Content | GcContent | content |
| ContentWork | GcContentWork | content |

### External aliases

The provider in the middle column owns the item.

| Root item | Owner | K contract |
|---|---|---|
| `Bundle` | `exact_game_store::Bundle` | `GcBundle` |
| `Class` | `exact_game_store::Class` | `GcClass` |
| `ColumnStats` | `exact_game_store::ColumnStats` | `GcColumnStats` |
| `Component` | `exact_game_store::Component` | `GcComponent` |
| `Counters` | `exact_game_store::Counters` | `GcCounters` |
| `Data` | `exact_game_data::Data` | `GcData` |
| `Data` | `exact_game_derive::Data` | `gc_derive_data` |
| `Dense` | `exact_game_store::Dense` | `GcDense` |
| `Entity` | `exact_game_store::Entity` | `GcEntity` |
| `Fault` | `exact_game_store::Fault` | `GcFault` |
| `Fetch` | `exact_game_store::Fetch` | `GcFetch` |
| `How` | `exact_game_store::How` | `GcHow` |
| `Iter` | `exact_game_store::Iter` | `GcIter` |
| `Key` | `exact_game_store::Key` | `GcKey` |
| `Kind` | `exact_game_store::Kind` | `GcKind` |
| `ListId` | `exact_game_store::ListId` | `GcListId` |
| `Listed` | `exact_game_store::Listed` | `GcListed` |
| `Mut` | `exact_game_store::Mut` | `GcMut` |
| `OtherRows` | `exact_game_store::OtherRows` | `GcOtherRows` |
| `Page` | `exact_game_store::Page` | `GcPage` |
| `PagedDifference` | `exact_game_store::PagedDifference` | `GcPagedDifference` |
| `PagedMut` | `exact_game_store::PagedMut` | `GcPagedMut` |
| `PagedPage` | `exact_game_store::PagedPage` | `GcPagedPage` |
| `PagedVec` | `exact_game_store::PagedVec` | `GcPagedVec` |
| `Pages` | `exact_game_store::Pages` | `GcPages` |
| `PresentFault` | `exact_game_store::PresentFault` | `GcPresentFault` |
| `PresentWork` | `exact_game_store::PresentWork` | `GcPresentWork` |
| `Query` | `exact_game_store::Query` | `GcQuery` |
| `Reads` | `exact_game_store::Reads` | `GcReads` |
| `Ref` | `exact_game_store::Ref` | `GcRef` |
| `Revision` | `exact_game_store::Revision` | `GcRevision` |
| `Rounded` | `exact_game_store::Rounded` | `GcRounded` |
| `Rows` | `exact_game_store::Rows` | `GcRows` |
| `RowsOwned` | `exact_game_store::RowsOwned` | `GcRowsOwned` |
| `Run` | `exact_game_store::Run` | `GcRun` |
| `Stored` | `exact_game_store::Stored` | `GcStored` |
| `Term` | `exact_game_store::Term` | `GcTerm` |
| `authored` | `exact_game_data::authored` | `gc_authored` |
| `authoring::LookKind` | `exact_game_data::LookKind` | `GcAuthoringLookKind` |
| `authoring::Row` | `exact_game_data::Row` | `GcAuthoringRow` |
| `authoring::TableKind` | `exact_game_data::TableKind` | `GcAuthoringTableKind` |
| `authoring::TableRow` | `exact_game_data::TableRow` | `GcAuthoringTableRow` |
| `components` | `exact_game_derive::components` | `gc_components` |
| `data` | `exact_game_data` | `gc_data` |
| `development` | `exact_game_derive::development` | `gc_development` |
| `development::DevelopmentCommands` | `exact_game_data::DevelopmentCommands` | `GcDevelopmentDevelopmentCommands` |
| `development_commands` | `exact_game_derive::development_commands` | `gc_development_commands` |
| `development_only` | `exact_game_derive::development_only` | `gc_development_only` |
| `look_bytes` | `exact_game_derive::look_bytes` | `gc_look_bytes` |
| `math` | `exact_game_math` | `gc_math` |

## What runs

`./check.sh` prints a scratch directory under CARGO_TARGET_DIR. Its
evidence.json is the receipt for that invocation. The copy here records
the reported run. Set LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR,
CARGO_TARGET_DIR and EXACT3_PIN from the port environment. Set RUST_TREE
to the root of the pinned Exact3 tree for the Cargo stages. Use
`./check.sh build` for a standalone native library and Wasm module.

* [numbers.lsrk](numbers.lsrk) uses the shared Data codec. Shape tags
  select the width and signedness. The adapter supplies the unread
  prefix, transfers the consumed count back to Reader and adds its
  original position to a local end offset. The caller owns the Writer.
  A full destination returns GD_NONE before changing any byte.
* [track.lsrk](track.lsrk) is the output of Math's K text operations
  applied to mix.def and Motion's sampling.def. The build regenerates
  it without Rust and checks the committed bytes. Rust reads that
  constant from the scratch file. [shader.lsrk](shader.lsrk) exposes a
  checked copy to K clients.
* [join](join) supplies production sources in order. The aggregate
  also verifies with the lead's manifest. The separate field test
  imports Tick and Player from the same provider in two modules.
  The K compiler rejects exchanged types and host Insets at those
  numeric boundaries. Rust still enforces the five documentation
  refusal pairs and the release visibility contract.
* The fixture harness uses the existing Game Data, Delivery, World
  chance and shared capability bodies. The Rust programs run against
  the unmodified crate and again with the root, chance and compact
  section adapters. The scratch overlay preserves the Rust test files.
  [NOTES.md](NOTES.md) describes the remaining provider gap.
* The registration check compares both executables' original test
  listings. Node runs the source inventory, missing-file algorithm
  and assertions extracted from registered.mjs with Cargo's executable
  paths and target declarations. K independently evaluates the
  directory, module declarations, source locations, holders and roots.
  The original Rust test still invokes Bun. The comparison accepts
  only identical test outcomes and the specific missing-Bun failure
  on a machine without it. The separate full release suite also
  compares all test names and outcomes, checking both sides of
  the stock page-counter assertion. Either failure keeps rung 3 open.
* [debug.lsrk](debug.lsrk) handles unsigned decimal and hexadecimal
  formatting, signs, indentation, width and Unicode alignment. The
  host forwards flags from the pinned Rust Formatter. Negative controls
  enumerate number and Debug calls plus the lead's linked chance and
  compression functions. They check both stock substitutions and
  perturbed K results.
* The [Drift replay](oracle/flight/step.lsrk) edits a local array of
  typed rows across K files. It checks every body, including phase and
  distance, plus crossing counts against unmodified Rust. The portable
  comparison treats NaNs by class and compares every other word by bits.
  A separate replay requires all bits to match on this host, including
  NaN payloads. The [callbacks](oracle/callbacks/step.lsrk) own their
  hulls, Transform arena, speed changes and Bell button edges.
* Rust owns the arbitrary Hasher, Formatter sink, Copy and structural
  equality derives, capability and game trait implementations, host
  allocation and testing infrastructure. Most of Sim, World, Store,
  the save graph and rendering callbacks remain Rust in this adapter.

The production files contain 118 K lines including the generated
constant. Outside adapter/ the oracle has 787 Rust, 929 Python,
32 JavaScript and 545 K lines. The adapter and its controls comprise
197 Rust and 179 Python lines. These counts exclude generated bindings,
vectors and vendor files.
