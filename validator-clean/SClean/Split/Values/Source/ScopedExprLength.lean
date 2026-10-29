/- [observed] Local source-monitor adaptation of `validator-promote/SPromote/ScopedExprLength.lean`. Existing package files remain unchanged. -/
import SClean.Split.Values.Source.ScopedExprResult
import SClean.Split.Values.Source.FreeRecipes
import SClean.Split.Values.Source.ScopedExprLeafCode
import S4Homes.Recipe.ExpressionProof.Configured
import S4Homes.Recipe.ExpressionProof.LengthInputs
import S4Homes.Recipe.ExpressionProof.LeafCode

/-!
[inferred] Strengthen the existing leaf-S4Homes.Recipe.ExpressionProof.expression proof with public scope;
the source value, placement and home-relation proofs are reused unchanged.
[inferred] Length leaves use implicit constant lengths or initialized
parameter descriptors, including forwarded constant aliases.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — source lengths and checked descriptor recipes agree.
-/
namespace SClean.Split.Values.Source.ScopedExpr
open SPromote
open Validator
open Validator.Lower
open Showcase.FragmentV1 Lower.FragmentV1
open S4Homes S4Homes.R3 S4Homes.R3.ExpressionProof
open S4Homes.Recipe.ExpressionProof
open Showcase.FragmentV1 FragmentV1Alloc Validator.Lower.FragmentV1.Recipe
open Validator.Lower.FragmentV1.Encode (Item Label)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem length_correct (frame codeBase : Addr) (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : S4Homes.Recipe.ExpressionProof.Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (ctx : S4Homes.Recipe.ExpressionProof.Context) (depth start finish : Nat) (name : Name) (value : Value)
    (hc : S4Homes.Recipe.ExpressionProof.ContextAt p image ir ctx) (hd : DataRel p image a ir s)
    (small : p.entry.frameBytes ≤ 32768)
    (hs : S4Homes.Recipe.ExpressionProof.Slice image ctx depth (.len name) start finish)
    (hpc : s.machine.pc = a.imageBase+BitVec.ofNat 64 start)
    (heval : Showcase.FragmentV1.eval ir.frame ir.state (.len name) = .ok value) :
    Result frame codeBase p image a ir s ctx depth finish value := by
  have hdepth := S4Homes.Recipe.ExpressionProof.depth_bound image ctx depth (.len name) start finish hs
  have hexpr : S4Homes.Recipe.ExpressionProof.expression ctx depth (.len name) = S4Homes.Recipe.ExpressionProof.bufferPart ctx name true 0 := by
    rw [S4Homes.Recipe.ExpressionProof.expression]
    simp only [show ¬ depth ≥ 64 by omega,ite_false]
  have hprivate : name ≠ p.entry.frameArea := by
    intro he
    obtain ⟨fresh,output,_,_,_,hb,_⟩ := hs
    have heq : S4Homes.Recipe.ExpressionProof.bufferPart ctx name true 0 =
        throw (.unsupported "executable access to private frame arena") := by
      simp only [S4Homes.Recipe.ExpressionProof.bufferPart,hc.1,he,beq_self_eq_true,ite_true]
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
    have hlen := S4Homes.Recipe.ExpressionProof.pool_length p candidate image h a ir s ctx name buffer pool hc hd hbuffer hprivate hp
    apply pure_correct frame codeBase p candidate image h a ir s ctx depth start finish (.len name)
      (.bits .w64 (BitVec.ofNat 64 buffer.length)) (compactConstant 0 (BitVec.ofNat 64 pool.bytes.length)) hd hs hpc
    · rw [hexpr]
      have heq : S4Homes.Recipe.ExpressionProof.bufferPart ctx name true 0 = FragmentV1Alloc.constant 0 (BitVec.ofNat 64 pool.bytes.length) := by
        simp only [S4Homes.Recipe.ExpressionProof.bufferPart,hctxprivate,Bool.false_eq_true,ite_false,hc.1,hp,hpprivate]
        rfl
      rw [heq]
      exact R3.action_constant 0 _
    · exact PureCode.constant 0 (Or.inl rfl) _
    · rw [compactConstant_value,hlen]
      rfl
  | none =>
    have hpart : S4Homes.Recipe.ExpressionProof.bufferPart ctx name true 0 = (do
        let d ← liftM (descriptor ctx.frame name)
        FragmentV1Alloc.slot true 0 ctx.frame d.lengthOffset) := by
      simp only [S4Homes.Recipe.ExpressionProof.bufferPart,hctxprivate,Bool.false_eq_true,ite_false,hc.1,hp,hpprivate]
      rfl
    obtain ⟨d,hdlookup⟩ : ∃ d, descriptor ctx.frame name = .ok d := by
      obtain ⟨fresh,output,_,_,_,hb,_⟩ := hs
      rw [hexpr,hpart] at hb
      cases hlookup : descriptor ctx.frame name with
      | error e => rw [hlookup] at hb; cases hb
      | ok d => exact ⟨d,rfl⟩
    obtain ⟨hdmem,hbits,hinit⟩ := S4Homes.Recipe.ExpressionProof.descriptor_length p candidate image h a ir s ctx name buffer d hc hd hbuffer hprivate hdlookup
    have hslot : d.lengthOffset ∈ ctx.frame.slots := by
      have hx : d.lengthOffset ∈ ctx.frame.descriptors.flatMap (fun d => [d.baseOffset,d.lengthOffset]) :=
        List.mem_flatMap.mpr ⟨d,hdmem,by simp⟩
      simp only [FunctionFrame.slots,List.mem_append,hx,or_true,true_or]
    apply slotLoad_correct frame codeBase p candidate image h a ir s ctx depth start finish (.len name)
      (.bits .w64 (BitVec.ofNat 64 buffer.length)) (ctx.frame.offset+d.lengthOffset) hd hs hpc
    · rw [hexpr,hpart,hdlookup]
      exact R3.action_memoryAt true .x 0 6 _
    · exact allocation_slot_bound p image.allocation h.allocation ctx.frame hc.2.2.2.2.1 _ hslot
    · exact (FreeRecipes.allocated_slot p image.allocation h.allocation small ctx.frame hc.2.2.2.2.1 _ hslot).1
    · exact small
    · exact hinit
    · exact hbits

#print axioms length_correct
end SClean.Split.Values.Source.ScopedExpr
