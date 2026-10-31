import SDscan.Split.Line.Agreement

/-! [inferred] Address, ghost and byte-equality rules for unchanged memory
instructions. Read-domain provenance is an explicit input to read transport.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — preserve actual access events and shared bytes under unchanged stores.
-/
namespace SDscan.Split.Line
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

theorem read_gp_agree (keys : List Nat) (source target : Arm64.State) (same : Agree keys source target)
    (stack : source.sp = target.sp) (r : Reg) (useSP : Bool)
    (member : ∀ key ∈ gpKey r, key ∈ keys) : source.readX r useSP = target.readX r useSP := by
  by_cases valid : r.toNat < 31
  · simpa only [Arm64.State.readX,valid,↓reduceDIte] using
      same.1 ⟨r.toNat,valid⟩ (member r.toNat (by simp [gpKey,valid]))
  · cases useSP <;> simp [Arm64.State.readX,valid,stack]

theorem address_agree (keys : List Nat) (source target : Arm64.State) (same : Agree keys source target)
    (stack : source.sp = target.sp) (rn : Reg) (mode : Address)
    (inputs : ∀ key ∈ gpKey rn ++ addrKeys mode, key ∈ keys) :
    Arm64.address source rn mode = Arm64.address target rn mode := by
  have base := read_gp_agree keys source target same stack rn true
    (fun key member => inputs key (List.mem_append_left _ member))
  cases mode with
  | offset off => simp only [Arm64.address,base]
  | reg rm extend amount =>
    have index := read_gp_agree keys source target same stack rm false
      (fun key member => inputs key (List.mem_append_right _ member))
    simp only [Arm64.address,base,index]
  | pre off => simp only [Arm64.address,base]
  | post off => simp only [Arm64.address,base]

def PlainMode : Address → Prop
  | .offset _ | .reg .. => True
  | _ => False

theorem memory_plain (state : Arm64.State) (load : Bool) (size : Size) (rt rn : Reg) (mode : Address)
    (plain : PlainMode mode) :
    execMemory state load size rt rn mode =
      if load then
        if size == .q then state.writeV rt ((state.mem.readLE (Arm64.address state rn mode).1 16).setWidth 128)
        else state.writeX rt ((state.mem.readLE (Arm64.address state rn mode).1 size.bytes).setWidth 64)
      else {state with mem := (state.mem.writeLE (Arm64.address state rn mode).1 size.bytes
          ((if size == .q then state.readV rt else (state.readX rt).setWidth 128).setWidth (8*size.bytes)))} := by
  cases mode <;> first | rfl | contradiction

theorem memory_agree (beforeKeys afterKeys : List Nat) (source target : Arm64.State)
    (same : Agree beforeKeys source target) (stack : source.sp = target.sp)
    (load : Bool) (size : Size) (rt rn : Reg) (mode : Address) (plain : PlainMode mode)
    (inputs : ∀ key ∈ (effects (.memory load size rt rn mode)).1, key ∈ beforeKeys)
    (carry : ∀ key ∈ afterKeys, key ∉ (effects (.memory load size rt rn mode)).2 → key ∈ beforeKeys)
    (read : load = true → source.mem.readLE (Arm64.address source rn mode).1 size.bytes =
      target.mem.readLE (Arm64.address target rn mode).1 size.bytes) :
    Agree afterKeys (Arm64.exec (.memory load size rt rn mode) source)
      (Arm64.exec (.memory load size rt rn mode) target) := by
  change Agree afterKeys (execMemory source load size rt rn mode) (execMemory target load size rt rn mode)
  rw [memory_plain source load size rt rn mode plain,memory_plain target load size rt rn mode plain]
  cases load with
  | false =>
    change Agree afterKeys source target
    refine ⟨fun r member => same.1 r (carry r.val member ?_),fun member => same.2.1 (carry 32 member ?_),
      fun r member => same.2.2 r (carry (64+r.val) member ?_)⟩
    all_goals simp [effects]
  | true =>
    have values := read rfl
    cases size with
    | b | h | w | x =>
      apply write_gp_agree beforeKeys afterKeys source target same rt
      · exact congrArg (BitVec.setWidth 64) values
      · exact carry
    | q =>
      apply write_vector_agree beforeKeys afterKeys source target same rt
      · exact congrArg (BitVec.setWidth 128) values
      · intro key member absent
        exact carry key member (by simpa [effects] using absent)

def BytesEqual (domain : Addr → Prop) (source target : Mem) : Prop :=
  ∀ address, domain address → source address = target address

theorem write_equal_on (domain : Addr → Prop) (source target : Mem) (same : BytesEqual domain source target)
    (address : Addr) (bytes : Nat) (value : BitVec (8*bytes)) :
    BytesEqual domain (source.writeLE address bytes value) (target.writeLE address bytes value) := by
  induction bytes generalizing source target address with
  | zero => exact same
  | succ bytes ih =>
    apply ih
    intro point member
    by_cases equal : point = address
    · simp only [equal,↓reduceIte]
    · simp only [equal,↓reduceIte]
      exact same point member

theorem access_transport (source target : FragmentV1Machine.State)
    (regions : source.entry.regions = target.entry.regions) (ghosts : source.initialized = target.initialized)
    (event : Lower.Access) (allowed : FragmentV1Machine.AccessAllowed source event) :
    FragmentV1Machine.AccessAllowed target event := by
  simpa only [FragmentV1Machine.AccessAllowed,regions,ghosts] using allowed

#print axioms memory_agree
#print axioms write_equal_on
end SDscan.Split.Line
