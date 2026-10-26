import S4Homes.Recipe.ExpressionProof.Configured
import S4Homes.Recipe.ExpressionProof.LengthInputs
import S4Homes.Recipe.ExpressionProof.LeafCode

/-!
[observed] Syntax/static port of `S4Homes/R3/ExpressionProof/Length.lean`.
The nozeroWide arithmetic and representation lemmas are reused unchanged.
[inferred] Length leaves use implicit constant lengths or initialized
parameter descriptors, including forwarded constant aliases.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — source lengths and checked descriptor recipes agree.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.ExpressionProof
open R3 R3.ExpressionProof
open Showcase.FragmentV1 FragmentV1Alloc FragmentV1.Recipe
open Encode (Item Label)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem length_correct (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (ctx : Context) (depth start finish : Nat) (name : Name) (value : Value)
    (hc : ContextAt p image ir ctx) (hd : DataRel p image a ir s)
    (hs : Slice image ctx depth (.len name) start finish)
    (hpc : s.machine.pc = a.imageBase+BitVec.ofNat 64 start)
    (heval : Showcase.FragmentV1.eval ir.frame ir.state (.len name) = .ok value) :
    Result p image a ir s ctx depth finish value := by
  have hdepth := depth_bound image ctx depth (.len name) start finish hs
  have hexpr : ExpressionProof.expression ctx depth (.len name) = bufferPart ctx name true 0 := by
    rw [ExpressionProof.expression]
    simp only [show ¬ depth ≥ 64 by omega,ite_false]
  have hprivate : name ≠ p.entry.frameArea := by
    intro he
    obtain ⟨fresh,output,_,_,_,hb,_⟩ := hs
    have heq : bufferPart ctx name true 0 =
        throw (.unsupported "executable access to private frame arena") := by
      simp only [bufferPart,hc.1,he,beq_self_eq_true,ite_true]
      rfl
    rw [hexpr,heq] at hb
    cases hb
  have hpprivate : (name == p.entry.frameArea) = false := beq_eq_false_iff_ne.mpr hprivate
  have hctxprivate : (name == ctx.program.entry.frameArea) = false := by
    rw [hc.1]
    exact beq_eq_false_iff_ne.mpr hprivate
  obtain ⟨buffer,hbuffer,hvalue⟩ : ∃ buffer, ir.frame.buffer name = .ok buffer ∧
      value = .bits .w64 (BitVec.ofNat 64 buffer.length) := by
    cases hb : ir.frame.buffer name with
    | error e => simp [Showcase.FragmentV1.eval,hb,bind,Except.bind] at heval
    | ok buffer =>
      simp only [Showcase.FragmentV1.eval,hb,bind,Except.bind] at heval
      split at heval
      · exact ⟨buffer,rfl,(Except.ok.inj heval).symm⟩
      · cases heval
  subst value
  cases hp : p.constants.find? (·.name == name) with
  | some pool =>
    have hlen := pool_length p candidate image h a ir s ctx name buffer pool hc hd hbuffer hprivate hp
    apply pure_correct p candidate image h a ir s ctx depth start finish (.len name)
      (.bits .w64 (BitVec.ofNat 64 buffer.length)) (compactConstant 0 (BitVec.ofNat 64 pool.bytes.length)) hd hs hpc
    · rw [hexpr]
      have heq : bufferPart ctx name true 0 = FragmentV1Alloc.constant 0 (BitVec.ofNat 64 pool.bytes.length) := by
        simp only [bufferPart,hctxprivate,Bool.false_eq_true,ite_false,hc.1,hp,hpprivate]
        rfl
      rw [heq]
      exact R3.action_constant 0 _
    · exact PureCode.constant 0 (Or.inl rfl) _
    · rw [compactConstant_value,hlen]
      rfl
  | none =>
    have hpart : bufferPart ctx name true 0 = (do
        let d ← liftM (descriptor ctx.frame name)
        FragmentV1Alloc.slot true 0 ctx.frame d.lengthOffset) := by
      simp only [bufferPart,hctxprivate,Bool.false_eq_true,ite_false,hc.1,hp,hpprivate]
      rfl
    obtain ⟨d,hdlookup⟩ : ∃ d, descriptor ctx.frame name = .ok d := by
      obtain ⟨fresh,output,_,_,_,hb,_⟩ := hs
      rw [hexpr,hpart] at hb
      cases hlookup : descriptor ctx.frame name with
      | error e => rw [hlookup] at hb; cases hb
      | ok d => exact ⟨d,rfl⟩
    obtain ⟨hdmem,hbits,hinit⟩ := descriptor_length p candidate image h a ir s ctx name buffer d hc hd hbuffer hprivate hdlookup
    have hslot : d.lengthOffset ∈ ctx.frame.slots := by
      have hx : d.lengthOffset ∈ ctx.frame.descriptors.flatMap (fun d => [d.baseOffset,d.lengthOffset]) :=
        List.mem_flatMap.mpr ⟨d,hdmem,by simp⟩
      simp only [FunctionFrame.slots,List.mem_append,hx,or_true,true_or]
    apply slotLoad_correct p candidate image h a ir s ctx depth start finish (.len name)
      (.bits .w64 (BitVec.ofNat 64 buffer.length)) (ctx.frame.offset+d.lengthOffset) hd hs hpc
    · rw [hexpr,hpart,hdlookup]
      exact R3.action_memoryAt true .x 0 6 _
    · exact allocation_slot_bound p image.allocation h.allocation ctx.frame hc.2.2.2.2.1 _ hslot
    · exact hinit
    · exact hbits

#print axioms length_correct
end Validator.Lower.FragmentV1.S4Homes.Recipe.ExpressionProof
