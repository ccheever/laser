-- @ref LLP 0049.017.014#carrying-a-local-step
import Residual

namespace LocalStep
open Route Lap Rows Groups Choice

theorem later {a : Image} {step setup s r m t final}
    (first : Replay setup) (repeats : Replay step)
    (rule : Tail.Rule step (a.pc 91)) (path : Flow.Exit a setup step r m t final)
    (off : Away s r) : Flow.Exit a setup step r (s.apply m) t (s.apply final) := by
  obtain ⟨run,actual⟩ := path
  have sep : BitVec.ofNat 64 (a.pc 100) ≠ BitVec.ofNat 64 (a.pc 91) := by
    rw [show a.pc 100 = a.pc 91+36 by simp [Image.pc,Nat.add_assoc]]
    exact distinct _
  unfold Flow.Exit Scatter.AtExit
  unfold Scatter.AtExit at run
  have pc : a.pc 100 = a.pc 91 + 36 := by simp [Image.pc,Nat.add_assoc]
  dsimp only at run ⊢
  split at run
  next even =>
    rw [ite_eq_left even]
    obtain ⟨edge,rfl⟩ := run
    rw [←pc] at edge ⊢
    have lifted := first edge s (by intro _ h;cases h)
    refine ⟨⟨lifted,rfl⟩,.inl ⟨lifted,?_⟩⟩
    rcases actual with left|⟨other,_⟩
    · exact left.2
    rw [edge] at other
    exact False.elim (sep (Outcome.done.inj (Option.some.inj other)).2.1)
  next odd =>
    rw [ite_eq_right odd]
    obtain ⟨edge,path⟩ := run
    have ready : Away s (Tail.seed r) := ⟨off.keys,off.bins⟩
    obtain ⟨move,carry⟩ := residual repeats rule path ready
    have lifted := first edge s (by intro _ h;cases h)
    refine ⟨⟨lifted,move⟩,.inr ⟨lifted,?_⟩⟩
    rcases actual with ⟨other,_⟩|right
    · rw [edge] at other
      exact False.elim (sep (Outcome.done.inj (Option.some.inj other)).2.1.symm)
    exact carry _ right.2

theorem dispatchStep (a : Image) : Replay (dispatch a) := block _ _ _ _

theorem total {p : Mapped.Images} (bound : Mapped.Bound p)
    {s r m t final pc} (off : Away s r)
    (path : Flow.Path p.updater (Mapped.program p).setup (Mapped.program p).tail r m t final pc) :
    Flow.Path p.updater (Mapped.program p).setup (Mapped.program p).tail
      r (s.apply m) t (s.apply final) pc := by
  have casesOK : Choice.Checked p.updater := bound.run.steps.cases
  have tail := bound.run.steps.tail
  cases path with
  | empty edge =>
    exact .empty (dispatchStep _ edge s (by intro _ h;cases h))
  | small edge endAt =>
    exact .small (dispatchStep _ edge s (by intro _ h;cases h))
      (later (setupReplay p) (tailReplay p) tail endAt off)
  | uniform edge inside one =>
    have h := off.bins _ inside
    have same := unchanged h m
    have store : s.apply (output r m) = output r (s.apply m) := by
      simp only [output,Choice.sum,same,distribute h]
    have finish : done (Choice.compare r) m = done (Choice.compare r) (s.apply m) := by
      have e : s.apply m (Choice.address (Choice.compare r)) = m (Choice.address (Choice.compare r)) := same
      simp only [Choice.done,Choice.sum,e]
    rw [store,finish]
    exact .uniform (dispatchStep _ edge s (by intro _ h;cases h)) inside (casesOK.uniform _ _)
  | @many start out mid t final edge sequence finish =>
    have first : Segment.Live r start := by
      have h := casesOK.choose r m
      rw [edge] at h
      simp only [decision,ordinary] at h
      (repeat' split at h) <;>
        (rw [(Outcome.done.inj (Option.some.inj h)).1]
         first | exact fun _ _ => rfl | exact fun i hi => Choice.kept r i (by omega))
    have startOK := off.move first
    have live : Segment.Live start out := by
      obtain ⟨_,run⟩ := sequence
      have mark {i r m u f} (steps : Groups.Path p.updater i r m u f) : Segment.Live r u := by
        induction steps with
        | done _ part _ =>
          intro d h
          have preserved := (seq (rows bound.run.steps.groups.rows) part).2.1 d h
          simp [advance,change,show d ≠ 8 by omega,show d ≠ 9 by omega,show d ≠ 10 by omega,preserved]
        | next _ part _ _ ih =>
          intro d h
          have preserved := (seq (rows bound.run.steps.groups.rows) part).2.1 d h
          rw [ih d h]
          simp [advance,change,show d ≠ 8 by omega,show d ≠ 9 by omega,show d ≠ 10 by omega,preserved]
      intro d h
      rw [mark run d h]
      simp [init,change,show d ≠ 8 by omega,show d ≠ 9 by omega,show d ≠ 10 by omega]
    exact .many (dispatchStep _ edge s (by intro _ h;cases h))
      (grouped bound.run.steps.groups.rows sequence startOK)
      (later (setupReplay p) (tailReplay p) tail finish (startOK.move live))

end LocalStep
