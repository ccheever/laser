import SPromote.SummarySound

/-!
[inferred] Actual scalar ALU outputs depend only on the checked read set,
including flags for conditional selects and SP for the general add/sub form.
Other physical registers may hold unrelated promoted values.
-- @ref LLP 0002.003#118-s4-the-route — generic dependency soundness for unchanged scalar instructions.
-/
namespace SPromote.PureSound
open Validator Showcase.FragmentV1 Lower.FragmentV1 Static
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def EqualInputs (inputs : List Nat) (source target : Arm64.State) : Prop :=
  (∀ q : Fin 31, q.val ∈ inputs → source.x q = target.x q) ∧
    (32 ∈ inputs → source.flags = target.flags)

private theorem write_reg_same_stack (state : Arm64.State) (r : Fin 31) (value : Addr) (stack : Bool) :
    (state.writeX (Recipe.reg r) value stack).x r = value := by
  simp [Arm64.State.writeX,r.isLt]

attribute [local simp] write_reg_same_stack

theorem read_input (inputs : List Nat) (source target : Arm64.State)
    (equal : EqualInputs inputs source target) (r : Arm64.Reg)
    (included : ∀ q ∈ register r, q ∈ inputs) : source.readX r = target.readX r := by
  by_cases valid : r.toNat < 31
  · have member : r.toNat ∈ inputs := included r.toNat (by simp [register,valid])
    simpa only [Arm64.State.readX,valid,↓reduceDIte] using equal.1 ⟨r.toNat,valid⟩ member
  · simp [Arm64.State.readX,valid]

theorem read_width (inputs : List Nat) (source target : Arm64.State)
    (equal : EqualInputs inputs source target) (stack : source.sp = target.sp)
    (width : Arm64.Width) (r : Arm64.Reg) (sp : Bool)
    (included : ∀ q ∈ register r, q ∈ inputs) : source.read width r sp = target.read width r sp := by
  have ordinary := read_input inputs source target equal r included
  unfold Arm64.State.read
  by_cases valid : r.toNat < 31
  · have same : source.x ⟨r.toNat,valid⟩ = target.x ⟨r.toNat,valid⟩ := by
      simpa only [Arm64.State.readX,valid,↓reduceDIte] using ordinary
    simp only [Arm64.State.readX,valid,↓reduceDIte,same]
  · cases sp <;> simp [Arm64.State.readX,valid,stack]

theorem operand_input (inputs : List Nat) (source target : Arm64.State)
    (equal : EqualInputs inputs source target) (stack : source.sp = target.sp)
    (width : Arm64.Width) (rhs : Arm64.Operand)
    (included : ∀ q ∈ operand rhs, q ∈ inputs) : Arm64.operand source width rhs = Arm64.operand target width rhs := by
  cases rhs with
  | imm value => rfl
  | shifted register shift amount =>
    have same := read_width inputs source target equal stack width register false included
    simp only [Arm64.operand,same]
  | extended register extend amount =>
    have same := read_input inputs source target equal register included
    simp only [Arm64.operand,same]

def supported : Arm64.Instr → Bool
  | .addSub .. | .logical .. | .moveWide .. | .bitfield .. | .bit .. |
      .shiftVar .. | .multiply .. | .select .. => true
  | _ => false

theorem output_register (inputs : List Nat) (destination : Arm64.Reg) (flags : Bool)
    (summary : Effects) (shape : some (normalize ⟨inputs,Static.destination destination flags⟩) = some summary)
    (q : Fin 31) (written : q.val ∈ summary.definitions) : destination = Recipe.reg q := by
  have same := Option.some.inj shape
  rw [← same] at written
  simp only [SummarySound.mem_normalize_definitions,Static.destination,List.mem_append] at written
  have raw : q.val ∈ register destination := by
    rcases written with physical | flag
    · exact physical
    · cases flags <;> simp at flag <;> omega
  have equal : q.val = destination.toNat := by
    unfold register at raw
    split at raw
    · exact List.mem_singleton.mp raw
    · contradiction
  apply BitVec.eq_of_toNat_eq
  simpa only [Recipe.reg_toNat] using equal.symm

theorem input_subsets (summary : Effects) (uses definitions : List Nat)
    (shape : some (normalize ⟨uses,definitions⟩) = some summary) :
    ∀ q ∈ uses, q ∈ summary.uses := by
  have same := Option.some.inj shape
  rw [← same]
  intro q member
  simpa only [SummarySound.mem_normalize_uses] using member

theorem flags_written (inputs : List Nat) (destination : Arm64.Reg) (flags : Bool)
    (summary : Effects) (shape : some (normalize ⟨inputs,Static.destination destination flags⟩) = some summary)
    (written : 32 ∈ summary.definitions) : flags = true := by
  have same := Option.some.inj shape
  rw [← same] at written
  have notRegister : 32 ∉ register destination := by
    unfold register
    split
    · rename_i valid
      simp only [List.mem_singleton]
      omega
    · simp
  have observed : 32 ∈ Static.destination destination flags := by
    simpa only [SummarySound.mem_normalize_definitions] using written
  cases flags with
  | false => exact False.elim (notRegister (by simpa [Static.destination] using observed))
  | true => rfl

theorem output_congr (instruction : Arm64.Instr) (summary : Effects)
    (checked : effects instruction = some summary) (eligible : supported instruction = true)
    (source target : Arm64.State) (equal : EqualInputs summary.uses source target)
    (stack : source.sp = target.sp) (q : Fin 31) (written : q.val ∈ summary.definitions) :
    (Arm64.exec instruction source).x q = (Arm64.exec instruction target).x q := by
  cases instruction with
  | addSub width subtract flags rd rn rhs =>
    have destination := output_register _ rd flags summary checked q written
    subst rd
    have uses := input_subsets summary _ _ checked
    have left := fun sp => read_width summary.uses source target equal stack width rn sp
      (fun r member => uses r (List.mem_append_left _ member))
    have right := operand_input summary.uses source target equal stack width rhs
      (fun r member => uses r (List.mem_append_right _ member))
    cases flags <;> simp [Arm64.execAdd,Arm64.State.write,left,right]
  | logical width operation invert rd rn rhs =>
    have destination := output_register _ rd (operation == .ands) summary checked q written
    subst rd
    have uses := input_subsets summary _ _ checked
    have left := read_width summary.uses source target equal stack width rn false
      (fun r member => uses r (List.mem_append_left _ member))
    have right := operand_input summary.uses source target equal stack width rhs
      (fun r member => uses r (List.mem_append_right _ member))
    cases operation <;> simp [Arm64.execLogical,Arm64.State.write,left,right]
  | moveWide width operation rd immediate amount =>
    have destination := output_register _ rd false summary checked q written
    subst rd
    cases operation with
    | movn => simp [Arm64.execMoveWide,Arm64.State.write]
    | movz => simp [Arm64.execMoveWide,Arm64.State.write]
    | movk =>
      have uses := input_subsets summary _ _ checked
      have same := read_width summary.uses source target equal stack width (Recipe.reg q) false uses
      simp [Arm64.execMoveWide,Arm64.State.write,same]
  | bitfield width signed rd rn rotate top =>
    have destination := output_register _ rd false summary checked q written
    subst rd
    have uses := input_subsets summary _ _ checked
    have same := read_width summary.uses source target equal stack width rn false uses
    simp [Arm64.execBitfield,Arm64.State.write,same]
  | bit width operation rd rn =>
    have destination := output_register _ rd false summary checked q written
    subst rd
    have uses := input_subsets summary _ _ checked
    have same := read_width summary.uses source target equal stack width rn false uses
    simp [Arm64.execBit,Arm64.State.write,same]
  | shiftVar width operation rd rn rm =>
    have destination := output_register _ rd false summary checked q written
    subst rd
    have uses := input_subsets summary _ _ checked
    have left := read_width summary.uses source target equal stack width rn false
      (fun r member => uses r (List.mem_append_left _ member))
    have right := read_width summary.uses source target equal stack width rm false
      (fun r member => uses r (List.mem_append_right _ member))
    change (source.write width (Recipe.reg q) _).x q = (target.write width (Recipe.reg q) _).x q
    simp [Arm64.State.write,left,right]
  | multiply width subtract rd rn rm ra =>
    have destination := output_register _ rd false summary checked q written
    subst rd
    have uses := input_subsets summary _ _ checked
    have left := read_width summary.uses source target equal stack width rn false
      (fun r member => uses r (by simp only [List.mem_append]; exact Or.inl (Or.inl member)))
    have right := read_width summary.uses source target equal stack width rm false
      (fun r member => uses r (by simp only [List.mem_append]; exact Or.inl (Or.inr member)))
    have accumulator := read_width summary.uses source target equal stack width ra false
      (fun r member => uses r (List.mem_append_right _ member))
    change (source.write width (Recipe.reg q) _).x q = (target.write width (Recipe.reg q) _).x q
    simp [Arm64.State.write,left,right,accumulator]
  | select width operation rd rn rm condition =>
    have destination := output_register _ rd false summary checked q written
    subst rd
    have uses := input_subsets summary _ _ checked
    have left := read_width summary.uses source target equal stack width rn false
      (fun r member => uses r (by simp only [List.mem_append]; exact Or.inl (Or.inl member)))
    have right := read_width summary.uses source target equal stack width rm false
      (fun r member => uses r (by simp only [List.mem_append]; exact Or.inl (Or.inr member)))
    have flags := equal.2 (uses 32 (by simp))
    change (source.write width (Recipe.reg q) _).x q = (target.write width (Recipe.reg q) _).x q
    simp [Arm64.State.write,left,right,flags]
  | _ => simp [supported] at eligible

theorem flags_congr (instruction : Arm64.Instr) (summary : Effects)
    (checked : effects instruction = some summary) (eligible : supported instruction = true)
    (source target : Arm64.State) (equal : EqualInputs summary.uses source target)
    (stack : source.sp = target.sp) (written : 32 ∈ summary.definitions) :
    (Arm64.exec instruction source).flags = (Arm64.exec instruction target).flags := by
  cases instruction with
  | addSub width subtract flags rd rn rhs =>
    have writes := flags_written _ rd flags summary checked written
    subst flags
    have uses := input_subsets summary _ _ checked
    have left := fun sp => read_width summary.uses source target equal stack width rn sp
      (fun r member => uses r (List.mem_append_left _ member))
    have right := operand_input summary.uses source target equal stack width rhs
      (fun r member => uses r (List.mem_append_right _ member))
    simp [Arm64.execAdd,left,right]
  | logical width operation invert rd rn rhs =>
    have writes := flags_written _ rd (operation == .ands) summary checked written
    have onlyAnds : operation = .ands := by
      simpa only [Recipe.logic_beq,decide_eq_true_eq] using writes
    subst operation
    have uses := input_subsets summary _ _ checked
    have left := read_width summary.uses source target equal stack width rn false
      (fun r member => uses r (List.mem_append_left _ member))
    have right := operand_input summary.uses source target equal stack width rhs
      (fun r member => uses r (List.mem_append_right _ member))
    simp [Arm64.execLogical,left,right]
  | moveWide width operation rd immediate amount =>
    have impossible := flags_written _ rd false summary checked written
    contradiction
  | bitfield width signed rd rn rotate top =>
    have impossible := flags_written _ rd false summary checked written
    contradiction
  | bit width operation rd rn =>
    have impossible := flags_written _ rd false summary checked written
    contradiction
  | shiftVar width operation rd rn rm =>
    have impossible := flags_written _ rd false summary checked written
    contradiction
  | multiply width subtract rd rn rm ra =>
    have impossible := flags_written _ rd false summary checked written
    contradiction
  | select width operation rd rn rm condition =>
    have impossible := flags_written _ rd false summary checked written
    contradiction
  | _ => simp [supported] at eligible

#print axioms output_congr
#print axioms flags_congr
end SPromote.PureSound
