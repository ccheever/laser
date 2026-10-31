import SDscan.Split.HelperIdent.HelperEntry

/-! [inferred] Substitute the closed exact scan comparison at a recovered
helper entry. The source path is consumed from the actual completion; the
saved physical LR survives both different bodies.
-- @ref LLP 0002.003#34-producers — retain the scalar continuation and saved-return home across substitution.
-/
namespace SDscan.Split.HelperIdent
open Validator Arm64 Showcase ScanSpec Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine SPromote.CopyMachine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

structure HelperScanResult (run : Run 0) (code : List Arm64.Instr) (source target : FragmentV1Machine.State) (savedLR : Addr)
    (left right rest : List Arm64.Instr) : Prop where
  comparison : LocalResult run source target left right
  split : code = left++rest
  sourceTail : Tail run rest (Word.execute left source)
  sourceBase : (Word.execute left source).machine.x 6 = run.a.frames
  targetBase : (Word.execute right target).machine.x 6 = run.a.frames
  memory : SPromote.MemoryFrame.EqualOn (Contextual.Common run.a) (Word.execute left source) (Word.execute right target)
  sourceLR : (Word.execute left source).machine.mem.readLE (run.a.frames+(8960#64)) 8 = savedLR
  targetLR : (Word.execute right target).machine.mem.readLE (run.a.frames+(8960#64)) 8 = savedLR
  initializedLR : SlotInitialized (Word.execute right target) (run.a.frames+(8960#64))

theorem helper_scan (run : Run 0) (code : List Arm64.Instr) (source target left right : FragmentV1Machine.State) (rest : List Arm64.Instr)
    (entry : HelperEntryResult run code source target left right rest) :
    ∃ lcode rcode remaining, HelperScanResult run rest left right (source.machine.x 30) lcode rcode remaining := by
  have leftEntry : left.entry = source.entry := by rw [←entry.executedSource,Word.execute_entry]
  have rightEntry : right.entry = target.entry := by rw [←entry.executedTarget,Word.execute_entry]
  obtain ⟨lcode,rcode,comparison⟩ := all_local_equivalence run left right entry.sourceBase
    (by rw [entry.sourceBase]; exact entry.sourceDescriptor) (by rw [entry.sourceBase]; exact entry.sourceCapacity)
    entry.targetDescriptor entry.available entry.cursor entry.limit entry.bound
    (fun k bound => (entry.memory _ (source_common run k bound)).1)
    (by simpa only [Nat.add_zero] using entry.sourceTail.context.padding 0 (by decide))
    (by rw [leftEntry]; exact entry.sourcePC) (by rw [rightEntry]; exact entry.targetPC)
  obtain ⟨remaining,split,next,_safe⟩ := Tail.consume run rest lcode left entry.sourceTail comparison.sourceLocated
  have leftFrame := SClean.ReservedPath.execute lcode left (source_reserved _ left comparison.sourceLocated)
  have rightFrame := SClean.ReservedPath.execute rcode right (target_reserved_path _ right comparison.targetLocated)
  have savedHome := scalar_code_slot run left lcode comparison.sourceLocated comparison.sourceAllowed entry.sourceBase 8960 (by simp)
  rw [entry.sourceBase] at savedHome
  refine ⟨lcode,rcode,remaining,comparison,split,next,leftFrame.2.1.trans entry.sourceBase,rightFrame.2.1.trans entry.targetBase,
    local_memory run left right lcode rcode comparison entry.sourceBase entry.memory,savedHome.trans entry.sourceLR,?_,?_⟩
  · rw [readonly_memory right rcode comparison.targetReadonly]
    exact entry.targetLR
  · intro byte bound
    exact Word.execute_initialized rcode right _ (entry.initializedLR byte bound)

#print axioms helper_scan
end SDscan.Split.HelperIdent
