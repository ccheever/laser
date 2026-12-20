-- @ref LLP 0049.017.014#one-memory-at-validation
import Shared

namespace Peer
open Route Lap Rows

-- The original tracing policy uses a common observer for an arrival
-- and a byte request. Require an unambiguous arrival on both cuts.
def strict (a : Image) (first : Bool) : Policy Log Outcome :=
  {tracing (a.pc 1) first with
    obs := fun t l act => match act with
      | .exit _ => some (.next t.r l)
      | .read _ _ => none}

def start (a : Image) (r : Regs) (m : Memory) :=
  execute (a.code 0 11) (strict a true) 2 a.base {r := r} ⟨m,[]⟩

def step (a : Image) : Step := fun r m =>
  execute (a.code 0 11) (strict a false) 12 (a.pc 1) {r := r} ⟨m,[]⟩

def Checked (p : Mapped.Images) :=
  ∀ r m, start p.peer r m = some (.next (change r 10 0) ⟨m,[]⟩) ∧
    step p.peer r m = (Mapped.program p).other r m

def Run (a : Image) (o : Regs) (m final : Memory) :=
  let s := change o 10 0
  start a o m = some (.next s ⟨m,[]⟩) ∧
  Completed (step a) s m (low (o 1)).toNat final ∧
  ∃ t, Returns (step a) s m final t ∧ Preserves s t

-- Supply a concrete calling state even if the client has never
-- constructed one. The caller can choose its own return address.
def withLink (q : Regs) (link : Word) := change q 30 link

theorem witness (q : Regs) (link : Word) : Scatter.Arguments q (withLink q link) :=
  ⟨rfl,rfl,rfl,rfl⟩

def Compared (a : Image) (q : Regs) (m final : Memory) :=
  (∀ o, Scatter.Arguments q o → Run a o m final) ∧
  ∀ link, Run a (withLink q link) m final

theorem compare {p q m final} (ok : Checked p)
    (other : Chain.Matches (Mapped.program p).other q m final) : Compared p.peer q m final := by
  have eq : step p.peer = (Mapped.program p).other := funext fun o => funext fun s => (ok o s).2
  have every : ∀ o, Scatter.Arguments q o → Run p.peer o m final := by
    intro o args
    unfold Run
    rw [eq,args.size]
    exact ⟨(ok o m).1,other o args⟩
  exact ⟨every,fun link => every _ (witness q link)⟩

end Peer
