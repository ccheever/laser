import S4Homes.Recipe.CallRows.Contracts
import S4Homes.Recipe.CallRows.ReturnResume.CopyStep
import S4Homes.Recipe.CallRows.ReturnResume.CopyRecipe

/-!
[observed] Port of S3's left-to-right result-list induction over the wide copy step.
-- @ref LLP 0002.003#118-s4-the-route — preserve sequential assignment and remaining result slots.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.ReturnResume
open R3
open Showcase.FragmentV1 Simulation.Frames
set_option backward.isDefEq.respectTransparency false
theorem copy_assignments (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : CallRows.Static p candidate image) (homes : HomeLaws) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (data : R3.DataRel p image a ir s) (ctx : Context) (context : CallRows.ContextAt p image ir ctx)
    (callee : FunctionFrame) (calleeMember : callee ∈ image.allocation.frames)
    (names : List Name) (offsets : List Nat) (values : List Value) (state : Showcase.FragmentV1.State)
    (arity : names.length = offsets.length) (valuesArity : offsets.length = values.length)
    (subset : ∀ offset ∈ offsets, offset ∈ callee.results)
    (lookup : ∀ pair ∈ names.zip offsets, contextHome ctx pair.1 = .ok (resumeHome ctx pair.1))
    (ready : ∀ offset value, (offset, value) ∈ offsets.zip values →
      SlotInitialized s (a.frames + BitVec.ofNat 64 (callee.offset + offset)) ∧
      s.machine.mem.readLE (a.frames + BitVec.ofNat 64 (callee.offset + offset)) 8 = valueBits value)
    (assigned : assignValues ir.frame ir.state names values = .ok state)
    (located : Word.Located image ((names.zip offsets).flatMap (resultCopyCode ctx callee)) s) :
    ∃ t, t = Word.execute ((names.zip offsets).flatMap (resultCopyCode ctx callee)) s ∧
      Word.Segment image s t ∧ R3.DataRel p image a {ir with state} t ∧
      ∀ offset ∈ callee.results, SlotSame s t (a.frames + BitVec.ofNat 64 (callee.offset + offset)) := by
  induction names generalizing ir s offsets values with
  | nil =>
    have offsetsEmpty : offsets = [] := List.length_eq_zero_iff.mp arity.symm
    subst offsets
    have valuesEmpty : values = [] := List.length_eq_zero_iff.mp valuesArity.symm
    subst values
    have stateEq : state = ir.state := by simpa only [assignValues, pure, Except.pure, Except.ok.injEq] using assigned.symm
    refine ⟨s, rfl, Word.Segment.refl image s, ?_, ?_⟩
    · simpa only [stateEq] using data
    · intro offset member
      exact ⟨rfl, fun _ _ => rfl⟩
  | cons name names ih =>
    cases offsets with
    | nil => simp at arity
    | cons offset offsets =>
      cases values with
      | nil => simp at valuesArity
      | cons value values =>
        have firstLocated := ((Word.located_append image _ _ s).mp located).1
        have laterLocated := ((Word.located_append image _ _ s).mp located).2
        cases written : ir.frame.write ir.state name value with
        | error e => simp [assignValues, written, bind, Except.bind] at assigned
        | ok middle =>
          have tailAssigned : assignValues ir.frame middle names values = .ok state := by
            simpa only [assignValues, written, bind, Except.bind] using assigned
          have firstReady := ready offset value (by simp)
          have firstLookup := lookup (name, offset) (by simp)
          obtain ⟨u, sameU, firstSegment, firstData, firstSlots⟩ := copy_result_write p candidate image static homes a ir s
            data ctx context callee calleeMember name (resumeHome ctx name) firstLookup offset (subset offset (by simp))
            value middle written firstReady.1 firstReady.2 firstLocated
          have nextReady (other : Nat) (observed : Value) (member : (other, observed) ∈ offsets.zip values) :
              SlotInitialized u (a.frames + BitVec.ofNat 64 (callee.offset + other)) ∧
              u.machine.mem.readLE (a.frames + BitVec.ofNat 64 (callee.offset + other)) 8 = valueBits observed := by
            have old := ready other observed (by simp [member])
            have inOffsets : other ∈ offsets := List.of_mem_zip member |>.1
            have same := firstSlots other (subset other (by simp [inOffsets]))
            exact ⟨slotSame_initialized s u _ same old.1, same.1.trans old.2⟩
          obtain ⟨t, sameT, tailSegment, tailData, tailSlots⟩ := ih {ir with state := middle} u firstData context
            offsets values (by simpa using arity)
            (by simpa using valuesArity)
            (fun other member => subset other (by simp [member]))
            (fun pair member => lookup pair (by simp [member])) nextReady tailAssigned
            (by simpa only [sameU, resultCopyCode, List.flatMap_def, List.zip_eq_zipWith] using laterLocated)
          refine ⟨t, ?_, firstSegment.trans tailSegment, tailData, ?_⟩
          · rw [List.zip_cons_cons, List.flatMap_cons, Word.execute_append]
            simpa only [sameU, resultCopyCode] using sameT
          · intro other member
            have first := firstSlots other member
            have last := tailSlots other member
            exact ⟨last.1.trans first.1, fun j hj => (last.2 j hj).trans (first.2 j hj)⟩


#print axioms copy_assignments
end Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.ReturnResume
