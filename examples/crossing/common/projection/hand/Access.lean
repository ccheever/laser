-- @ref LLP 0049.017.014#chunk-contracts
import Binding

namespace Access
open Route Binding Lap Handoff Rows Walking
set_option maxRecDepth 16000
set_option maxHeartbeats 1800000

-- Check only the extension of a caller's history. Each read must
-- observe the value of the latest write within the private grant.
def latest (p : Word) : List Handoff.Op → Option Word
  | [] => none
  | .read .. :: tail => latest p tail
  | .write q v :: tail => if p = q then some v else latest p tail

def localCell (sp p : Word) (bytes : Nat) :=
  (p-sp).toNat % 4 = 0 ∧ (p-sp).toNat+4 ≤ bytes

def permits (sp : Word) (bytes : Nat) : List Handoff.Op → Prop
  | [] => True
  | .write p _ :: tail => localCell sp p bytes ∧ permits sp bytes tail
  | .read p v :: tail =>
    localCell sp p bytes ∧ latest p tail = some v ∧ permits sp bytes tail

def owned (sp : Word) (bytes : Nat) (prior after : List Handoff.Op) :=
  ∃ recent, after = recent ++ prior ∧ permits sp bytes recent

theorem difference (p off : Word) : p + off - p = off := by
  rw [BitVec.add_comm,BitVec.add_sub_cancel]

def discipline (l : Layout) :=
  ∀ r v, let sp := bottom r
    let w := readPair (finish l sp (passed r l v)) (sp+40)
    owned sp 48 v.events w.events

def fits (sp : Word) := sp.toNat % 16 = 0 ∧ sp.toNat + 48 < 2^64

def address : Handoff.Op → Word
  | .read a _ | .write a _ => a

def limited (sp : Word) (bytes : Nat) (prior after : List Handoff.Op) :=
  ∃ recent, after = recent ++ prior ∧ permits sp bytes recent ∧
    ∀ op ∈ recent, let a := (address op).toNat
      a % 4 = 0 ∧ sp.toNat ≤ a ∧ a+4 ≤ sp.toNat + bytes

theorem legal {sp prior after} (fit : fits sp) (ok : owned sp 48 prior after) :
    limited sp 48 prior after := by
  obtain ⟨recent,eq,allowed⟩ := ok
  refine ⟨_,eq,allowed,?_⟩
  clear eq
  intro op mem
  have cell : localCell sp (address op) 48 := by
    induction recent with
    | nil => contradiction
    | cons e tail ih =>
      have tailOk : localCell sp (address e) 48 ∧ permits sp 48 tail := by
        cases e with
        | write => exact allowed
        | read => exact ⟨allowed.1,allowed.2.2⟩
      rcases List.mem_cons.mp mem with rfl | rest
      · exact tailOk.1
      exact ih tailOk.2 rest
  rcases fit with ⟨aligned,bound⟩
  rcases cell with ⟨align,size⟩
  have eq : (address op).toNat = (address op-sp).toNat+sp.toNat := by
    have a := BitVec.toNat_add (address op-sp) sp
    rw [BitVec.sub_add_cancel,Nat.mod_eq_of_lt (by omega)] at a
    exact a
  dsimp only
  omega

def Checked (a : Image) (b : Sites) (pc : Nat) :=
  ∀ s v n k, fits (bottom s.r) →
    ∃ t log, execute (code a)
      (Pause.before (Direct.install policy (services a b n k)) [pc+4]) 2 pc s v =
      some ⟨pc+4,t,log⟩ ∧ limited (bottom s.r) 48 v.events log.events ∧
      (t.r 0).toNat = answer s.r ∧ t.r 3 = low (s.r 3) ∧
      t.r 31 = s.r 31 ∧ t.r 30 = Direct.link pc ∧ keeps s.r t.r

theorem use {a b pc l} (caller : Client a b l pc) (rights : discipline l) :
    Checked a b pc := by
  intro s v n k fit
  obtain ⟨t,_,hit,result⟩ := caller s v n k
  exact ⟨t,_,hit,legal fit (rights (s.set 30 (Direct.link pc)).r v),result⟩

end Access
