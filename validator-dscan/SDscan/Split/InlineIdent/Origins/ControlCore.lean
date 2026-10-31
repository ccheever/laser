import SDscan.Split.InlineIdent.Origins.Forget

/-! [inferred] Interpret the control and alias facts discarded by abstract writes.
-- @ref LLP 0002.003#34-producers — overwritten registers cannot support retained comparison references.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false

abbrev OriginComparisonHolds (a : EntryInput) (host : Addr) (comparison : OriginCompare) (s : Arm64.State) : Prop :=
  ∃ left right : Addr,
    s.flags = (Arm64.addWithCarry left (~~~right) true).2 ∧
    comparison.leftFact.Holds a host left ∧ comparison.rightFact.Holds a host right ∧
    (∀ operand, comparison.left = some operand → operand.value s = left) ∧
    (∀ operand, comparison.right = some operand → operand.value s = right)
abbrev OriginAliasesHold (facts : OriginState) (s : Arm64.State) : Prop :=
  ∀ group ∈ facts.aliases, ∀ r ∈ group, ∀ q ∈ group, ∀ hr : r < 31, ∀ hq : q < 31,
    s.x ⟨r,hr⟩ = s.x ⟨q,hq⟩
def OriginCoreHolds (a : EntryInput) (host : Addr) (facts : OriginState) (s : Arm64.State) : Prop :=
  OriginRegistersHold a host facts s ∧
  (∀ comparison, facts.compare = some comparison → OriginComparisonHolds a host comparison s) ∧
  (∀ r cond, facts.truth = some (r,cond) → s.readX r = if Arm64.condition s.flags cond then 0 else 1) ∧
  OriginAliasesHold facts s

theorem origin_core_of_holds (a : EntryInput) (host : Addr) (facts : OriginState)
    (s : FragmentV1Machine.State) (holds : facts.Holds a host s) : OriginCoreHolds a host facts s.machine :=
  ⟨⟨holds.1,holds.2.1⟩,holds.2.2.2.1,holds.2.2.2.2.1,holds.2.2.2.2.2⟩

theorem origin_holds_of_core (a : EntryInput) (host : Addr) (facts : OriginState)
    (s : FragmentV1Machine.State) (core : OriginCoreHolds a host facts s.machine)
    (homes : ∀ offset fact, (offset,fact) ∈ facts.homes →
      fact.Holds a host (s.machine.mem.readLE (a.frames+BitVec.ofNat 64 offset) 8)) : facts.Holds a host s :=
  ⟨core.1.1,core.1.2,homes,core.2.1,core.2.2.1,core.2.2.2⟩

theorem origin_operand_frame (keys : List Nat) (source target : Arm64.State)
    (frame : ∀ r : Fin 31, r.val ∉ keys → target.x r = source.x r)
    (operand : OriginOperand) (absent : ∀ key ∈ originOperandUses operand, key ∉ keys) :
    operand.value target = operand.value source := by
  cases operand with
  | reg r => exact frame r (absent r.val (List.mem_singleton_self _))
  | literal value => rfl

theorem origin_forget_operand_sound (keys : List Nat) (operand kept : OriginOperand)
    (found : originForgetOperand keys operand = some kept) :
    kept = operand ∧ ∀ key ∈ originOperandUses operand, key ∉ keys := by
  unfold originForgetOperand at found
  split at found
  · contradiction
  · rename_i absent
    have equal : operand = kept := Option.some.inj found
    refine ⟨equal.symm,?_⟩
    intro key member present
    apply absent
    exact List.any_eq_true.mpr ⟨key,member,List.contains_iff_mem.mpr present⟩

theorem origin_forget_reference (keys : List Nat) (source target : Arm64.State)
    (frame : ∀ r : Fin 31, r.val ∉ keys → target.x r = source.x r)
    (reference : Option OriginOperand) (value : Addr)
    (holds : ∀ operand, reference = some operand → operand.value source = value) :
    ∀ kept, reference.bind (originForgetOperand keys) = some kept → kept.value target = value := by
  intro kept found
  cases actual : reference with
  | none => simp [actual] at found
  | some operand =>
    simp only [actual,Option.bind_some] at found
    obtain ⟨same,absent⟩ := origin_forget_operand_sound keys operand kept found
    subst kept
    exact (origin_operand_frame keys source target frame operand absent).trans (holds operand actual)

theorem origin_drop_aliases_members (keys : List Nat) (facts : OriginState) (group : List Nat)
    (member : group ∈ (keys.foldl originDropAlias facts).aliases) :
    ∃ original ∈ facts.aliases, ∀ r ∈ group, r ∈ original ∧ r ∉ keys := by
  induction keys generalizing facts with
  | nil => exact ⟨group,member,fun r present => ⟨present,by simp⟩⟩
  | cons key rest ih =>
    obtain ⟨middle,present,tail⟩ := ih (originDropAlias facts key) member
    obtain ⟨original,old,head⟩ := origin_drop_alias_member facts key middle present
    refine ⟨original,old,?_⟩
    intro r present
    obtain ⟨mid,restAbsent⟩ := tail r present
    obtain ⟨oldMember,headAbsent⟩ := head r mid
    exact ⟨oldMember,by simp [List.mem_cons,headAbsent,restAbsent]⟩

theorem origin_default_core (a : EntryInput) (host : Addr) (facts : OriginState) (source target : Arm64.State)
    (instruction : Instr) (holds : OriginCoreHolds a host facts source)
    (frame : ∀ r : Fin 31,
      r.val ∉ ((SShape.Split.Values.hardwareEffects instruction).getD ([],[])).2 → target.x r = source.x r)
    (flags : 32 ∉ ((SShape.Split.Values.hardwareEffects instruction).getD ([],[])).2 → target.flags = source.flags) :
    OriginCoreHolds a host (originDefault facts instruction) target := by
  let keys := ((SShape.Split.Values.hardwareEffects instruction).getD ([],[])).2
  have registers : OriginRegistersHold a host (originDefault facts instruction) target := by
    refine ⟨?_,?_⟩
    · change (originKillRegisters keys facts.gp).size = 31
      rw [origin_kill_size,holds.1.1]
    · exact origin_kill_holds a host facts source target holds.1 keys frame
  refine ⟨registers,?_,?_,?_⟩
  · intro comparison found
    change (if keys.contains 32 then none else facts.compare.map fun comparison =>
      {comparison with left := comparison.left.bind (originForgetOperand keys),right := comparison.right.bind (originForgetOperand keys)}) = some comparison at found
    split at found
    · contradiction
    · rename_i absent
      have flagEq : target.flags = source.flags := flags (by simpa using absent)
      cases original : facts.compare with
      | none => simp [original] at found
      | some old =>
        simp only [original,Option.map_some,Option.some.injEq] at found
        subst comparison
        obtain ⟨left,right,flagSource,leftHolds,rightHolds,leftRef,rightRef⟩ := holds.2.1 old original
        exact ⟨left,right,flagEq.trans flagSource,leftHolds,rightHolds,
          origin_forget_reference keys source target frame old.left left leftRef,
          origin_forget_reference keys source target frame old.right right rightRef⟩
  · intro r cond found
    change (if keys.contains 32 then none else facts.truth.filter fun predicate => !keys.contains predicate.1.toNat) = some (r,cond) at found
    split at found
    · contradiction
    · rename_i absent
      have flagEq : target.flags = source.flags := flags (by simpa using absent)
      cases original : facts.truth with
      | none => simp [original] at found
      | some old =>
        simp only [original,Option.filter_some] at found
        split at found
        · rename_i notWritten
          have same : old = (r,cond) := Option.some.inj found
          subst old
          have regEq : target.readX r = source.readX r := by
            by_cases bound : r.toNat < 31
            · simp only [Arm64.State.readX,bound,ite_true]
              exact frame ⟨r.toNat,bound⟩ (by simpa using notWritten)
            · simp [Arm64.State.readX,bound]
          rw [regEq,flagEq]
          exact holds.2.2.1 r cond original
        · contradiction
  · intro group member r rMember q qMember hr hq
    change group ∈ (keys.foldl originDropAlias facts).aliases at member
    obtain ⟨original,present,inside⟩ := origin_drop_aliases_members keys facts group member
    obtain ⟨rOld,rAbsent⟩ := inside r rMember
    obtain ⟨qOld,qAbsent⟩ := inside q qMember
    rw [frame ⟨r,hr⟩ rAbsent,frame ⟨q,hq⟩ qAbsent]
    exact holds.2.2.2 original present r rOld q qOld hr hq

#print axioms origin_default_core
end SDscan.Split.InlineIdent
