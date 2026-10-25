import S4Homes.R3.Data.Build

/-!
[observed] S3's reference-scope writer laws, instantiated with executable items.
-- @ref LLP 0002.003#34-producers — independently resolve configured expression slices.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R3.Data
open Showcase.FragmentV1 FragmentV1Alloc
open Simulation.Statements (bind_ok)
set_option backward.isDefEq.respectTransparency false

def CodeRef (item : Encode.Item) (target : Encode.Label) : Prop :=
  match item with
  | .branch _ name | .branchCond _ name | .compareBranch _ _ _ name => target = name
  | _ => False

def PoolRef (item : Encode.Item) (target : Encode.Label) : Prop :=
  match item with
  | .adr _ name => target = name
  | _ => False

def LocalBranches (items : List Encode.Item) : Prop :=
  ∀ item ∈ items, ∀ target, CodeRef item target → .label target ∈ items

def PoolReferences (items : List Encode.Item) (pools : List FragmentV1Machine.PoolOffset) : Prop :=
  ∀ item ∈ items, ∀ target, PoolRef item target → ∃ pool ∈ pools, pool.name = target

def Scoped (allowed : List Encode.Label) (items : List Encode.Item) : Prop :=
  ∀ item ∈ items, ∀ target, CodeRef item target → .label target ∈ items ∨ target ∈ allowed

theorem scoped_append {allowed : List Encode.Label} {xs ys : List Encode.Item}
    (hx : Scoped allowed xs) (hy : Scoped allowed ys) : Scoped allowed (xs++ys) := by
  intro item hm target ht
  rcases List.mem_append.mp hm with hm | hm
  · rcases hx item hm target ht with h | h
    · exact Or.inl (List.mem_append_left _ h)
    · exact Or.inr h
  · rcases hy item hm target ht with h | h
    · exact Or.inl (List.mem_append_right _ h)
    · exact Or.inr h

theorem poolReferences_append {pools : List FragmentV1Machine.PoolOffset} {xs ys : List Encode.Item}
    (hx : PoolReferences xs pools) (hy : PoolReferences ys pools) : PoolReferences (xs++ys) pools := by
  intro item hm target ht
  rcases List.mem_append.mp hm with hm | hm
  · exact hx item hm target ht
  · exact hy item hm target ht

def Produces (action : Build α) (allowed : List Encode.Label) (pools : List FragmentV1Machine.PoolOffset) : Prop :=
  ∀ input value output, action.run input = .ok (value, output) →
    ∃ items, output.items = items.reverse ++ input.items ∧
      Scoped allowed items ∧ PoolReferences items pools

theorem produces_pure (value : α) (allowed : List Encode.Label) (pools : List FragmentV1Machine.PoolOffset) :
    Produces (pure value) allowed pools := by
  intro input actual output h
  cases h
  exact ⟨[], rfl, by simp [Scoped], by simp [PoolReferences]⟩

theorem produces_lift (action : LowerM α) (allowed : List Encode.Label) (pools : List FragmentV1Machine.PoolOffset) :
    Produces (monadLift action) allowed pools := by
  intro input actual output h
  cases action with
  | error e => cases h
  | ok value =>
    cases h
    exact ⟨[], rfl, by simp [Scoped], by simp [PoolReferences]⟩

theorem produces_fresh (allowed : List Encode.Label) (pools : List FragmentV1Machine.PoolOffset) :
    Produces freshLabel allowed pools := by
  intro input actual output h
  cases h
  exact ⟨[], rfl, by simp [Scoped], by simp [PoolReferences]⟩

theorem produces_emit (item : Encode.Item) (allowed : List Encode.Label) (pools : List FragmentV1Machine.PoolOffset)
    (hc : Scoped allowed [item]) (hp : PoolReferences [item] pools) : Produces (emit item) allowed pools := by
  intro input actual output h
  cases h
  exact ⟨[item], rfl, hc, hp⟩

theorem produces_instruction (instruction : Arm64.Instr) (allowed : List Encode.Label)
    (pools : List FragmentV1Machine.PoolOffset) : Produces (ins instruction) allowed pools := by
  apply produces_emit
  · simp [Scoped, CodeRef]
  · simp [PoolReferences, PoolRef]

theorem produces_mark (name : Encode.Label) (allowed : List Encode.Label) (pools : List FragmentV1Machine.PoolOffset) :
    Produces (mark name) allowed pools := by
  apply produces_emit
  · simp [Scoped, CodeRef]
  · simp [PoolReferences, PoolRef]

theorem produces_bind (action : Build α) (next : α → Build β)
    (allowed : List Encode.Label) (pools : List FragmentV1Machine.PoolOffset)
    (ha : Produces action allowed pools) (hb : ∀ value, Produces (next value) allowed pools) :
    Produces (action >>= next) allowed pools := by
  intro input value output h
  rw [StateT.run_bind] at h
  obtain ⟨pair, ha', hb'⟩ := (bind_ok _ _ _).mp h
  rcases pair with ⟨middle, state⟩
  obtain ⟨xs, hx, hsx, hpx⟩ := ha input middle state ha'
  obtain ⟨ys, hy, hsy, hpy⟩ := hb middle state value output hb'
  exact ⟨xs++ys, by simp only [List.reverse_append, hy, hx, List.append_assoc],
    scoped_append hsx hsy, poolReferences_append hpx hpy⟩

theorem produces_if (condition : Prop) [Decidable condition] (yes no : Build α)
    (allowed : List Encode.Label) (pools : List FragmentV1Machine.PoolOffset)
    (hy : Produces yes allowed pools) (hn : Produces no allowed pools) :
    Produces (if condition then yes else no) allowed pools := by split <;> assumption

theorem produces_close_mark (action : Build Unit) (target : Encode.Label) (allowed : List Encode.Label)
    (pools : List FragmentV1Machine.PoolOffset) (ha : Produces action (target::allowed) pools) :
    Produces (do action; mark target) allowed pools := by
  intro input value output h
  rw [StateT.run_bind] at h
  obtain ⟨pair, ha', hb⟩ := (bind_ok _ _ _).mp h
  rcases pair with ⟨result, state⟩
  obtain ⟨items, hi, hc, hp⟩ := ha input result state ha'
  have hout : output.items = .label target :: state.items := by cases hb; rfl
  refine ⟨items++[.label target], by simp [hout, hi, List.reverse_append], ?_, ?_⟩
  · intro item hm name href
    rcases List.mem_append.mp hm with hm | hm
    · rcases hc item hm name href with marked | external
      · exact Or.inl (List.mem_append_left _ marked)
      · rcases List.mem_cons.mp external with rfl | external
        · exact Or.inl (by simp)
        · exact Or.inr external
    · have he : item = .label target := List.mem_singleton.mp hm
      subst item
      exact False.elim href
  · exact poolReferences_append hp (by simp [PoolReferences, PoolRef])

theorem produces_forIn (xs : List α) (initial : β) (body : α → β → Build (ForInStep β))
    (allowed : List Encode.Label) (pools : List FragmentV1Machine.PoolOffset)
    (h : ∀ value acc, Produces (body value acc) allowed pools) :
    Produces (forIn xs initial body) allowed pools := by
  induction xs generalizing initial with
  | nil => exact produces_pure _ _ _
  | cons value xs ih =>
    rw [List.forIn_cons]
    apply produces_bind _ _ _ _ (h value initial)
    intro step
    cases step with
    | done result => exact produces_pure _ _ _
    | yield result => exact ih result

theorem produces_scoped_empty {action : Build α} {pools : List FragmentV1Machine.PoolOffset}
    (h : Produces action [] pools) {fresh : Nat} {value : α} {output : BuildState}
    (hr : action.run {fresh} = .ok (value, output)) :
    LocalBranches output.items.reverse ∧ PoolReferences output.items.reverse pools := by
  obtain ⟨items, hi, hc, hp⟩ := h {fresh} value output hr
  have he : output.items.reverse = items := by simp [hi]
  rw [he]
  refine ⟨?_, hp⟩
  intro item hm target ht
  exact (hc item hm target ht).resolve_right (by simp)

end Validator.Lower.FragmentV1.S4Homes.R3.Data
