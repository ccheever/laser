-- @ref LLP 0049.017.014#chunk-contracts
import Attempt

namespace DeliveryLaw
open Arm Arm.Graph Arm.Forward LaserP.Settlement Receipt
set_option maxHeartbeats 1300000

-- On commitment, the exact receipt is stable even across an intervening
-- change of cache. A newer issue can retire it. Replaying the same ticket
-- can never advance the slot again.
def Accepted (keys : Tickets) (prev : Delta.Saved) (slot : Slot) (r : Offer)
    (src : Publication.Pair) :=
  let next := release (Receipt.check keys) slot (reply prev keys r)
  next.current = ⟨r.ticket,slot.current.generation+1,r.status.passes,pack src⟩ ∧
  ∀ later : Delta.Saved,
    judge (Receipt.check keys) next (reply later keys r) = .duplicate ∧
    release (Receipt.check keys) next (reply later keys r) = next ∧
    ∀ (events : List Event) (other : Reply), other.ticket = r.ticket →
      let future := run (Receipt.check keys) next events
      release (Receipt.check keys) future other = future

def Result (keys : Tickets) (prev : Delta.Saved) (slot : Slot) (r : Offer)
    (src : Publication.Pair) :=
  if r.status.exit = 0 ∧ (Observe.checker.release (keys r.ticket).input r.moduleBytes).isSome ∧
      r.ticket = slot.latest ∧ slot.current.ticket < r.ticket then
    Accepted keys prev slot r src
  else release (Receipt.check keys) slot (reply prev keys r) = slot

instance (x : Route.State) : Decidable (Staging.accepts x) := by
  unfold Staging.accepts
  infer_instance

-- One final worker state provides the pass count and BOTH K inputs.
-- The host supplies initialized relocated bytes, the external
-- exit code and the serialized step with its immutable ticket environment.
def Tested (a b : Staging.Image) (x y : Route.State) (v : Octets.View)
    (src old : Publication.Pair) (n : Nat) (keys : Tickets) (prev : Delta.Saved)
    (slot : Slot) (ticket : Nat) (status : Publication.Status) (candidate : Option ByteArray) :=
  let sent := Attempt.proposal a b x y v old n
  let offer := fun p => reply prev keys ⟨ticket,status,candidate,p⟩
  let next := Attempt.commit (Receipt.check keys) slot offer sent
  if Staging.accepts x ∧ Staging.accepts y then
    Twin.Checked a b x y v src old ∧ sent = some src ∧
    next = release (Receipt.check keys) slot (offer src) ∧
    Result keys prev slot ⟨ticket,status,candidate,src⟩ src
  else
    Attempt.Stopped a b x y v src old ∧ sent = none ∧ next = slot

def EndToEnd (program : Image) (a b : Staging.Image) :=
  ∀ (q : Plan) (s : S) (inc aft : Nat) (_ : Valid q) (_ : inputs q)
    (_ : q.pcs ≠ []) (_ : Entry q s) (_ : Buffers q s inc aft),
    ∃ t, Reaches program 0x9d4 s 0xfa0 t ∧ Solved q s inc aft t ∧
      ∀ (keys : Tickets) (prev : Delta.Saved) (slot : Slot) (ticket : Nat)
        (xs ys : List Decode.Input) (candidate : Option ByteArray) (exit : Int)
        (_ : Observe.decode (keys ticket).input = some (xs++q.p::ys))
        (_ : (keys ticket).index = xs.length)
        (_ : (keys ticket).budget = q.pcs.length*512+1)
        (left right : Route.State) (v : Octets.View) (old : Publication.Pair)
        (_ : Twin.Loan left right v (arrays t inc aft q.pcs.length) old),
        Tested a b left right v (arrays t inc aft q.pcs.length) old q.pcs.length
          keys prev slot ticket ⟨exit,t.r 24⟩ candidate

theorem combine {program a b} (worker : Settles program)
    (one : Staging.Laws a) (two : Staging.Laws b) : EndToEnd program a b := by
  intro q s inc aft valid wf ne entry buffers
  obtain ⟨t,trace,solved,settle⟩ := worker q s inc aft valid wf ne entry buffers
  refine ⟨t,trace,solved,?_⟩
  intro keys prev slot ticket xs ys candidate exit decoded index budget left right v old h
  unfold Tested
  dsimp only
  split
  case isFalse bad =>
    obtain ⟨stops,proof⟩ := Attempt.refused one two h bad
    refine ⟨proof,?_,?_⟩ <;> rw [Attempt.proposal,stops] <;> rfl
  rename_i ok
  have ready := h.ready ok
  obtain ⟨hi,ha⟩ := sizes t inc aft q.pcs.length
  have sent := Attempt.sameProposal one two ready hi ha
  refine ⟨Twin.checked one two ready,sent,?_,?_⟩
  · rw [sent]; rfl
  let src := arrays t inc aft q.pcs.length
  let r : Offer := ⟨ticket,⟨exit,t.r 24⟩,candidate,src⟩
  have go := settle keys prev slot ticket xs ys candidate exit src decoded index budget
  change Result keys prev slot r src
  unfold Result
  split
  · next ok =>
      obtain ⟨valid,latest,pending⟩ := (decision keys prev slot r).mp
        (go.mpr ⟨ok.1,ok.2.1,rfl,ok.2.2⟩)
      have retry := fun later => Receipt.recover keys prev slot r later valid latest pending
      exact ⟨(retry prev).1,fun later => (retry later).2⟩
  · next bad =>
      apply ite_eq_right
      intro voted
      obtain ⟨zero,yes,_,fresh⟩ := go.mp voted
      exact bad ⟨zero,yes,fresh⟩

end DeliveryLaw
