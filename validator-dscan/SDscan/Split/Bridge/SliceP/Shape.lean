import SDscan.Split.Bridge.SliceP.Scope
import SDscan.Split.Bridge.SliceP.Public
import SDscan.Split.Bridge.SliceP.Static
import SDscan.Split.HelperIdent.ShapeScope
import SShape.Split.Control.Proof

/-! [inferred] The shape monitors supply dynamic non-frame provenance; the
finite operand check supplies direct frame bounds. Saved-link loads are
included in the direct-frame case rather than omitted as relocated values.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — account for every data-read and indirect-store byte on the actual shape path.
-/
namespace SDscan.Split.Bridge.SliceP
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000

theorem direct_read_public (run : SShape.Run) (state : FragmentV1Machine.State)
    (base : state.machine.x 6 = run.a.frames) (size : Size) (offset : Addr)
    (bounded : offset.toNat+size.bytes ≤ 25904) (byte : Nat) (small : byte < size.bytes) :
    PublicByte run.a ((Arm64.address state.machine 6 (.offset offset)).1+BitVec.ofNat 64 byte) := by
  have address : (Arm64.address state.machine 6 (.offset offset)).1+BitVec.ofNat 64 byte =
      run.a.frames+BitVec.ofNat 64 (offset.toNat+byte) := by
    change (state.machine.x 6+offset)+_ = _
    rw [base,BitVec.ofNat_add,BitVec.ofNat_toNat,BitVec.setWidth_eq,BitVec.add_assoc]
  rw [address]
  exact frame_byte_public run (offset.toNat+byte) (by omega)

theorem primitive_footprint (run : SShape.Run) (slots : List Nat) (good : GoodSlots slots)
    (instruction : Instr) (state : FragmentV1Machine.State)
    (base : state.machine.x 6 = run.a.frames) (form : frameForm instruction = true)
    (scope : HelperIdent.FrameScope.Primitive run.a.frames instruction state)
    (reads : HelperIdent.ReadScope.Primitive run.a instruction state) :
    Footprint run.a slots instruction state := by
  cases instruction <;> try (solve | constructor <;> simp [Lower.accesses,Arm64.Conformance.stores])
  case pair => simp [frameForm] at form
  case literal => simp [frameForm] at form
  case memory load size rt rn mode =>
    constructor
    · intro event member loaded byte small
      simp only [Lower.accesses,List.mem_singleton] at member
      subst event
      change load = true at loaded
      subst load
      by_cases direct : rn = 6
      · subst rn
        obtain ⟨offset,rfl,bounded⟩ := direct_frame_form true size rt mode form
        exact direct_read_public run state base size offset bounded byte small
      · simp only [HelperIdent.ReadScope.Primitive,direct,↓reduceIte] at reads
        exact byte_domain_public run _ (reads byte small)
    · intro direct address bytes member
      cases load with
      | true => simp [Arm64.Conformance.stores] at member
      | false =>
        simp only [Arm64.Conformance.stores,List.mem_singleton,Prod.mk.injEq] at member
        obtain ⟨rfl,rfl⟩ := member
        by_cases frame : rn = 6
        · subst rn
          obtain ⟨offset,rfl,_bounded⟩ := direct_frame_form false size rt mode form
          simp [DirectFrameStore] at direct
        · have classified : HelperIdent.FrameScope.Classified run.a.frames
              ⟨false,(Arm64.address state.machine rn mode).1,size.bytes⟩ := by
            unfold HelperIdent.FrameScope.Primitive at scope
            split at scope
            · rename_i equal
              exact False.elim (frame (Instr.memory.inj equal).2.2.2.1)
            · exact scope _ (List.mem_singleton_self _)
          exact classified_scope run.a.frames slots good run.entry.frameNoWrap _ classified

theorem path_footprint (run : SShape.Run) (slots : List Nat) (good : GoodSlots slots)
    (code : List Instr) (state : FragmentV1Machine.State)
    (base : state.machine.x 6 = run.a.frames)
    (located : Word.Located SShape.shapedImage code state)
    (scope : HelperIdent.ShapeScope.Output run.a code state) :
    PolicyPath (Footprint run.a slots) code state := by
  induction code generalizing state with
  | nil => trivial
  | cons instruction rest ih =>
    have member := Word.located_member SShape.shapedImage (instruction::rest) state located
      instruction (List.mem_cons_self ..)
    have form := List.all_eq_true.mp frame_forms instruction member
    have reserved := SShape.shaped_placement.2.2.2.2.2.2.2.2.2.2.1 instruction member
    exact ⟨primitive_footprint run slots good instruction state base form scope.1.1 scope.2.1,
      ih (Word.exec instruction state) ((reserved state.machine).2.1.trans base) located.2
        ⟨scope.1.2,scope.2.2⟩⟩

theorem shaped_policy (run : SShape.Run) (slots : List Nat) (good : GoodSlots slots) :
    PolicyPath (Footprint run.a slots) run.shaped run.target := by
  apply path_footprint run slots good run.shaped run.target
  · exact run.machine.2.2.2.2.2.2.2.2
  · exact (SShape.Split.Control.proof run).1
  · exact HelperIdent.ShapeScope.shaped run

#print axioms shaped_policy
end SDscan.Split.Bridge.SliceP
