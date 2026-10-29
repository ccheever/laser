import SShape.Split.Safety.Frames

-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — derive actual load/store addresses from the checked live operands.
namespace SShape.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Local.data Certificate.proposal STune.bundle bundle

theorem memory_form (i : Nat) (bound : i < 4419) (load : Bool) (size : Size) (rt rn : Reg) (mode : Address)
    (actual : Certificate.source i = .memory load size rt rn mode) :
    size ≠ .q ∧ rt.toNat < 31 ∧ rn.toNat < 30 ∧ STune.Split.Control.plainMode mode ∧
    (∀ q ∈ SPromote.Static.addressInputs mode, q < 30) := by
  have form := Local.form_checked i bound
  rw [actual] at form
  simp only [Local.form,Local.addressData,Bool.and_eq_true,decide_eq_true_eq] at form
  refine ⟨form.1.1.1,form.1.1.2,form.1.2.1.1,?_,?_⟩
  · cases mode <;> first | trivial | (simp [Local.plain] at form)
  · intro q member
    exact of_decide_eq_true (List.all_eq_true.mp form.1.2.2 q member)

theorem memory_address_live (i : Nat) (bound : i < 4419) (load : Bool) (size : Size) (rt rn : Reg) (mode : Address)
    (actual : Certificate.source i = .memory load size rt rn mode) :
    ∀ q ∈ SPromote.Static.register rn ++ SPromote.Static.addressInputs mode, q ∈ Local.live i := by
  intro q member
  have form := memory_form i bound load size rt rn mode actual
  have ordinary : q ≠ 30 := by
    rcases List.mem_append.mp member with first | second
    · have same : q = rn.toNat := by simpa only [SPromote.Static.register,show rn.toNat < 31 by omega,↓reduceIte,List.mem_singleton] using first
      omega
    · have := form.2.2.2.2 q second
      omega
  apply Local.uses_live i q bound
  rw [actual]
  simp only [Local.uses,List.mem_filter,bne_iff_ne,List.mem_append]
  exact ⟨Or.inl (List.mem_append.mp member),ordinary⟩

theorem address_equal (source target : Arm64.State) (live : List Nat) (base : Reg) (mode : Address)
    (equal : EqualLive live source target) (stack : source.sp = target.sp)
    (needed : ∀ q ∈ SPromote.Static.register base ++ SPromote.Static.addressInputs mode, q ∈ live) :
    (Arm64.address source base mode).1 = (Arm64.address target base mode).1 := by
  have first : source.readX base true = target.readX base true := by
    have value := SPromote.PureSound.read_width live source target equal stack .x64 base true
      (fun q member => needed q (List.mem_append_left _ member))
    simpa only [State.read,Arm64.Width.bits,BitVec.setWidth_eq] using value
  cases mode with
  | offset offset | pre offset | post offset => simp only [Arm64.address,first]
  | reg register extension amount =>
    have second := SPromote.PureSound.read_input live source target equal register
      (fun q member => needed q (List.mem_append_right _ member))
    simp only [Arm64.address,first,second]

theorem memory_address_equal (run : Run) (i : Nat) (source target : FragmentV1Machine.State)
    (bound : i < 4419) (related : Related run i source target)
    (load : Bool) (size : Size) (rt rn : Reg) (mode : Address)
    (actual : Certificate.source i = .memory load size rt rn mode) :
    (Arm64.address source.machine rn mode).1 = (Arm64.address target.machine rn mode).1 :=
  address_equal source.machine target.machine (Local.live i) rn mode related.values related.heap.stack
    (memory_address_live i bound load size rt rn mode actual)

theorem memory_carry (i j q : Nat) (bound : i < 4419) (next : j ∈ Local.next i)
    (load : Bool) (size : Size) (rt rn : Reg) (mode : Address)
    (actual : Certificate.source i = .memory load size rt rn mode)
    (member : q ∈ Local.live j) (unwritten : load = true → q ≠ rt.toNat) : q ∈ Local.live i := by
  rcases (Local.edge i j bound next).2 q member with writes | carried
  · rw [actual] at writes
    cases load with
    | false => contradiction
    | true =>
      have physical := (memory_form i bound true size rt rn mode actual).2.1
      have same : q = rt.toNat := by
        simpa only [Local.defs,↓reduceIte,SPromote.Static.register,physical,List.mem_singleton] using writes
      exact False.elim (unwritten rfl same)
  · exact carried

end SShape.Split.Safety
