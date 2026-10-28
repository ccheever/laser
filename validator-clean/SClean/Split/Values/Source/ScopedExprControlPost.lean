/- [observed] Local source-monitor adaptation of `validator-promote/SPromote/ScopedExprControlPost.lean`. Existing package files remain unchanged. -/
import SClean.Split.Values.Source.ScopedExprResult
import SClean.Split.Values.Source.FreeRecipes
import S4Homes.Recipe.ExpressionProof.Configured
import S4Homes.Recipe.ExpressionProof.Spill
import S4Homes.R3.ExpressionProof.ControlSlices
import S4Homes.R3.ExpressionProof.RangeDomain

/-!
[inferred] Strengthen the existing expression proof with public scope,
retaining its source values and complete home relation.
[inferred] Explicit endpoints for pure blocks and conditional/unconditional
jumps. These local paths retain the same complete S4Homes.Recipe.ExpressionProof.expression postcondition.
-- @ref LLP 0002.003#34-producers — compose range tests using checked instruction slices.
-/
namespace SClean.Split.Values.Source.ScopedExpr
open SPromote
open Validator
open Validator.Lower
open Showcase.FragmentV1 Lower.FragmentV1
open S4Homes
open Validator
open Validator.Lower
open Showcase.FragmentV1 Lower.FragmentV1
open S4Homes S4Homes.R3 S4Homes.R3.ExpressionProof
open S4Homes.Recipe.ExpressionProof
open Showcase.FragmentV1 FragmentV1Alloc Validator.Lower.FragmentV1.Recipe
open Validator.Lower.FragmentV1.Encode (Item Label)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem pure_action_post (scopeFrame codeBase : Addr) (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : S4Homes.Recipe.ExpressionProof.Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (ctx : S4Homes.Recipe.ExpressionProof.Context) (depth start finish : Nat) (value : Value) (action : Build Unit) (code : List Arm64.Instr)
    (hd : DataRel p image a ir s) (hs : ActionSlice image action start finish)
    (hpc : s.machine.pc = a.imageBase+BitVec.ofNat 64 start)
    (ha : R3.ActionCode action code) (hp : PureCode code)
    (hv : (Lower.execList code s.machine).x 0 = valueBits value) :
    EvaluationPost scopeFrame codeBase p image a ir s (Word.execute code s) ctx depth finish value := by
  obtain ⟨hfinish,halign,_,hslice⟩ := ActionSlice.code image action start finish code ha hs
  have hsnap : s.entry.input = a := by obtain ⟨pc,hh⟩ := hd; exact hh.snapshot.1
  have hmem : (Word.execute code s).machine.mem = s.machine.mem := by rw [Word.execute_machine]; exact hp.mem _
  have hinit := hp.initialized s
  refine ⟨⟨code,rfl,located_slice image a s start code hp.linear hslice halign hsnap hpc,
    Word.safe_of_no_access code s hp.access,FreeRecipes.no_access scopeFrame codeBase code s hp.access⟩,?_,?_,?_,?_,?_⟩
  · rw [Word.execute_machine,linear_pc _ _ hp.linear,hpc,hfinish,BitVec.ofNat_add,BitVec.add_assoc]
  · rw [Word.execute_machine]; exact hv
  · apply dataRel_readOnly p image a ir s _ h.allocation hd hmem hinit (Word.execute_entry _ _)
    · rw [Word.execute_machine]; exact hp.sp _
    · rw [Word.execute_machine]; exact hp.v _
    · intro r h0 h1 _ _; rw [Word.execute_machine]; exact hp.other _ _ h0 h1
  · intro addr _; exact ⟨congrFun hmem addr,congrFun hinit addr⟩
  · intro k _ _
    exact ⟨congrArg (fun m : Mem => m.readLE _ 8) hmem,fun j _ => congrFun hinit _⟩

theorem jump_post (scopeFrame codeBase : Addr) (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : S4Homes.Recipe.ExpressionProof.Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (ctx : S4Homes.Recipe.ExpressionProof.Context) (depth start finish : Nat) (value : Value) (condition : Option (BitVec 4)) (off : Addr)
    (hd : DataRel p image a ir s)
    (hs : (image.intentions.drop (start/4)).take 1 = [jump condition off]) (halign : start % 4 = 0)
    (hpc : s.machine.pc = a.imageBase+BitVec.ofNat 64 start) (hv : s.machine.x 0 = valueBits value)
    (hj : (Arm64.exec (jump condition off) s.machine).pc = a.imageBase+BitVec.ofNat 64 finish) :
    EvaluationPost scopeFrame codeBase p image a ir s (Word.execute [jump condition off] s) ctx depth finish value := by
  have hsnap : s.entry.input = a := by obtain ⟨pc,hh⟩ := hd; exact hh.snapshot.1
  have hmem : (Word.execute [jump condition off] s).machine.mem = s.machine.mem := by cases condition <;> rfl
  have hinit : (Word.execute [jump condition off] s).initialized = s.initialized := by
    apply execute_initialized_of_noStores
    intro i hi state
    have same := List.mem_singleton.mp hi
    subst i
    cases condition <;> rfl
  refine ⟨⟨[jump condition off],rfl,located_single image a s start _ hs halign hsnap hpc,?_,?_⟩,hj,?_,?_,?_,?_⟩
  · cases condition <;> simp [Word.Safe,jump,Lower.accesses]
  · exact EntryScope.free_path scopeFrame codeBase _ s (by cases condition <;> rfl)
  · cases condition <;> exact hv
  · apply dataRel_readOnly p image a ir s _ h.allocation hd hmem hinit (Word.execute_entry _ _)
    · cases condition <;> rfl
    · cases condition <;> rfl
    · intro r _ _ _ _; cases condition <;> rfl
  · intro addr _; exact ⟨congrFun hmem addr,congrFun hinit addr⟩
  · intro k _ _
    exact ⟨congrArg (fun m : Mem => m.readLE _ 8) hmem,fun j _ => congrFun hinit _⟩

#print axioms pure_action_post
#print axioms jump_post
end SClean.Split.Values.Source.ScopedExpr
