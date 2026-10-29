import SShape.Split.Memory.DemandSound
import SPromote.ScalarFrame
import STune.Split.Memory.ScalarStep

/-! [inferred] Relational scalar steps carry only the demanded registers and
flags; fresh target temporaries need no global equality hypothesis.
-- @ref LLP 0002.003#34-producers — lift checked physical read/write sets to actual scalar equality.
-/
namespace SShape.Split.Memory
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

abbrev Shared (i : Nat) := SPromote.PureSound.EqualInputs (Demand.row i).live
abbrev After (i : Nat) := SPromote.PureSound.EqualInputs ((Demand.row i).live ++ (Demand.row i).defs)

theorem after_shared (i j : Nat) (bound : i < 4419) (member : j ∈ (Demand.row i).next)
    (source target : Arm64.State) (after : After i source target) : Shared j source target := by
  have included (q : Nat) (live : q ∈ (Demand.row j).live) : q ∈ (Demand.row i).live ++ (Demand.row i).defs := by
    by_cases written : q ∈ (Demand.row i).defs
    · exact List.mem_append_right _ written
    · exact List.mem_append_left _ (Demand.carry i bound j member q live written)
  exact ⟨fun q member => after.1 q (included q.val member),fun member => after.2 (included 32 member)⟩

theorem raw_map (instruction : Instr) (uses defs : List Nat)
    (checked : (STune.Checker.effects instruction).map (fun (u,d) => (u.filter (· != 30),d.filter (· != 30))) = some (uses,defs)) :
    ∃ summary : SPromote.Static.Effects, SPromote.Static.effects instruction = some summary ∧
      uses = (summary.uses.filter (· < 34)).filter (· != 30) ∧
      defs = (summary.definitions.filter (· < 34)).filter (· != 30) := by
  unfold STune.Checker.effects at checked
  cases raw : SPromote.Static.effects instruction with
  | none => simp only [raw,Bind.bind,Option.bind,Option.map_none] at checked; contradiction
  | some summary =>
    simp only [raw,Bind.bind,Option.bind,Pure.pure,Option.map_some,Option.some.injEq,Prod.mk.injEq] at checked
    exact ⟨summary,rfl,checked.1.symm,checked.2.symm⟩

theorem pure_raw (i : Nat) (bound : i < 4419) (outside : Demand.interior i = false) (normal : Demand.special i = false)
    (eligible : SPromote.PureSound.supported (Certificate.source i) = true) :
    ∃ summary : SPromote.Static.Effects, SPromote.Static.effects (Certificate.source i) = some summary ∧
      (∀ q, q < 34 → q ≠ 30 → (q ∈ (Demand.row i).uses ↔ q ∈ summary.uses)) ∧
      (∀ q, q < 34 → q ≠ 30 → (q ∈ (Demand.row i).defs ↔ q ∈ summary.definitions)) := by
  have checked := Demand.ordinary_effects i bound outside normal
  have mapped : Demand.effects (Certificate.source i) =
      (STune.Checker.effects (Certificate.source i)).map (fun (u,d) => (u.filter (· != 30),d.filter (· != 30))) := by
    cases word : Certificate.source i <;> simp only [word,SPromote.PureSound.supported] at eligible
    all_goals first | contradiction | rfl
  rw [mapped] at checked
  obtain ⟨summary,raw,uses,defs⟩ := raw_map _ _ _ checked
  refine ⟨summary,raw,?_,?_⟩
  · intro q small notLink
    rw [uses]
    simp [small,notLink]
  · intro q small notLink
    rw [defs]
    simp [small,notLink]

theorem pure_inputs (i : Nat) (bound : i < 4419) (outside : Demand.interior i = false) (normal : Demand.special i = false)
    (eligible : SPromote.PureSound.supported (Certificate.source i) = true)
    (summary : SPromote.Static.Effects) (raw : SPromote.Static.effects (Certificate.source i) = some summary)
    (source target : Arm64.State) (shared : Shared i source target) :
    SPromote.PureSound.EqualInputs summary.uses source target := by
  obtain ⟨actual,found,uses,defs⟩ := pure_raw i bound outside normal eligible
  have same : actual = summary := Option.some.inj (found.symm.trans raw)
  subst actual
  have form := (Demand.ordinary i bound outside normal).1
  have scalar : STune.Split.Memory.Metadata.scalar (Certificate.source i) = true := by
    cases word : Certificate.source i <;> simp only [word,SPromote.PureSound.supported] at eligible
    all_goals first | contradiction | (simpa only [word,Demand.sourceForm,STune.Split.Memory.Metadata.targetForm] using form)
  obtain ⟨other,otherRaw,safe,_⟩ := STune.Split.Memory.MetadataSound.scalar _ scalar
  have same : other = summary := Option.some.inj (otherRaw.symm.trans raw)
  subst other
  constructor
  · intro q member
    have notLink := STune.Split.Memory.ScalarMeaning.not_link q.val (safe q.val member)
    exact shared.1 q (Demand.uses_live i bound q.val ((uses q.val (by have := q.isLt; omega) notLink).mpr member))
  · intro member
    exact shared.2 (Demand.uses_live i bound 32 ((uses 32 (by decide) (by decide)).mpr member))

theorem pure_after (i : Nat) (bound : i < 4419) (outside : Demand.interior i = false) (normal : Demand.special i = false)
    (eligible : SPromote.PureSound.supported (Certificate.source i) = true)
    (source target : Arm64.State) (shared : Shared i source target) (stack : source.sp = target.sp) :
    After i (Arm64.exec (Certificate.source i) source) (Arm64.exec (Certificate.source i) target) := by
  obtain ⟨summary,raw,uses,defs⟩ := pure_raw i bound outside normal eligible
  have inputs := pure_inputs i bound outside normal eligible summary raw source target shared
  have noWriteback : SPromote.SummarySound.NoWriteback (Certificate.source i) := by
    cases word : Certificate.source i <;> simp_all [SPromote.PureSound.supported,SPromote.SummarySound.NoWriteback]
  constructor
  · intro q member
    have notLink : q.val ≠ 30 := by
      rcases List.mem_append.mp member with before | defined
      · rcases Demand.live_data i bound q.val before with physical | flags
        · exact physical.2
        · have := q.isLt; omega
      · intro same
        have checked := Demand.ordinary_effects i bound outside normal
        have mapped : Demand.effects (Certificate.source i) =
            (STune.Checker.effects (Certificate.source i)).map (fun (u,d) => (u.filter (· != 30),d.filter (· != 30))) := by
          cases word : Certificate.source i <;> simp only [word,SPromote.PureSound.supported] at eligible
          all_goals first | contradiction | rfl
        rw [mapped] at checked
        obtain ⟨_,_,_,definition⟩ := raw_map _ _ _ checked
        rw [definition] at defined
        have different := (List.mem_filter.mp defined).2
        simpa [same] using different
    by_cases written : q.val ∈ summary.definitions
    · exact SPromote.PureSound.output_congr _ summary raw eligible source target inputs stack q written
    · rw [SPromote.SummarySound.register_frame _ summary raw noWriteback source q written,
        SPromote.SummarySound.register_frame _ summary raw noWriteback target q written]
      apply shared.1 q
      rcases List.mem_append.mp member with before | defined
      · exact before
      · exact False.elim (written ((defs q.val (by have := q.isLt; omega) notLink).mp defined))
  · intro member
    by_cases written : 32 ∈ summary.definitions
    · exact SPromote.PureSound.flags_congr _ summary raw eligible source target inputs stack written
    · rw [SPromote.ScalarFrame.flags_frame _ summary raw eligible source written,
        SPromote.ScalarFrame.flags_frame _ summary raw eligible target written]
      apply shared.2
      rcases List.mem_append.mp member with before | defined
      · exact before
      · exact False.elim (written ((defs 32 (by decide) (by decide)).mp defined))

end SShape.Split.Memory
