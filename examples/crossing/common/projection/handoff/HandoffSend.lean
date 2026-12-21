-- @ref LLP 0049.017.014#chunk-contracts
import HandoffSites
import InPlaceRelay

namespace Handoff
open Arm Arm.Graph Arm.OwnedLink Arm.Observation LaserP.Settlement
open ReaderISA.Sample Receipt
set_option maxHeartbeats 2400000
set_option maxRecDepth 8000

-- One occurrence inside an arbitrary checked module. Charge the worker
-- budget for this function alone. Neither the count nor the pair of
-- candidate arrays is an input to this contract.
structure Batch (q : Plan) where
  keys : Tickets
  prev : Delta.Saved
  candidate : Option ByteArray
  before : List Decode.Input
  rest : List Decode.Input
  decode : Observe.decode (keys 1).input = some (before ++ q.p::rest)
  index : (keys 1).index = before.length
  budget : (keys 1).budget = q.pcs.length*512+1
  checked : (Observe.checker.release (keys 1).input candidate).isSome

variable {q : Plan} {t s : S} {x y : Nat}

def offer (b : Batch q) (t : S) (x y : Nat) : Offer :=
  ⟨1,⟨0,t.r 0⟩,b.candidate,Forward.arrays t x y q.pcs.length⟩

def snap (b : Batch q) (t : S) (x y : Nat) :=
  Owned.proposed initial (reply b.prev b.keys (offer b t x y))

def Sent (b : Batch q) (t : S) (x y : Nat) :=
  let o := offer b t x y
  reply b.prev b.keys o = submitted o true ∧
    Settles b.keys initial o true o.staged

-- Transfer the result of the Rust move into the logical receipt. The
-- receive side is constrained by the same count and the same memory.
theorem send (b : Batch q) (ret : Returned q s t x y) : Sent b t x y := by
  obtain ⟨_,_,_,u,_,_,same,count,_,_,_,pub⟩ := ret
  have h := pub b.keys b.prev initial 1 b.before b.rest b.candidate 0
    (offer b t x y).staged (Owners.safe_empty _) b.decode b.index b.budget
  dsimp only at h
  rw [show put u.r 0 (u.r 19) 0 = t.r 0 from count] at h
  have exactBytes : Forward.arrays ⟨put u.r 0 (u.r 19),u.m⟩ x y q.pcs.length =
      (offer b t x y).staged := by rw [same]; rfl
  rw [exactBytes] at h
  simp only [b.checked, and_self, decide_true] at h
  exact h

-- The host supplies the four predicates. The proof checks the linked
-- branch at this site, including which continuation the verdict selects.
def gateArgs : Leaf.Regs := fun i => if i < 3 then 1 else 0

def Commit :=
  ∀ z : S, (∀ i, i < 4 → u32 (z.r i) = OwnerGate.arg gateArgs i) →
    ∃ u, Reaches Native.program gateSite z (Native.branch 1) u ∧ u32 (u.r 0) = 1 ∧ u.m = z.m

def Granted (b : Batch q) (t : S) (x y : Nat) :=
  let r := reply b.prev b.keys (offer b t x y)
  Commit ∧ OwnerGate.native (Owned.visible initial) r = 1 ∧
    (Owned.execute b.keys (one b.prev (offer b t x y))).storage = issued (snap b t x y) ∧
    Retry b.keys (Owned.finish initial r true 1) (offer b t x y)

theorem grant (b : Batch q) (sent : Sent b t x y) : Granted b t x y := by
  let o := offer b t x y
  let r := submitted o true
  have ok : OwnerGate.Entry (Owned.visible initial) r gateArgs := ⟨rfl,rfl,rfl,rfl⟩
  obtain ⟨out,_,routes,_,_,verdict,yes,_,_,kept⟩ := sent.2 true gateArgs ok
  have code : OwnerGate.arg out 0 = 1 := yes.mpr ⟨rfl,rfl,by exact Nat.zero_lt_one⟩
  have native : OwnerGate.native (Owned.visible initial) (reply b.prev b.keys o) = 1 := by
    rw [OwnerGate.classify,← Receipt.erase,show reply b.prev b.keys o = r from sent.1]
    exact verdict.symm.trans code
  rw [code] at routes
  refine ⟨routes,native,firstPublication b.keys _ _ native,?_⟩
  rw [sent.1,← code]
  exact (kept code).2

def flags (t : S) : S := ⟨fun i => if i < 3 then 1 else 0,t.m⟩

theorem takesBranch (c : Commit) (t : S) :
    ∃ u, Reaches Native.program gateSite (flags t) (Native.branch 1) u ∧
      u32 (u.r 0) = 1 ∧ u.m = t.m := by
  apply c
  intro i _
  simp only [flags,OwnerGate.arg,gateArgs]
  split <;> rfl


-- A zero count with the same candidate and both real arrays must take
-- the refusal arm. Check the actual publication branch for those flags.
def failArgs : Leaf.Regs := fun i => if i = 1 ∨ i = 2 then 1 else 0

theorem zeroCount (b : Batch q) (t : S) (x y : Nat) :
    let o := {offer b t x y with status := ⟨0,0⟩}
    let r := reply b.prev b.keys o
    r.ok = false ∧ release (Receipt.check b.keys) (Owned.visible initial) r = Owned.visible initial ∧
    Native.Routes failArgs 0 := by
  intro o r
  have bad : ¬accepts Observe.checker b.keys o := fun h => (Nat.lt_irrefl 0) h.1.2.1
  have refused := failure b.keys b.prev (Owned.visible initial) o bad
  have no : r.ok = false := Bool.eq_false_iff.mpr (fun h => bad ((fresh _ _ _).mp h))
  have entry : OwnerGate.Entry (Owned.visible initial) r failArgs := by
    exact ⟨by rw [no]; rfl,rfl,rfl,rfl⟩
  refine ⟨no,refused.2,?_⟩
  apply Native.routes entry
  rw [refused.1]
  rfl

#print axioms zeroCount
#print axioms takesBranch
#print axioms send
#print axioms grant
end Handoff
