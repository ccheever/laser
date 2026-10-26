import S4Homes.Recipe.ExpressionProof.Slices
import S4Homes.Recipe.ExpressionProof.Configured
import S4Homes.R3.ExpressionProof.PureCode
import S4Homes.R3.ExpressionProof.LoadFrame

/-!
[observed] Syntax/static port of `S4Homes/R3/ExpressionProof/LeafCode.lean`.
The nozeroWide arithmetic and representation lemmas are reused unchanged.
[inferred] Full expression postconditions for pure leaves and initialized
full-slot leaves, located using their actual builder output.
-- @ref LLP 0002.003#34-producers — leaf recipes establish data and evaluation frames at actual image offsets.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.ExpressionProof
open R3 R3.ExpressionProof
open Showcase.FragmentV1 FragmentV1.Recipe
open Encode (Item Label)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem pure_correct (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (ctx : Certificate.Context) (depth start finish : Nat) (expr : Expr) (value : Value) (code : List Arm64.Instr)
    (hd : DataRel p image a ir s) (hs : Slice image ctx depth expr start finish)
    (hpc : s.machine.pc = a.imageBase+BitVec.ofNat 64 start)
    (ha : R3.ActionCode (ExpressionProof.expression ctx depth expr) code) (hp : PureCode code)
    (hv : (Lower.execList code s.machine).x 0 = valueBits value) :
    Result p image a ir s ctx depth finish value := by
  obtain ⟨hfinish,halign,_,hslice⟩ := slice_action image ctx depth expr start finish code ha hs
  have hentry : s.entry.input = a := by obtain ⟨pc,hh⟩ := hd; exact hh.snapshot.1
  apply result_readOnly p image a ir s ctx depth finish value code h.allocation hd
  · exact located_slice image a s start code hp.linear hslice halign hentry hpc
  · exact Word.safe_of_no_access code s hp.access
  · rw [Word.execute_machine,linear_pc _ _ hp.linear,hpc,hfinish,BitVec.ofNat_add,BitVec.add_assoc]
  · rw [Word.execute_machine]; exact hv
  · rw [Word.execute_machine]; exact hp.mem _
  · exact hp.initialized _
  · rw [Word.execute_machine]; exact hp.sp _
  · rw [Word.execute_machine]; exact hp.v _
  · intro r h0 h1 _ _; rw [Word.execute_machine]; exact hp.other _ _ h0 h1

theorem slotLoad_correct (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (ctx : Certificate.Context) (depth start finish : Nat) (expr : Expr) (value : Value) (off : Nat)
    (hd : DataRel p image a ir s) (hs : Slice image ctx depth expr start finish)
    (hpc : s.machine.pc = a.imageBase+BitVec.ofNat 64 start)
    (ha : R3.ActionCode (ExpressionProof.expression ctx depth expr) (compactMemoryAt true .x 0 6 off))
    (hb : off+8 ≤ p.entry.frameBytes) (hi : SlotInitialized s (a.frames+BitVec.ofNat 64 off))
    (hv : s.machine.mem.readLE (a.frames+BitVec.ofNat 64 off) 8 = valueBits value) :
    Result p image a ir s ctx depth finish value := by
  obtain ⟨hfinish,halign,_,hslice⟩ := slice_action image ctx depth expr start finish _ ha hs
  obtain ⟨pc,hdata⟩ := hd
  have hbase : s.machine.x 6 = a.frames := hdata.frameBase
  apply result_readOnly p image a ir s ctx depth finish value (compactMemoryAt true .x 0 6 off)
    h.allocation ⟨pc,hdata⟩
  · exact located_slice image a s start _ (compactLoad_linear _ _ _ _) hslice halign hdata.snapshot.1 hpc
  · apply compactSlot_safe p a s 0 off true hbase ?_ hdata.artifactEntry.frameNoWrap hb (fun _ => hi)
    rw [show s.entry.regions = entryRegions p a from hdata.snapshot.2]
    exact privateFrameRegion_mem p a
  · rw [Word.execute_machine,linear_pc _ _ (compactLoad_linear _ _ _ _),hpc,hfinish,
      BitVec.ofNat_add,BitVec.add_assoc]
  · rw [Word.execute_machine,compactMemoryAt_load _ .x 0 6 off (by decide) (by decide),hbase]
    change (s.machine.mem.readLE (a.frames+BitVec.ofNat 64 off) 8).setWidth 64 = _
    rw [BitVec.setWidth_eq]
    exact hv
  · rw [Word.execute_machine]; exact compactMemoryAt_load_mem _ .x _ _ _ (by decide)
  · exact execute_initialized_of_noStores _ _ (compactLoad_noStores _ _ _ _)
  · rw [Word.execute_machine]; exact compactLoad_sp _ .x _ _ _ (by decide)
  · rw [Word.execute_machine]; exact compactLoad_v _ .x _ _ _ (by decide)
  · intro r h0 _ _ h17
    rw [Word.execute_machine]
    exact compactMemoryAt_load_other _ .x _ _ _ _ (by decide) h0 h17

#print axioms slotLoad_correct
end Validator.Lower.FragmentV1.S4Homes.Recipe.ExpressionProof
