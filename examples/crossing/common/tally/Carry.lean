-- @ref LLP 0049.017.014#carrying-a-local-step
import Layers

namespace LocalStep
open Route Lap Rows Groups Segment

-- A plan may use any instruction sequences provided they retain the
-- two views. No requirement on how addresses or counts are computed.
structure Framed (p : Plan) : Prop where
  execute : ∀ j, j < p.width → Replay (p.step j)
  stable : ∀ {j r m t pc l}, j < p.width →
    p.step j r m = some (Lap.Outcome.done t pc l) → Live r t

theorem rows {a} (proof : Rows.Checked a) : Framed (cells a) := by
  refine ⟨fun j _ => block _ _ _ _,?_⟩
  intro j r m t pc l lt edge
  have h : (cells a).step j r m = raw a j r m := proof ⟨j,lt⟩ r m
  rw [h] at edge
  rw [←(Lap.Outcome.done.inj (Option.some.inj edge)).1]
  intro i small
  simp [change,show i ≠ 11 by omega,show i ≠ 12 by omega]

theorem seq {p : Plan} (safe : Framed p) {off j r m out final}
    (path : Segment.Path p off j r m out final) :
    j ≤ p.width ∧ Live r out ∧ ∀ s, Away s r →
      Segment.Path p off j r (s.apply m) out (s.apply final) := by
  induction path with
  | done => exact ⟨Nat.le_refl _,fun _ _ => rfl,fun _ _ => .done⟩
  | @next j r m t out final key bin edge _ ih =>
    have lt : j < p.width := ih.1
    have live := safe.stable lt edge
    refine ⟨Nat.le_of_lt lt,fun d h => (ih.2.1 d h).trans (live d h),?_⟩
    intro s apart
    have readOK := apart.keys _ key
    have writeOK := apart.bins _ bin
    unfold Scatter.projectTargets at writeOK
    have tx := transaction readOK writeOK
    have step := safe.execute j lt edge s tx.1
    have eq : s.push (event r m (off+j)) = event r (s.apply m) (off+j) := tx.2
    change _ = some (Lap.Outcome.done t _ (s.push (event r m (off+j)))) at step
    rw [eq] at step
    refine .next key ?_ step ?_
    · unfold Envelope.addr at readOK
      rw [Scatter.projectTargets,unchanged readOK];exact bin
    rw [←eq]
    exact ih.2.2 s (apart.move live)

theorem groups {a : Image} (proof : Rows.Checked a) {s i r m out final}
    (path : Groups.Path a i r m out final) (off : Away s r) :
    Groups.Path a i r (s.apply m) out (s.apply final) := by
  induction path with
  | done guard segment back =>
    exact .done (block _ _ _ _ guard s (by intro _ h;cases h))
      ((seq (rows proof) segment).2.2 _ off) (block _ _ _ _ back s (by intro _ h;cases h))
  | next guard segment back _ ih =>
    obtain ⟨_,live,placed⟩ := seq (rows proof) segment
    exact .next (block _ _ _ _ guard s (by intro _ h;cases h))
      (placed _ off) (block _ _ _ _ back s (by intro _ h;cases h))
      (ih ((off.move live).move (by intro d h; simp [advance,change,show d ≠ 8 by omega,
        show d ≠ 9 by omega,show d ≠ 10 by omega])))

theorem grouped {a : Image} (proof : Rows.Checked a) {s r m out final}
    (path : Through a r m out final) (off : Away s r) :
    Through a r (s.apply m) out (s.apply final) := by
  refine ⟨block _ _ _ _ path.1 s (by intro _ h;cases h),groups proof path.2 ?_⟩
  apply off.move
  intro d h
  simp [init,change,show d ≠ 8 by omega,show d ≠ 9 by omega,show d ≠ 10 by omega]

end LocalStep
