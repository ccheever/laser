-- @ref LLP 0049.017.010.003#moving-machine-control-flow
import Relayout
open ArmBlock ArmBlock.ByteAccess Laser.Edit Laser.Edit.K.Product
namespace PCs.Machine
set_option maxHeartbeats 1200000
set_option maxRecDepth 4096

def within (d : View) (events : List Event) :=
  ∀ i x, Event.wrote i x ∈ events → d.base ≤ i ∧ i < d.base+d.len

theorem boundedLog {span b c d p n h es r}
    (scan : ScanWith span b c d p n h es r) (cap : n ≤ d.len) (past : within d es) :
    within d r.events := by
  induction scan with
  | done | failed => exact past
  | emit _ _ good _ ih =>
    have small := (room good cap).2.2
    apply ih small
    intro i x mem
    rcases List.mem_cons.mp mem with e | tail
    · cases e
      omega
    exact past _ _ tail

theorem authoredLog {v : Views} {h out} (safe : legal (v 0) (v 1))
    (src : Authored.closed0 (projected h) v h = some out) : within (v 1) out.events := by
  by_cases size : (v 2).len = 256
  · obtain ⟨r,scan⟩ := totalWith (table (projected h) (v 2)) (projected h)
      (v 0) (v 1) 0 0 h [] (Nat.zero_le _) (Nat.zero_le _)
    rw [supplied size safe scan] at src
    cases src
    exact boundedLog scan (Nat.zero_le _) (by simp [within])
  · rw [rejected _ _ _ size] at src
    cases src
    simp [within]

def aligned (w : Laser.Portable.Writes) := ∀ p x, (p,x) ∈ w → p%4 = 0

theorem addAligned {p x w} (a : p%4 = 0) (rest : aligned w) : aligned ((p,x)::w) := by
  intro i y mem
  rcases List.mem_cons.mp mem with eq | tail
  · cases eq; exact a
  exact rest _ _ tail

theorem alignedEdits {ws e pc s w k t} (run : ArmBlock.Edit.Runs ws e pc s w k t) :
    aligned w := by
  induction run with
  | same => simp [aligned]
  | plain _ _ _ ih => exact ih
  | storeAt _ _ _ _ a _ _ ih => exact addAligned a ih
  | storePost _ _ a _ _ ih => exact addAligned a ih
  | store _ _ _ a _ _ ih =>
    refine addAligned a (addAligned ?_ (addAligned ?_ (addAligned ?_ (addAligned ?_
      (addAligned ?_ (addAligned ?_ (addAligned ?_ ih)))))))
    all_goals omega
  | storeW _ _ _ a _ _ ih => exact addAligned a (addAligned (by omega) ih)

theorem alignedRun {ws allow e pc s w x t} (run : Run ws allow e pc s w x t) :
    aligned w := by
  induction run with
  | finish => simp [aligned]
  | read _ _ _ _ _ _ _ ih => exact ih
  | block before _ ih =>
    intro p x mem
    exact (List.mem_append.mp mem).elim (alignedEdits before p x) (ih p x)


-- Image positions are byte addresses. A word belongs to scratch only
-- if all four bytes fit there. Check this for every edit, even a store
-- of the existing value. The final output occupies its own eight bytes.
def Fits (ws : Words) (origin : Nat) :=
  0 < ws.length ∧ origin%32 = 0 ∧ origin + 4*ws.length ≤ 2^64

def Apart (ws : Words) (d : View) (e : Env) :=
  separate ⟨e.origin,4*ws.length⟩ d ∧
  (e.origin + 4*ws.length ≤ e.output ∨ e.output+8 ≤ e.origin)

def SafeWrites (ws : Words) (e : Env) (d : View) (w : Laser.Portable.Writes) :=
  (e.origin + 4*ws.length ≤ e.output ∨ e.output+8 ≤ e.origin) ∧
    ∀ p x, (p,x) ∈ w →
      (4*d.base ≤ p ∧ p+4 ≤ 4*(d.base+d.len)) ∧
      (p+4 ≤ e.origin ∨ e.origin + 4*ws.length ≤ p)

-- Applies to both halves of Certificate. Each supplies the authored
-- equation, execution and log for the same caller views.
def Protects (ws : Words) :=
  ∀ (v : Views) (e : Env) (s u : State) (h : Heap) (x : Nat) (heap : Heap)
      (events : List Event) (w : Laser.Portable.Writes),
    Fits ws e.origin → Apart ws (v 1) e → Ranges (v 0) (v 1) (v 2) e →
    Authored.closed0 (projected h) v h = some ⟨[x],heap,events⟩ →
    Run ws (permits (v 0) (v 2)) e 0 s w x u → events = w.reverse.map event →
    SafeWrites ws e (v 1) w

theorem protects (ws : Words) : Protects ws := by
  intro v e s u h x heap events w fits apart ranges src run log
  refine ⟨apart.2,?_⟩
  intro p value mem
  have a := alignedRun run _ _ mem
  have b : within (v 1) events := authoredLog ranges.code src
  rw [log] at b
  have inside := b (p/4) (Laser.Edit.word value)
    (List.mem_map.mpr ⟨(p,value),List.mem_reverse.mpr mem,rfl⟩)
  have exclusive := apart.1
  simp only [separate] at exclusive
  have live := fits.1
  omega

-- Check the unslid link address as well as the obligation at the
-- actual load address. Buffer liveness and separation remain premises.
def Linked (ws : Words) (address : Nat) :=
  Certificate ws ∧ Fits ws address ∧ Protects ws

theorem place {ws address} (source : Certificate ws) (fit : Fits ws address) :
    Linked ws address := ⟨source,fit,protects ws⟩

#print axioms protects
end PCs.Machine
