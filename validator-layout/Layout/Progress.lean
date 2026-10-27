import Layout.Simulation
import Layout.Checker

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — [inferred] stop simulation at the first external return, and bound zero-step target paths by a finite rank.
namespace Layout.Progress
open Validator
open Arm64 (decode)
open Showcase.FragmentV1.FragmentV1Machine

structure Until (stop : State → Prop) (rel : State → State → Prop) (rank : State → Nat) : Prop where
  step : ∀ s t s', rel s t → ¬ stop s →
    Showcase.FragmentV1.FragmentV1Machine.step s = some s' →
    ∃ n t', run n t = some t' ∧ rel s' t' ∧ (n = 0 → rank s' < rank s)

def NoStopBefore (stop : State → Prop) (n : Nat) (s : State) : Prop :=
  ∀ k, k < n → ∀ u, run k s = some u → ¬ stop u

/-- No step law is required after the old completion. This matters because
the total machine may decode arbitrary caller bytes beyond external return. -/
theorem simulate_until {stop : State → Prop} {rel : State → State → Prop} {rank : State → Nat}
    (sim : Until stop rel rank) (n : Nat) (s t s' : State) (related : rel s t)
    (ran : run n s = some s') (before : NoStopBefore stop n s) :
    ∃ m t', run m t = some t' ∧ rel s' t' ∧ (m = 0 → n+rank s' ≤ rank s) := by
  induction n generalizing s t with
  | zero =>
    have eq : s = s' := Option.some.inj ran
    exact ⟨0,t,rfl,eq ▸ related,by intro _; subst s'; omega⟩
  | succ n ih =>
    cases hs : Showcase.FragmentV1.FragmentV1Machine.step s with
    | none => simp [run, hs] at ran
    | some u =>
      have notStop := before 0 (by omega) s rfl
      obtain ⟨k,v,hv,hr,progress⟩ := sim.step s t u related notStop hs
      have tail : run n u = some s' := by simpa [run,hs] using ran
      have tailBefore : NoStopBefore stop n u := by
        intro j hj w hw
        apply before (j+1) (by omega) w
        simpa [run,hs] using hw
      obtain ⟨m,t',ht',related',bound⟩ := ih u v hr tail tailBefore
      refine ⟨k+m,t',?_,related',?_⟩
      · rw [Simulation.run_add,hv]
        exact ht'
      · intro zero
        have hk : k = 0 := by omega
        have hm : m = 0 := by omega
        have decrease := progress hk
        have rest := bound hm
        omega

theorem positive_after_rank {stop : State → Prop} {rel : State → State → Prop} {rank : State → Nat}
    (sim : Until stop rel rank) (n : Nat) (s t s' : State) (related : rel s t)
    (ran : run n s = some s') (before : NoStopBefore stop n s) (longer : rank s < n) :
    ∃ m t', 0 < m ∧ run m t = some t' ∧ rel s' t' := by
  obtain ⟨m,t',run,rel,bound⟩ := simulate_until sim n s t s' related ran before
  refine ⟨m,t',?_,run,rel⟩
  by_cases zero : m = 0
  · have := bound zero
    omega
  · omega

theorem before_external_return (words : List (BitVec 32)) (fuel : Nat) (initial : State)
    (monitor : ExternalReturnOnlyAtCompletion words fuel initial) :
    NoStopBefore (fun s => ¬ InsideImage words initial.entry.input.imageBase s.machine.pc) fuel initial := by
  intro k hk s ran outside
  have projected := congrArg (Option.map State.machine) ran
  have raw : Arm64.run k initial.machine = some s.machine :=
    (run_projection k initial).symm.trans projected
  exact outside ((monitor k (by omega) s.machine raw).1 hk)

structure Certificate where
  /-- For each deleted terminator, the old target's block index. -/
  next : Array Nat
  rank : Array Nat
  deriving Repr, Inhabited

def checkBlock (old : Array (BitVec 32)) (c : Layout.Certificate) (proof : Certificate) (i : Nat) : Bool :=
  match c.blocks[i]? with
  | none => false
  | some b => if decide (b.edit = .deleteJump) then
      match old[b.oldStart+b.words-1]?.bind decode, proof.next[i]?, proof.rank[i]? with
      | some (.branch false off), some j, some rank =>
        match c.blocks[j]?, proof.rank[j]? with
        | some targetBlock, some nextRank =>
          target (4*(b.oldStart+b.words-1)) off == 4*targetBlock.oldStart && nextRank < rank
        | _, _ => false
      | _, _, _ => false
    else true

def check (old : Array (BitVec 32)) (c : Layout.Certificate) (proof : Certificate) : Bool :=
  proof.next.size == c.blocks.size && proof.rank.size == c.blocks.size &&
    (List.range c.blocks.size).all (checkBlock old c proof)

theorem check_rank (old : Array (BitVec 32)) (c : Layout.Certificate) (proof : Certificate)
    (checked : check old c proof = true) (i : Nat) (inside : i < c.blocks.size) (b : Block)
    (atBlock : c.blocks[i]? = some b) (edit : b.edit = .deleteJump) :
    ∃ off j targetBlock rank nextRank,
      old[b.oldStart+b.words-1]?.bind decode = some (.branch false off) ∧
      proof.next[i]? = some j ∧ c.blocks[j]? = some targetBlock ∧
      proof.rank[i]? = some rank ∧ proof.rank[j]? = some nextRank ∧
      target (4*(b.oldStart+b.words-1)) off = 4*targetBlock.oldStart ∧ nextRank < rank := by
  simp only [check, Bool.and_eq_true] at checked
  have row := List.all_eq_true.mp checked.2 i (List.mem_range.mpr inside)
  simp only [checkBlock, atBlock, edit, decide_true, ite_true] at row
  split at row <;> try { simp only [Bool.false_eq_true] at row }
  split at row <;> simp only [Bool.false_eq_true, Bool.and_eq_true, beq_iff_eq, decide_eq_true_eq] at row
  exact ⟨_,_,_,_,_,by assumption,by assumption,by assumption,by assumption,by assumption,row⟩

end Layout.Progress
