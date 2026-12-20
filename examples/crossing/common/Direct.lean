-- @ref LLP 0049.017.014#chunk-contracts
import Cycle

namespace Direct
open Route Pause Cycle

variable {σ α : Type}

-- Body cost belongs to the provider. One caller tick dispatches it.
-- A provider can execute an entire image, including nested calls.
abbrev Body (σ : Type) := State → σ → Option (State × Word × σ)
abbrev Table (σ : Type) := Int → Option (Body σ)

def hook (lookup : Table σ) (target : Int) (link : Word) (s : State) (l : σ) := do
  let provider ← lookup target
  let (t,dst,m) ← provider (s.set 30 link) l
  guard (dst == link)
  return (t,m)

def install (p : Policy σ α) (lookup : Table σ) : Policy σ α := {p with call := hook lookup}

structure Site (c : Code) (p : Policy σ α) (pc dest : Nat) : Prop where
  fits : pc+4 < 2^64
  openPC : p.exits.contains pc = false
  fetch : (c.lookup pc).bind (p.fetch pc) = some (.call dest)

def link (pc : Nat) := BitVec.ofNat 64 (pc+4)

variable {c : Code} {p : Policy σ α} {pc dest : Nat} {lookup : Table σ}
  {body : Body σ} {s t : State} {l m : σ}

-- Necessary as well as sufficient. A wrong return address, unknown
-- destination or refused call cannot produce a resumed state.
theorem reply :
    hook lookup dest (link pc) s l = some (t,m) ↔
      ∃ f, lookup dest = some f ∧ f (s.set 30 (link pc)) l = some (t,link pc,m) := by
  unfold hook
  cases h : lookup dest with
  | none => simp
  | some f =>
    cases computed : f (s.set 30 (link pc)) l with
    | none => simp [computed]
    | some result =>
      obtain ⟨u,d,v⟩ := result
      by_cases eq : d = link pc <;> simp [computed,eq,guard]
      intro e;cases e

theorem invoke (site : Site c p pc dest) (atTarget : lookup dest = some body)
    (ran : body (s.set 30 (link pc)) l = some (t,link pc,m)) :
    Edge c (install p lookup) ⟨pc,s,l⟩ ⟨pc+4,t,m⟩ 1 := by
  have ok : hook lookup dest (link pc) s l = some (t,m) := reply.mpr ⟨body,atTarget,ran⟩
  refine ⟨by decide,?_⟩
  intro n
  simp only [Point.run,execute,install,Int.natCast_nonneg,Int.not_lt.mpr,
    Int.toNat_natCast,site.openPC,Bool.false_and,Bool.false_eq_true,ite_false,site.fetch]
  change ((hook lookup dest (link pc) s l).bind fun z =>
    execute c (install p lookup) n (↑(pc+4)) z.1 z.2) = _
  rw [ok];rfl

end Direct
