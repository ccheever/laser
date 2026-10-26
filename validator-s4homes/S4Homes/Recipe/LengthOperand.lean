import S4Homes.Recipe.LengthInputs
import S4Homes.R3.ExpressionProof.Pure
import S4Homes.R3.ExpressionProof.LoadFrame

/-!
[inferred] Buffer lengths go directly to x1, from an implicit constant or
an initialized descriptor. Source length identity is proved over all options.
-- @ref LLP 0002.003#118-s4-the-route — local operand selection preserves the LHS and load safety.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe
open Showcase.FragmentV1 FragmentV1.Recipe
open R3 (ActionCode action_constant action_memoryAt)
open R3.ExpressionProof (PureCode)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

private def metadata (ctx : S4Homes.Context) : Certificate.Context :=
  ⟨ctx.program, ctx.allocation, ctx.fn, ctx.frame, ctx.types, ctx.locations⟩

theorem length_operand (options : LoweringOptions) (p : Program) (candidate : AllocationCandidate)
    (image : Image) (h : Static options p candidate image) (a : EntryInput)
    (ir : Config) (s : FragmentV1Machine.State) (ctx : S4Homes.Context)
    (name : Name) (value : Value) (hc : ContextAt options p image ir ctx)
    (hd : DataRel p image a ir s)
    (built : ∃ fresh output, (bufferPart ctx name true 1).run {fresh} = .ok ((), output))
    (heval : Showcase.FragmentV1.eval ir.frame ir.state (.len name) = .ok value) :
    ∃ code, ActionCode (bufferPart ctx name true 1) code ∧
      FragmentV1.Recipe.linear code = true ∧ Word.Safe code s ∧
      (Lower.execList code s.machine).x 1 = valueBits value ∧
      (Lower.execList code s.machine).x 0 = s.machine.x 0 := by
  have context : Simulation.ContextAt p image ir (metadata ctx) := hc.2
  have hprivate : name ≠ p.entry.frameArea := by
    intro he
    obtain ⟨fresh, output, hb⟩ := built
    have fail : bufferPart ctx name true 1 =
        throw (.unsupported "executable access to private frame arena") := by
      simp only [bufferPart, hc.2.1, he, beq_self_eq_true, ite_true]
      rfl
    rw [fail] at hb
    cases hb
  have hctxprivate : (name == ctx.program.entry.frameArea) = false := by
    rw [hc.2.1]
    exact beq_eq_false_iff_ne.mpr hprivate
  have hpprivate : (name == p.entry.frameArea) = false := beq_eq_false_iff_ne.mpr hprivate
  obtain ⟨buffer, hbuffer, hvalue⟩ : ∃ buffer, ir.frame.buffer name = .ok buffer ∧
      value = .bits .w64 (BitVec.ofNat 64 buffer.length) := by
    cases hb : ir.frame.buffer name with
    | error e => simp [Showcase.FragmentV1.eval, hb, bind, Except.bind] at heval
    | ok buffer =>
      simp only [Showcase.FragmentV1.eval, hb, bind, Except.bind] at heval
      split at heval
      · exact ⟨buffer, rfl, (Except.ok.inj heval).symm⟩
      · cases heval
  subst value
  cases hp : p.constants.find? (·.name == name) with
  | some pool =>
    have length := LengthInputs.pool_length p candidate image h a ir s (metadata ctx)
      name buffer pool context hd hbuffer hprivate hp
    have action : bufferPart ctx name true 1 =
        FragmentV1Alloc.constant 1 (BitVec.ofNat 64 pool.bytes.length) := by
      simp only [bufferPart, hc.2.1, hp, hpprivate, Bool.false_eq_true, ite_false, ite_true]
    refine ⟨compactConstant 1 (BitVec.ofNat 64 pool.bytes.length), ?_,
      compactConstant_linear _ _, ?_, ?_, ?_⟩
    · rw [action]
      exact action_constant 1 _
    · exact Word.safe_of_no_access _ _ (PureCode.constant 1 (Or.inr rfl) _).access
    · rw [compactConstant_value, length]
      rfl
    · exact compactConstant_other _ 1 0 _ (by decide)
  | none =>
    have action : bufferPart ctx name true 1 = (do
        let d ← liftM (FragmentV1Alloc.descriptor ctx.frame name)
        FragmentV1Alloc.slot true 1 ctx.frame d.lengthOffset) := by
      simp only [bufferPart, hc.2.1, hp, hpprivate, Bool.false_eq_true, ite_false, ite_true]
    obtain ⟨d, lookup⟩ : ∃ d, FragmentV1Alloc.descriptor ctx.frame name = .ok d := by
      obtain ⟨fresh, output, hb⟩ := built
      rw [action] at hb
      cases lookup : FragmentV1Alloc.descriptor ctx.frame name with
      | error e => rw [lookup] at hb; cases hb
      | ok d => exact ⟨d, rfl⟩
    obtain ⟨member, bits, initialized⟩ := LengthInputs.descriptor_length p candidate image h a ir s
      (metadata ctx) name buffer d context hd hbuffer hprivate lookup
    have slot : d.lengthOffset ∈ ctx.frame.slots := by
      have hx : d.lengthOffset ∈ ctx.frame.descriptors.flatMap (fun d => [d.baseOffset, d.lengthOffset]) :=
        List.mem_flatMap.mpr ⟨d, member, by simp⟩
      simp only [FunctionFrame.slots, List.mem_append, hx, or_true, true_or]
    obtain ⟨_, relation⟩ := hd
    have base : s.machine.x 6 = a.frames := by
      simpa only [withPC] using relation.frameBase
    have region : frameRegion p a ∈ s.entry.regions := by
      rw [show s.entry.regions = entryRegions p a from relation.snapshot.2]
      exact privateFrameRegion_mem p a
    refine ⟨compactMemoryAt true .x 1 6 (ctx.frame.offset+d.lengthOffset), ?_,
      Simulation.Expressions.compactLoad_linear _ _ _ _, ?_, ?_, ?_⟩
    · rw [action, lookup]
      exact action_memoryAt true .x 1 6 _
    · exact compactSlot_safe p a s 1 _ true relation.frameBase region
        relation.artifactEntry.frameNoWrap
        (allocation_slot_bound p image.allocation h.allocation ctx.frame hc.2.2.2.2.2.1 _ slot)
        (fun _ => initialized)
    · have loaded := compactMemoryAt_load s.machine .x 1 6
        (ctx.frame.offset+d.lengthOffset) (by decide) (by decide)
      simp only [base, Arm64.Size.bytes, BitVec.setWidth_eq] at loaded
      exact loaded.trans bits
    · exact compactMemoryAt_load_other _ .x 1 6 0 _ (by decide) (by decide) (by decide)

#print axioms length_operand
end Validator.Lower.FragmentV1.S4Homes.Recipe
