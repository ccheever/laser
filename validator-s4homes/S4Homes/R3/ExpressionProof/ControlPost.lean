import S4Homes.R3.ExpressionProof.Configured
import S4Homes.R3.ExpressionProof.Spill
import S4Homes.R3.ExpressionProof.ControlSlices
import S4Homes.R3.ExpressionProof.RangeDomain

/-!
[observed] Adapted from `Simulation/Expressions/ControlPost.lean`; S3 remains unchanged.
[inferred] Explicit endpoints for pure blocks and conditional/unconditional
jumps. These local paths retain the same complete expression postcondition.
-- @ref LLP 0002.003#34-producers — compose range tests using checked instruction slices.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R3.ExpressionProof
open Showcase.FragmentV1 FragmentV1Alloc Recipe
open Encode (Item Label)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem EvaluationPost.trans (p : Program) (image : Image) (a : EntryInput) (ir : Config)
    (s t u : FragmentV1Machine.State) (ctx : Context) (depth middle finish : Nat) (left value : Value)
    (h : EvaluationPost p image a ir s t ctx depth middle left)
    (g : EvaluationPost p image a ir t u ctx depth finish value) :
    EvaluationPost p image a ir s u ctx depth finish value := by
  obtain ⟨hp,hpc,hv,hd,hf,ho⟩ := h
  obtain ⟨gp,gpc,gv,gd,gf,go⟩ := g
  refine ⟨hp.trans gp,gpc,gv,gd,?_,?_⟩
  · intro addr hout
    exact ⟨(gf addr hout).1.trans (hf addr hout).1,(gf addr hout).2.trans (hf addr hout).2⟩
  · intro k hk hkl
    exact ⟨(go k hk hkl).1.trans (ho k hk hkl).1,
      fun j hj => ((go k hk hkl).2 j hj).trans ((ho k hk hkl).2 j hj)⟩

theorem pure_action_post (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (ctx : Context) (depth start finish : Nat) (value : Value) (action : Build Unit) (code : List Arm64.Instr)
    (hd : DataRel p image a ir s) (hs : ActionSlice image action start finish)
    (hpc : s.machine.pc = a.imageBase+BitVec.ofNat 64 start)
    (ha : ActionCode action code) (hp : PureCode code)
    (hv : (Lower.execList code s.machine).x 0 = valueBits value) :
    EvaluationPost p image a ir s (Word.execute code s) ctx depth finish value := by
  obtain ⟨hfinish,halign,_,hslice⟩ := ActionSlice.code image action start finish code ha hs
  have hsnap : s.entry.input = a := by obtain ⟨pc,hh⟩ := hd; exact hh.snapshot.1
  have hmem : (Word.execute code s).machine.mem = s.machine.mem := by rw [Word.execute_machine]; exact hp.mem _
  have hinit := hp.initialized s
  refine ⟨⟨code,rfl,located_slice image a s start code hp.linear hslice halign hsnap hpc,
    Word.safe_of_no_access code s hp.access⟩,?_,?_,?_,?_,?_⟩
  · rw [Word.execute_machine,linear_pc _ _ hp.linear,hpc,hfinish,BitVec.ofNat_add,BitVec.add_assoc]
  · rw [Word.execute_machine]; exact hv
  · apply dataRel_readOnly p image a ir s _ h.allocation hd hmem hinit (Word.execute_entry _ _)
    · rw [Word.execute_machine]; exact hp.sp _
    · rw [Word.execute_machine]; exact hp.v _
    · intro r h0 h1 _ _; rw [Word.execute_machine]; exact hp.other _ _ h0 h1
  · intro addr _; exact ⟨congrFun hmem addr,congrFun hinit addr⟩
  · intro k _ _
    exact ⟨congrArg (fun m : Mem => m.readLE _ 8) hmem,fun j _ => congrFun hinit _⟩

def jump (condition : Option (BitVec 4)) (off : Addr) : Arm64.Instr :=
  match condition with | none => .branch false off | some cond => .branchCond cond off

theorem jump_post (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (ctx : Context) (depth start finish : Nat) (value : Value) (condition : Option (BitVec 4)) (off : Addr)
    (hd : DataRel p image a ir s)
    (hs : (image.intentions.drop (start/4)).take 1 = [jump condition off]) (halign : start % 4 = 0)
    (hpc : s.machine.pc = a.imageBase+BitVec.ofNat 64 start) (hv : s.machine.x 0 = valueBits value)
    (hj : (Arm64.exec (jump condition off) s.machine).pc = a.imageBase+BitVec.ofNat 64 finish) :
    EvaluationPost p image a ir s (Word.execute [jump condition off] s) ctx depth finish value := by
  have hsnap : s.entry.input = a := by obtain ⟨pc,hh⟩ := hd; exact hh.snapshot.1
  have hmem : (Word.execute [jump condition off] s).machine.mem = s.machine.mem := by cases condition <;> rfl
  have hinit : (Word.execute [jump condition off] s).initialized = s.initialized := by
    apply execute_initialized_of_noStores
    intro i hi state
    have same := List.mem_singleton.mp hi
    subst i
    cases condition <;> rfl
  refine ⟨⟨[jump condition off],rfl,located_single image a s start _ hs halign hsnap hpc,?_⟩,hj,?_,?_,?_,?_⟩
  · cases condition <;> simp [Word.Safe,jump,Lower.accesses]
  · cases condition <;> exact hv
  · apply dataRel_readOnly p image a ir s _ h.allocation hd hmem hinit (Word.execute_entry _ _)
    · cases condition <;> rfl
    · cases condition <;> rfl
    · intro r _ _ _ _; cases condition <;> rfl
  · intro addr _; exact ⟨congrFun hmem addr,congrFun hinit addr⟩
  · intro k _ _
    exact ⟨congrArg (fun m : Mem => m.readLE _ 8) hmem,fun j _ => congrFun hinit _⟩

theorem jump_address (base : Addr) (start finish : Nat) :
    base+BitVec.ofNat 64 start+BitVec.ofInt 64 (Int.ofNat finish-Int.ofNat start) = base+BitVec.ofNat 64 finish := by
  have ho (n : Nat) : BitVec.ofInt 64 (Int.ofNat n) = BitVec.ofNat 64 n := BitVec.ofInt_natCast 64 n
  rw [Int.sub_eq_add_neg,BitVec.ofInt_add,BitVec.ofInt_neg,ho finish,ho start,← BitVec.sub_eq_add_neg]
  have he : BitVec.ofNat 64 start+(BitVec.ofNat 64 finish-BitVec.ofNat 64 start) = BitVec.ofNat 64 finish := by
    rw [BitVec.add_comm,BitVec.sub_add_cancel]
  rw [BitVec.add_assoc,he]

#print axioms pure_action_post
#print axioms jump_post
end Validator.Lower.FragmentV1.S4Homes.R3.ExpressionProof
