-- @ref LLP 0049.017.014#carrying-a-local-step
import Carry

namespace LocalStep
open Route Lap Rows Groups

theorem tailTraced (pc : Nat) : Traced (tailPolicy pc) := by
  refine ⟨fun _ _ => rfl,?_,fun _ _ _ _ => refused,
    fun _ _ _ _ => rfl,fun _ _ => rfl,fun _ _ _ => rfl,fun _ _ => rfl,fun _ _ => rfl,fun _ _ _ => rfl,
    fun _ _ _ => rfl⟩
  intro s l r act
  cases act <;> first | exact completing | exact refused

theorem tailReplay (p : Mapped.Images) : Replay (Mapped.program p).tail := by
  intro r m y run s free
  let a := p.updater
  exact (carry (tailTraced (a.pc 91)) (a.code 91 9) s 10 (a.pc 91) {r := r} ⟨m,[]⟩ y run free).2

theorem setupReplay (p : Mapped.Images) : Replay (Mapped.program p).setup := by
  intro r m y run s free
  let a := p.updater
  have traced : Traced {tailPolicy (a.pc 91) with canStop := fun _ => true} :=
    {tailTraced (a.pc 91) with stop := fun _ _ => rfl}
  exact (carry traced (a.code 87 4) s 5 (a.pc 87) {r := r} ⟨m,[]⟩ y run free).2

theorem permission {s r m} (off : Away s r) (ok : Rights r m) :
    Rights r (s.apply m) := by
  refine ⟨ok.keys,ok.bins,ok.split,?_⟩
  intro i lt
  rw [unchanged (off.keys _ (offset ok.keys lt))]
  exact ok.valid i lt

theorem transfer {s r m t dest pc step} (repeats : Replay step)
    (rule : Tail.Rule step pc) (off : Away s r) (ok : Rights (project r) m)
    (idx : low (r 9) = r 9) (more : r 9 < low (r 1))
    (edge : step r m = some (.done t dest (effect (project r) m))) :
    Rights (project r) (s.apply m) ∧ Away s t ∧
    step r (s.apply m) = some (.done t dest (effect (project r) (s.apply m))) ∧
    s.push (effect (project r) m) = effect (project r) (s.apply m) := by
  have proj : Away s (project r) := ⟨off.keys,off.bins⟩
  have lt : low (project r 10) < low (project r 1) := by
    change low (r 9) < low (r 1)
    rwa [idx]
  obtain ⟨a,b,_⟩ := preserve ok lt
  have tx := transaction (proj.keys _ a) (proj.bins _ b)
  have next := repeats edge s tx.1
  have eq : s.push (effect (project r) m) = effect (project r) (s.apply m) := tx.2
  change _ = some (Outcome.done t dest (s.push (effect (project r) m))) at next
  rw [eq] at next
  refine ⟨permission proj ok,off.move ?_,next,eq⟩
  rw [rule _ _ ok idx more] at edge
  rw [←(Outcome.done.inj (Option.some.inj edge)).1]
  intro d h
  simp [change,show d ≠ 9 by omega,show d ≠ 10 by omega,show d ≠ 11 by omega]

theorem distinct (pc : Nat) : BitVec.ofNat 64 (pc+36) ≠ BitVec.ofNat 64 pc := by
  intro eq
  have h := congrArg (fun x => x - BitVec.ofNat 64 pc) eq
  simp [BitVec.ofNat_add,BitVec.add_comm (BitVec.ofNat 64 pc),BitVec.add_sub_cancel] at h

theorem residual {step pc s r m n final} (repeats : Replay step)
    (rule : Tail.Rule step pc) (path : Tail.Run pc step r m n final) (off : Away s r) :
    Tail.Run pc step r (s.apply m) n (s.apply final) ∧
    ∀ t, Flow.Ends pc step r m t final → Flow.Ends pc step r (s.apply m) t (s.apply final) := by
  induction path with
  | @last r m t ok idx more edge count endAt =>
    obtain ⟨fresh,_,next,eq⟩ := transfer repeats rule off ok idx more edge
    have mem := congrArg Log.mem eq
    dsimp only [Layer.push] at mem
    refine ⟨mem.symm ▸ Tail.Run.last fresh idx more next count endAt,?_⟩
    intro u finish
    cases finish with
    | last actual =>
      rw [edge] at actual
      rw [←(Outcome.done.inj (Option.some.inj actual)).1,mem]
      exact .last next
    | next actual _ =>
      rw [edge] at actual
      exact False.elim (distinct pc (Outcome.done.inj (Option.some.inj actual)).2.1)
  | @next r m t n final ok idx more edge count _ ih =>
    obtain ⟨fresh,again,next,eq⟩ := transfer repeats rule off ok idx more edge
    obtain ⟨cont,finish⟩ := ih again
    have mem := congrArg Log.mem eq
    dsimp only [Layer.push] at mem
    rw [mem] at cont finish
    refine ⟨.next fresh idx more next count cont,?_⟩
    intro u done
    cases done with
    | last actual =>
      rw [edge] at actual
      exact False.elim (distinct pc (Outcome.done.inj (Option.some.inj actual)).2.1.symm)
    | next actual tail =>
      rw [edge] at actual
      rw [←(Outcome.done.inj (Option.some.inj actual)).1] at tail
      exact .next next (finish _ tail)

end LocalStep
