import SDscan.Split.Line.MemoryContext

/-! [inferred] Whole-state memory and ghost transport for an unchanged
memory word. Equal stores preserve equality on an arbitrary byte domain.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — carry safety and observations along the same physical memory update.
-/
namespace SDscan.Split.Line
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

theorem read_equal (source target : Mem) (address : Addr) (bytes : Nat)
    (same : ∀ i, i < bytes → source (address+BitVec.ofNat 64 i) = target (address+BitVec.ofNat 64 i)) :
    source.readLE address bytes = target.readLE address bytes := by
  induction bytes generalizing address with
  | zero => rfl
  | succ bytes ih =>
    have first : source address = target address := by simpa using same 0 (by omega)
    have rest : source.readLE (address+1) bytes = target.readLE (address+1) bytes := by
      apply ih
      intro i bound
      have shift : address+1+BitVec.ofNat 64 i = address+BitVec.ofNat 64 (i+1) := by
        rw [BitVec.ofNat_add]; bv_omega
      rw [shift]
      exact same (i+1) (by omega)
    simp only [Mem.readLE,first,rest]

theorem memory_addresses (beforeKeys : List Nat) (source target : Arm64.State)
    (same : Agree beforeKeys source target) (stack : source.sp = target.sp)
    (load : Bool) (size : Size) (rt rn : Reg) (mode : Address)
    (inputs : ∀ key ∈ (effects (.memory load size rt rn mode)).1, key ∈ beforeKeys) :
    Arm64.address source rn mode = Arm64.address target rn mode := by
  apply address_agree beforeKeys source target same stack rn mode
  intro key member
  exact inputs key (List.mem_append_left _ member)

theorem store_payload (beforeKeys : List Nat) (source target : Arm64.State)
    (same : Agree beforeKeys source target) (stack : source.sp = target.sp)
    (size : Size) (rt rn : Reg) (mode : Address)
    (inputs : ∀ key ∈ (effects (.memory false size rt rn mode)).1, key ∈ beforeKeys) :
    (if size == .q then source.readV rt else (source.readX rt).setWidth 128) =
      (if size == .q then target.readV rt else (target.readX rt).setWidth 128) := by
  by_cases vector : size == .q
  · simp only [vector,↓reduceIte]
    apply read_vector_agree beforeKeys source target same rt
    exact inputs (vecKey rt) (by simp [effects,vector])
  · simp only [vector,Bool.false_eq_true,↓reduceIte]
    apply congrArg (BitVec.setWidth 128)
    apply read_gp_agree beforeKeys source target same stack rt false
    intro key member
    exact inputs key (by simp only [effects,Bool.false_eq_true,↓reduceIte,vector]; exact List.mem_append_right _ member)

theorem memory_ghosts (source target : FragmentV1Machine.State) (load : Bool) (size : Size)
    (rt rn : Reg) (mode : Address)
    (sameAddress : Arm64.address source.machine rn mode = Arm64.address target.machine rn mode)
    (ghosts : source.initialized = target.initialized) :
    (Word.exec (.memory load size rt rn mode) source).initialized =
      (Word.exec (.memory load size rt rn mode) target).initialized := by
  cases load <;> funext address <;>
    simp only [Word.exec,FragmentV1Machine.written,Arm64.Conformance.stores,sameAddress,ghosts]

theorem memory_bytes (domain : Addr → Prop) (source target : Arm64.State)
    (load : Bool) (size : Size) (rt rn : Reg) (mode : Address) (plain : PlainMode mode)
    (sameAddress : Arm64.address source rn mode = Arm64.address target rn mode)
    (bytes : BytesEqual domain source.mem target.mem)
    (payload : load = false → (if size == .q then source.readV rt else (source.readX rt).setWidth 128) =
      (if size == .q then target.readV rt else (target.readX rt).setWidth 128)) :
    BytesEqual domain (Arm64.exec (.memory load size rt rn mode) source).mem
      (Arm64.exec (.memory load size rt rn mode) target).mem := by
  change BytesEqual domain (execMemory source load size rt rn mode).mem (execMemory target load size rt rn mode).mem
  rw [memory_plain source load size rt rn mode plain,memory_plain target load size rt rn mode plain]
  cases load with
  | true =>
    by_cases valid : rt.toNat < 31
    all_goals cases size <;> simpa [Arm64.State.writeX,valid,Arm64.State.writeV] using bytes
  | false =>
    simp only [Bool.false_eq_true,↓reduceIte,sameAddress,payload rfl]
    exact write_equal_on domain source.mem target.mem bytes _ _ _

theorem memory_safe (source target : FragmentV1Machine.State) (load : Bool) (size : Size)
    (rt rn : Reg) (mode : Address)
    (sameAddress : Arm64.address source.machine rn mode = Arm64.address target.machine rn mode)
    (regions : source.entry.regions = target.entry.regions) (ghosts : source.initialized = target.initialized)
    (safe : ∀ event ∈ Lower.accesses (.memory load size rt rn mode) source.machine, AccessAllowed source event) :
    ∀ event ∈ Lower.accesses (.memory load size rt rn mode) target.machine, AccessAllowed target event := by
  intro event member
  have left : event ∈ Lower.accesses (.memory load size rt rn mode) source.machine := by
    simpa only [Lower.accesses,sameAddress] using member
  exact access_transport source target regions ghosts event (safe event left)

#print axioms memory_bytes
#print axioms memory_safe
end SDscan.Split.Line
