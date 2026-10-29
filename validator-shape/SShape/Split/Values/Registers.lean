import SShape.Split.Values.Scalar

-- @ref LLP 0002.003#34-producers — compose actual register writes while excluding relocated LR payloads.
namespace SShape.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem view_pc (state : Arm64.State) (pc : Addr) (q : Nat) :
    view {state with pc := pc} q = view state q := rfl

theorem view_memory (state : Arm64.State) (mem : Mem) (q : Nat) :
    view {state with mem := mem} q = view state q := by
  unfold view SPromote.WordView.view
  split
  · rfl
  · split
    · rfl
    · simp

theorem view_write (state : Arm64.State) (rd : Reg) (value : Addr) (stack : Bool) (q : Nat) :
    view (state.writeX rd value stack) q = if q < 31 ∧ q = rd.toNat then value else view state q := by
  by_cases physical : rd.toNat < 31
  · unfold view SPromote.WordView.view Arm64.State.writeX
    simp only [physical,↓reduceDIte]
    by_cases scalar : q < 31
    · simp [scalar]
    · simp [scalar]
  · unfold view SPromote.WordView.view Arm64.State.writeX
    simp only [physical,↓reduceDIte]
    cases stack
    all_goals
      rw [if_neg (fun (both : q < 31 ∧ q = rd.toNat) => physical (both.2 ▸ both.1))]
      rfl

theorem live_write (before after : List Nat) (source target : Arm64.State) (rd : Reg)
    (left right : Addr) (leftStack rightStack : Bool) (equal : LiveEq before source target)
    (carried : ∀ q ∈ after, q ≠ rd.toNat → q ∈ before)
    (payload : rd.toNat < 31 → rd.toNat ∈ after → left = right) :
    LiveEq after (source.writeX rd left leftStack) (target.writeX rd right rightStack) := by
  intro q member
  rw [view_write,view_write]
  by_cases hit : q < 31 ∧ q = rd.toNat
  · rw [if_pos hit,if_pos hit]
    exact payload (hit.2 ▸ hit.1) (hit.2 ▸ member)
  · rw [if_neg hit,if_neg hit]
    by_cases same : q = rd.toNat
    · have high : ¬q < 31 := fun small => hit ⟨small,same⟩
      have limit := rd.isLt
      have q31 : q = 31 := by omega
      simp [view,SPromote.WordView.view,q31]
    · exact equal q (carried q member same)

theorem live_load (before after : List Nat) (source target : Arm64.State)
    (size : Arm64.Size) (rt rn : Reg) (mode : Address)
    (scalar : size ≠ .q) (plain : STune.Split.Values.plain mode)
    (equal : LiveEq before source target)
    (carried : ∀ q ∈ after, q ≠ rt.toNat → q ∈ before)
    (payload : rt.toNat < 31 → rt.toNat ∈ after →
      STune.Split.Values.loadValue source size rn mode = STune.Split.Values.loadValue target size rn mode) :
    LiveEq after (Arm64.exec (.memory true size rt rn mode) source)
      (Arm64.exec (.memory true size rt rn mode) target) := by
  rw [STune.Split.Values.load_state source size rt rn mode scalar plain,
    STune.Split.Values.load_state target size rt rn mode scalar plain]
  exact live_write before after source target rt _ _ false false equal carried payload

theorem live_store (before after : List Nat) (source target : Arm64.State)
    (size : Arm64.Size) (rt rn : Reg) (mode : Address)
    (scalar : size ≠ .q) (plain : STune.Split.Values.plain mode)
    (equal : LiveEq before source target) (carried : ∀ q ∈ after, q ∈ before) :
    LiveEq after (Arm64.exec (.memory false size rt rn mode) source)
      (Arm64.exec (.memory false size rt rn mode) target) := by
  intro q member
  rw [STune.Split.Values.store_state source size rt rn mode scalar plain,
    STune.Split.Values.store_state target size rt rn mode scalar plain]
  exact (view_memory source _ q).trans ((equal q (carried q member)).trans (view_memory target _ q).symm)

end SShape.Split.Values
