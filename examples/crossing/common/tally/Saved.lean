-- @ref LLP 0049.017.014#carrying-a-vector-result
import Producer

namespace Saved
open Route Lap Envelope Lanes

-- Preserve the caller's saved inputs and return address, plus x3,
-- the private output slot. Stack validity is a separate premise.
def Keep (i : Nat) := (i = 3 ∨ 18 ≤ i) ∧ i < 32
theorem unchanged {i j : Nat} (r : Regs) (v : Word) (h : i ≠ j) :
    change r j v i = r i := by simp [change,h]

theorem regs {r t : Regs} {a b : Word} {l h : Log} (eq :
    some (Outcome.done r a l) = some (.done t b h)) : r = t := (Outcome.done.inj (Option.some.inj eq)).1

theorem shortStep {p : Short.Plan} {m r t pc}
    (rules : Short.Equations p)
    (edge : p.body r m = Search.edge pc t (Short.log r m))
    {i} (keep : Keep i) : t i = r i := by
  rw [rules.step] at edge
  unfold Keep at keep
  split at edge
  · split at edge <;> rw [←regs edge] <;> unfold Short.advanced Short.loaded <;>
      repeat rw [unchanged _ _ (by omega)]
  · rw [←regs edge]
    unfold Short.loaded
    repeat rw [unchanged _ _ (by omega)]

theorem small {p m r t pc} (rules : Short.Equations p)
    (trace : Short.Trace p m r t pc) {i} (keep : Keep i) : t i = r i := by
  rcases trace with ⟨_,rfl,_⟩|⟨_,path⟩
  · rfl
  suffices ∀ {a b c}, Short.Path p m (r 0) (low (r 2)) a b c → b i = a i by
    rw [this path]
    unfold Short.initial Keep at *
    repeat rw [unchanged _ _ (by omega)]
  intro a b c z
  induction z with
  | last _ step => exact shortStep rules step keep
  | next _ step _ ih => exact ih.trans (shortStep rules step keep)

theorem suffixStep {p : Remainder.Plan} {m r t pc}
    (rules : Remainder.Equations p)
    (edge : p.body r m = some (.done t (BitVec.ofNat 64 pc) (Remainder.seen r m)))
    {i} (keep : Keep i) : t i = r i := by
  rw [rules.step,Remainder.lap] at edge
  unfold Keep at keep
  split at edge
  · split at edge <;> rw [←regs edge] <;> unfold Remainder.after <;>
      repeat rw [unchanged _ _ (by omega)]
  · rw [←regs edge]
    exact unchanged _ _ (by omega)

theorem suffix {p m r t pc} (rules : Remainder.Equations p)
    (trace : Remainder.Trace p m r t pc) {i} (keep : Keep i) : t i = r i := by
  rcases trace with ⟨_,rfl,_⟩|⟨_,path⟩
  · rfl
  suffices ∀ {a b c}, Remainder.Path p m a b c → b i = a i by
    rw [this path]
    unfold Remainder.init
    unfold Keep at keep
    repeat rw [unchanged _ _ (by omega)]
  intro a b c z
  induction z with
  | stop _ step => exact suffixStep rules step keep
  | next _ step _ ih => exact ih.trans (suffixStep rules step keep)

theorem block {p m v r t pc} (rules : Batch.Equations p)
    (vis : Batch.Visit p m v r t pc) {i} (keep : Keep i) : t i = r i := by
  obtain ⟨f,_,_,_,regs,_,_,done⟩ := vis.vectorOK
  change p.check (reduced (Batch.prepared r) f m v) m = _ at done
  rw [rules.compare,choose] at done
  rw [←Saved.regs done]
  unfold merged
  have le := keep.2
  unfold Keep at keep
  rw [unchanged _ _ (by omega),unchanged _ _ (by omega)]
  have out : i ∉ writes f := by rw [regs]; simp; omega
  unfold reduced
  rw [retained le out]
  unfold Batch.prepared
  repeat rw [unchanged _ _ (by omega)]

theorem back {i} (keep : Keep i) (r : Regs) : Batch.advance r i = r i := by
  unfold Keep at keep
  unfold Batch.advance
  repeat rw [unchanged _ _ (by omega)]

theorem path {p m v n r j t pc} (rules : Batch.Equations p)
    (h : Batch.Path p m v n r j t pc) {i} (keep : Keep i) : t i = r i := by
  induction h with
  | retry visit => exact block rules visit keep
  | last visit _ => exact (back keep _).trans (block rules visit keep)
  | next visit _ _ ih => exact ih.trans ((back keep _).trans (block rules visit keep))

end Saved

namespace Saved
open Route Lap Envelope Lanes

theorem scan {p m base width r t} (rules : Search.Equations p)
    (h : Search.Hits p m base width r t) {i} (keep : Keep i) : t i = r i := by
  have step {a b pc} (edge : p.step a m = Search.edge pc b (Search.log a m)) : b i = a i := by
    rw [rules.loop] at edge
    unfold Keep at keep
    split at edge
    · split at edge <;> rw [←regs edge] <;> unfold Search.shift Search.load <;>
        repeat rw [unchanged _ _ (by omega)]
    · rw [←regs edge]
      exact unchanged _ _ (by omega)
  induction h with
  | last _ e => exact step e
  | next _ e _ ih => exact ih.trans (step e)

theorem wide {p m v r t pc} (rules : Producer.Rules p)
    (h : Producer.Wide p m v r t pc) {i} (keep : Keep i) : t i = r i := by
  cases h with
  | reject _ trace _ hit =>
    rw [scan rules.scan hit keep,unchanged _ _ (by unfold Keep at keep; omega),
        path rules.group trace keep]
    unfold Keep at keep
    unfold Batch.initial
    repeat rw [unchanged _ _ (by omega)]
  | suffix _ trace tail =>
    rw [Saved.suffix rules.suffix tail keep,path rules.group trace keep]
    unfold Keep at keep
    unfold Batch.initial
    repeat rw [unchanged _ _ (by omega)]

theorem accepted {p m v r t} (check : Producer.Checked p)
    (ok : Producer.Accepted p r m v t) {i} (keep : Keep i) : t i = r i := by
  have slot := keep
  unfold Keep at slot
  rcases ok with ⟨_,⟨_,trace⟩,_⟩|⟨_,⟨_,_,h⟩,_⟩
  · rw [small check.short trace keep]
    unfold Producer.split
    exact unchanged _ _ (by omega)
  · rcases h with ⟨_,path⟩|⟨_,tail⟩
    · rw [wide check.block path keep]
      unfold Producer.pair Producer.first Producer.split
      repeat rw [unchanged _ _ (by omega)]
    · rw [suffix check.block.suffix tail keep]
      unfold Producer.seed Producer.pair Producer.first Producer.split
      repeat rw [unchanged _ _ (by omega)]
end Saved

namespace Saved
open Route Lap Envelope Lanes
theorem leading {p r m t pc log} (check : Producer.Checked p)
    (step : p.probe r m = Search.edge pc t log)
    {i} (keep : Keep i) : t i = r i := by
  rw [check.leading,Producer.precheck] at step
  unfold Keep at keep
  split at step
  · split at step
    · split at step
      · rw [←regs step]
        unfold Producer.seed Producer.pair Producer.first
        repeat rw [unchanged _ _ (by omega)]
      · rw [←regs step]
        unfold Producer.pair Producer.first
        repeat rw [unchanged _ _ (by omega)]
    · rw [←regs step]
      unfold Producer.pair Producer.first
      repeat rw [unchanged _ _ (by omega)]
  · rw [←regs step]
    exact unchanged _ _ (by omega)

theorem rejected {p m v r t kind} (check : Producer.Checked p)
    (h : Producer.Rejected p r m v t kind) {i} (keep : Keep i) : t i = r i := by
  have atEntry : Producer.split r i = r i := unchanged _ _ (by unfold Keep at keep; omega)
  refine Eq.trans ?_ atEntry
  cases kind with
  | short => exact small check.short h.2 keep
  | zero => exact leading check h.2 keep
  | one => exact leading check h.2 keep
  | suffix =>
    rcases h.2 with ⟨lead,tail⟩|⟨lead,trail⟩
    · exact (suffix check.block.suffix tail keep).trans (leading check lead keep)
    · exact (wide check.block trail keep).trans (leading check lead keep)
  | replay => exact (wide check.block h.2.2 keep).trans (leading check h.2.1 keep)
end Saved
