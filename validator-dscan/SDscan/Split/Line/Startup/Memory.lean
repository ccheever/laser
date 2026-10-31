import SDscan.Split.Line.Startup.Assignment
import SDscan.Split.Line.FrameProvenance

/-! [inferred] The two startup stores through x1 address the admitted levels
region, so they cannot touch any private frame word.
-- @ref LLP 0002.003#34-producers — derive initial root-home protection from the real scratch argument.
-/
namespace SDscan.Split.Line.Startup
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

def indirectCheck (i : Nat) : Bool := match codeAt i with
  | some (.memory false size _ rn mode) => decide (rn = 6) ||
      decide ((i = 58 ∧ size = .x ∧ rn = 1 ∧ mode = .offset 0) ∨
        (i = 66 ∧ size = .b ∧ rn = 1 ∧ mode = .offset 0))
  | _ => true

theorem indirect_checked : (List.range 76).all indirectCheck = true := by decide +kernel

theorem scratch_outside (run : Run 3) (slots : List Nat)
    (bounds : ∀ slot ∈ slots, slot+8 ≤ 25904) (offset width : Nat) (inside : offset+width ≤ 92688) :
    SPromote.Scope.Outside run.a.frames slots (run.a.scratch+BitVec.ofNat 64 offset) width := by
  let region : Region := ⟨lexerS3.entry.levels,.levels,run.a.scratch,92688,8,true⟩
  have fixed : region ∈ SPromote.ShiftedRegions.fixedRegions lexerS3 run.a := by
    simp only [SPromote.ShiftedRegions.fixedRegions,List.mem_cons,List.not_mem_nil,or_false]
    exact Or.inr (Or.inr (Or.inr (Or.inl rfl)))
  have member := SClean.ReferenceContract.fixed_member run.a region fixed
  have nowrap := (run.contract.2.2.2.2.2.2.1 region member).1
  have disjoint := privateFrameRegion_disjoint run.contract member (by change BufferRole.levels ≠ .frames; decide)
  intro byte small
  apply SPromote.PrivateMemory.outside_of_region run.a.frames slots region 25904 run.entry.frameNoWrap bounds
    (by simpa only [Region.Disjoint,privateFrameRegion,show lexerS3.entry.frameBytes = 25904 from rfl] using disjoint.symm)
  rw [BitVec.add_assoc,←BitVec.ofNat_add]
  exact Hoare.CoreRules.region_offset_contains region nowrap (offset+byte) (by change offset+byte < 92688; omega)

theorem indirect_outside (run : Run 3) (i : Nat) (bound : i < 76) (s : Arm64.State)
    (held : Holds run.a (row i) s) (size : Size) (rt rn : Reg) (mode : Address)
    (actual : codeAt i = some (.memory false size rt rn mode)) (nonframe : rn ≠ 6)
    (slots : List Nat) (bounds : ∀ slot ∈ slots, slot+8 ≤ 25904) :
    SPromote.Scope.Outside run.a.frames slots (Arm64.address s rn mode).1 size.bytes := by
  have cert := List.all_eq_true.mp indirect_checked i (List.mem_range.mpr bound)
  simp only [indirectCheck,actual,Bool.or_eq_true,decide_eq_true_eq] at cert
  rcases cert with frame | first | second
  · exact False.elim (nonframe frame)
  · obtain ⟨rfl,rfl,rfl,rfl⟩ := first
    have pointer := held 1 (by decide) 1
    rw [pointer_masks.1] at pointer
    have pointer : s.x 1 = run.a.scratch := pointer rfl
    change SPromote.Scope.Outside run.a.frames slots (s.x 1+0#64) 8
    rw [BitVec.add_zero,pointer]
    simpa only [BitVec.add_zero] using scratch_outside run slots bounds 0 8 (by decide)
  · obtain ⟨rfl,rfl,rfl,rfl⟩ := second
    have pointer := held 1 (by decide) 2
    rw [pointer_masks.2] at pointer
    have pointer : s.x 1 = run.a.scratch+8 := pointer rfl
    change SPromote.Scope.Outside run.a.frames slots (s.x 1+0#64) 1
    rw [BitVec.add_zero,pointer]
    exact scratch_outside run slots bounds 8 1 (by decide)

theorem root_store_scope (run : Run 3) (trace : SourceTrace run) (instruction : Instr)
    (rest : List Instr) (source : FragmentV1Machine.State) (history : History run trace (instruction::rest) source)
    (bound : sourceIndex run source < 76) (held : Holds run.a (row (sourceIndex run source)) source.machine) :
    StoreScope run instruction source.machine := by
  intro linkFalse rootFalse address bytes stored
  have current := history.position
  have form := context_form instruction (source_context _ current.1 instruction current.2.1).2
  have shape := context_data_shape instruction form
  cases shape with
  | free _ checked =>
    rw [(data_free_effects instruction checked source.machine).2] at stored
    contradiction
  | memory load size rt rn mode plain =>
    cases load with
    | true => contradiction
    | false =>
      by_cases frame : rn = 6
      · subst rn
        exact frame_store_scope run source history.facts.base size rt mode
          (source_frame_class _ current.1 _ current.2.1) linkFalse rootFalse address bytes stored
      · have outside := indirect_outside run _ bound source.machine held size rt rn mode current.2.1 frame
          protectedSlots (fun offset member => (protected_slot_bounds offset member).2)
        change (address,bytes) ∈ [((Arm64.address source.machine rn mode).1,size.bytes)] at stored
        have same := List.mem_singleton.mp stored
        have addressEq : address = (Arm64.address source.machine rn mode).1 := congrArg Prod.fst same
        have bytesEq : bytes = size.bytes := congrArg Prod.snd same
        rw [addressEq,bytesEq]
        exact outside

#print axioms indirect_outside
#print axioms root_store_scope
end SDscan.Split.Line.Startup
