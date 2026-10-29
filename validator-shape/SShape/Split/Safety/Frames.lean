import SShape.Split.Safety.FactsSound

/-!
[inferred] Frame lemmas operate on actual ISA execution and initialized-byte
ghosts. No memory-free replacement can introduce a data access or a write.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — frame the ordinary heap and saved-link payloads.
-/
namespace SShape.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
open STune.Split.Control (readByte BytesEqual LinkWords)
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Local.data Certificate.proposal STune.bundle bundle

theorem equal_restrict (before after : List Nat) (source target : Arm64.State)
    (equal : EqualLive before source target) (subset : ∀ q ∈ after, q ∈ before) : EqualLive after source target :=
  ⟨fun q member => equal.1 q (subset _ member),fun member => equal.2 (subset _ member)⟩

theorem heap_advance (run : Run) (source target nextSource nextTarget : FragmentV1Machine.State)
    (heap : Heap run source target)
    (sourceEntry : nextSource.entry = source.entry) (targetEntry : nextTarget.entry = target.entry)
    (sourceBase : nextSource.machine.x 6 = source.machine.x 6)
    (targetBase : nextTarget.machine.x 6 = target.machine.x 6)
    (sourceStack : nextSource.machine.sp = source.machine.sp)
    (targetStack : nextTarget.machine.sp = target.machine.sp)
    (bytes : BytesEqual (readByte run.a) nextSource nextTarget)
    (ghosts : ∀ address, nextSource.initialized address = nextTarget.initialized address)
    (link : ReturnOrigin run (nextSource.machine.x 30) (nextTarget.machine.x 30))
    (words : LinkWords run.a.frames (ReturnOrigin run) nextSource nextTarget) : Heap run nextSource nextTarget :=
  ⟨sourceEntry.trans heap.sourceEntry,targetEntry.trans heap.targetEntry,
    sourceBase.trans heap.sourceBase,targetBase.trans heap.targetBase,
    sourceStack.trans (heap.stack.trans targetStack.symm),bytes,ghosts,link,words⟩

theorem heap_no_stores (run : Run) (source target : FragmentV1Machine.State) (left right : Instr)
    (heap : Heap run source target) (leftReserved : ReservedInstruction left) (rightReserved : ReservedInstruction right)
    (leftStores : Arm64.Conformance.stores left source.machine = [])
    (rightStores : Arm64.Conformance.stores right target.machine = [])
    (link : ReturnOrigin run ((Word.exec left source).machine.x 30) ((Word.exec right target).machine.x 30)) :
    Heap run (Word.exec left source) (Word.exec right target) := by
  have first := SPromote.MemoryFrame.no_stores (fun _ => True) left source leftStores
  have second := SPromote.MemoryFrame.no_stores (fun _ => True) right target rightStores
  apply heap_advance run source target (Word.exec left source) (Word.exec right target) heap rfl rfl (leftReserved source.machine).2.1
    (rightReserved target.machine).2.1 (leftReserved source.machine).1 (rightReserved target.machine).1
  · intro address member
    exact (first address trivial).1.trans ((heap.bytes address member).trans (second address trivial).1.symm)
  · intro address
    exact (first address trivial).2.trans ((heap.ghosts address).trans (second address trivial).2.symm)
  · exact link
  · apply STune.Split.Control.link_words_frame _ _ source target _ _ heap.words
    · intro offset member byte bound
      exact first _ trivial
    · intro offset member byte bound
      exact (second _ trivial).1

theorem safe_transfer (run : Run) (source target : FragmentV1Machine.State) (heap : Heap run source target)
    (instruction other : Instr)
    (addresses : Lower.accesses instruction source.machine = Lower.accesses other target.machine)
    (safe : ∀ event ∈ Lower.accesses instruction source.machine, AccessAllowed source event) :
    ∀ event ∈ Lower.accesses other target.machine, AccessAllowed target event := by
  intro event member
  apply STune.Split.Safety.access_transfer source target event (heap.regions _ _ _) heap.ghosts
  exact safe event (addresses ▸ member)

theorem pure_summary (instruction : Instr) (summary : SPromote.Static.Effects)
    (supported : SPromote.PureSound.supported instruction = true)
    (effect : SPromote.Static.effects instruction = some summary) :
    Local.uses instruction = (summary.uses.filter (· < 34)).filter (· != 30) ∧
    Local.defs instruction = summary.definitions.filter (· < 34) := by
  cases instruction <;> simp only [SPromote.PureSound.supported] at supported <;> first | contradiction | skip
  all_goals simp only [Local.uses,Local.defs,STune.Checker.effects,effect,Bind.bind,Option.bind,Pure.pure,Option.getD_some]
  all_goals exact ⟨trivial,trivial⟩

theorem pure_values (run : Run) (i j : Nat) (source target : FragmentV1Machine.State)
    (bound : i < 4419) (next : j ∈ Local.next i) (related : Related run i source target)
    (supported : SPromote.PureSound.supported (Certificate.source i) = true) :
    EqualLive (Local.live j) (Arm64.exec (Certificate.source i) source.machine) (Arm64.exec (Certificate.source i) target.machine) := by
  have form := Local.form_checked i bound
  have pureForm : ∃ summary, SPromote.Static.effects (Certificate.source i) = some summary ∧
      ∀ q ∈ summary.uses++summary.definitions, q < 34 ∧ q ≠ 30 := by
    generalize actual : Certificate.source i = instruction at supported form ⊢
    cases instruction <;> simp only [SPromote.PureSound.supported] at supported <;> first | contradiction | skip
    all_goals
      simp only [Local.form,supported,Bool.true_and] at form
      cases effect : SPromote.Static.effects _ with
      | none => rw [effect] at form; contradiction
      | some summary =>
        rw [effect] at form
        exact ⟨summary,rfl,fun q member => of_decide_eq_true (List.all_eq_true.mp form q member)⟩
  obtain ⟨summary,effect,valid⟩ := pureForm
  have summaryEq := pure_summary _ summary supported effect
  have inputs : EqualLive summary.uses source.machine target.machine := by
    apply equal_restrict _ _ _ _ related.values
    intro q member
    have good := valid q (List.mem_append_left _ member)
    apply Local.uses_live i q bound
    rw [summaryEq.1]
    simp only [List.mem_filter,bne_iff_ne,decide_eq_true_eq]
    exact ⟨⟨member,good.1⟩,good.2⟩
  have carry : ∀ q ∈ Local.live j, q ∉ summary.definitions → q ∈ Local.live i := by
    intro q member absent
    rcases (Local.edge i j bound next).2 q member with written | carried
    · rw [summaryEq.2] at written
      exact False.elim (absent (List.mem_filter.mp written).1)
    · exact carried
  constructor
  · intro q member
    by_cases written : q.val ∈ summary.definitions
    · exact SPromote.PureSound.output_congr _ summary effect supported _ _ inputs related.heap.stack q written
    · have noWriteback := STune.Split.Control.scalar_no_writeback _ supported
      rw [SPromote.SummarySound.register_frame _ summary effect noWriteback source.machine q written,
        SPromote.SummarySound.register_frame _ summary effect noWriteback target.machine q written]
      exact related.values.1 q (carry q.val member written)
  · intro member
    by_cases written : 32 ∈ summary.definitions
    · exact SPromote.PureSound.flags_congr _ summary effect supported _ _ inputs related.heap.stack written
    · rw [SPromote.ScalarFrame.flags_frame _ summary effect supported source.machine written,
        SPromote.ScalarFrame.flags_frame _ summary effect supported target.machine written]
      exact related.values.2 (carry 32 member written)

end SShape.Split.Safety
