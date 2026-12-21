-- @ref LLP 0049.017.014#chunk-contracts
import DeliveredPair
import ModuleInstance

namespace OneRow

open LaserP.Settlement Receipt DeliveryLaw in
theorem outcomes {keys prev slot r src} (h : Result keys prev slot r src) :
    (r.status.exit = 0 → (Observe.checker.release (keys r.ticket).input r.moduleBytes).isSome →
      r.ticket = slot.latest → slot.current.ticket < r.ticket → Accepted keys prev slot r src) ∧
    (r.ticket ≠ slot.latest → release (Receipt.check keys) slot (reply prev keys r) = slot) := by
  unfold Result at h
  constructor
  · intro z yes id pending
    rwa [ite_eq_left ⟨z,yes,id,pending⟩] at h
  intro missed
  rwa [ite_eq_right (fun ok => missed ok.2.2.1)] at h

open Arm.Instance Arm.Forward Publication LaserP
set_option maxRecDepth 16000
set_option maxHeartbeats 3800000

-- The second of two identical functions in Ultra's top-bit example.
def request : Observe.Request :=
  let table := Array.ofFn fun i : Fin 1024 => (#[3,136,0,0] : Array UInt8)[i.val%4]!
  let frame : ByteArray := ⟨#[0,1,0,0, 0,0,0,0, 3,0,0,0, 0,0,0,0, 0,1,255]⟩
  ⟨⟨table⟩,ByteArray.mk #[2,0,0,0] ++ frame ++ frame⟩

theorem tableValue (isa : ByteArray) (size : isa.size = 1024)
    (word : ∀ i, i < isa.size → isa[i]?.getD 0 = (#[3,136,0,0] : Array UInt8)[i%4]!) :
    (Array.ofFn fun i : Fin 256 => Decode.little isa (4*i.val) 4) =
    Array.replicate 256 34819 := by
  let table := Array.ofFn fun i : Fin 256 => Decode.little isa (4*i.val) 4
  apply Array.ext
  · simp
  intro i hi _
  have lt : i < 256 := by simpa [table] using hi
  simp only [Array.getElem_ofFn,Array.getElem_replicate]
  have look (j : Nat) (hj : j < 4) :
      (isa[4*i+j]?.getD 0) = (#[3,136,0,0] : Array UInt8)[j]! := by
    rw [word _ (by omega),show (4*i+j)%4 = j by omega]
  change Decode.little isa (4*i) 4 = 34819
  unfold Decode.little
  rw [show List.range 4 = [0,1,2,3] by decide]
  simp only [List.foldr_cons,List.foldr_nil]
  rw [look 0 (by decide),look 1 (by decide),look 2 (by decide),look 3 (by decide)]
  rfl

theorem decoded : Observe.decode request = some [q.p,q.p] := by
  have size : request.isa.size = 1024 := by simp [request,ByteArray.size]
  have eq := tableValue request.isa size (by
    intro i hi
    rw [getElem?_pos request.isa i hi, Option.getD_some, ByteArray.getElem_eq_getElem_data]
    simp [request])
  unfold Observe.decode
  simp only [size,eq]
  rfl

theorem verified {x : Observe.Request} {y : ByteArray} {ps : List Decode.Input}
    (decode : Observe.decode x = some ps) (ok : Observe.verify y ps 0 = true) :
    Observe.checker.accepts x y = true := by
  simp only [Observe.checker,decode,Option.any_some,ok]

theorem present {x : Observe.Request} {y : ByteArray} (ok : Observe.checker.accepts x y) :
    (Observe.checker.release x (some y)).isSome := by
  simp [ResultChecker.release,ok]

theorem accepts : Observe.checker.accepts request answer := verified decoded accepted

def prev : Delta.Saved := ⟨request,answer,⟨{}, {}, accepts⟩⟩

theorem shown : (Observe.checker.release request (some answer)).isSome := present accepts

def old : Pair := ⟨⟨Array.replicate 51 13⟩,⟨Array.replicate 35 26⟩⟩
def retained : Settlement.Slot := ⟨9,⟨8,7,1,([],[])⟩⟩
def keys : Receipt.Tickets := fun _ => ⟨request,1,513⟩

def caller (base dest : Route.Word) : Route.State :=
  {r := fun i => match i with
    | 0 => base
    | 1 | 3 => 8
    | 2 => dest
    | 4 => 40000
    | 30 => 144
    | _ => 0}

-- The worker outputs are at 24576 and 28672. The host can transfer
-- their contents to arbitrarily different addresses in K.
def a := caller 18432 32768
def b := caller 22528 36864

def initial (src : Pair) : Octets.View :=
  ⟨fun i => if i < 22528 then src.incoming[i-18432]?.getD 0
            else if i < 32768 then src.across[i-22528]?.getD 0
            else if i < 36864 then 13 else 26, []⟩

theorem room (src : Pair) (hi : src.incoming.size = 32) (ha : src.across.size = 32) :
    Twin.Loan a b (initial src) src old := by
  constructor
  · constructor
    · intro i h
      change (initial src).mem (18432+i) = _
      simp [initial,show 18432+i < 22528 by omega,getElem?_pos src.incoming i h]
    · intro i h
      change i < 51 at h
      change (initial src).mem (32768+i) = (Array.replicate 51 (13 : UInt8))[i]
      simp [initial,show ¬ 32768+i < 22528 by omega,show ¬ 32768+i < 32768 by omega,show 32768+i < 36864 by omega]
      exact (Array.getElem_replicate _).symm
    all_goals try rw [hi]
    all_goals (try unfold Octets.Apart) <;> decide
  · constructor
    · intro i h
      change (initial src).mem (22528+i) = _
      simp [initial,show ¬ 22528+i < 22528 by omega,show 22528+i < 32768 by omega,getElem?_pos src.across i h]
    · intro i h
      change i < 35 at h
      change (initial src).mem (36864+i) = (Array.replicate 35 (26 : UInt8))[i]
      simp [initial,show ¬ 36864+i < 22528 by omega,show ¬ 36864+i < 32768 by omega,
        show ¬ 36864+i < 36864 by omega]
      exact (Array.getElem_replicate _).symm
    all_goals try rw [ha]
    all_goals (try unfold Octets.Apart) <;> decide
  all_goals simp only [hi,ha,Twin.Clears,Octets.Apart] <;> decide

def ExampleAt (i j : Staging.Image) (env : Receipt.Tickets) (saved : Delta.Saved) (data : ByteArray) :=
  ∃ t, Arm.Reaches Arm.image 0x9d4 s 0xfa0 t ∧ Arm.Graph.Solved q s 24576 28672 t ∧
    let src := arrays t 24576 28672 1
    Attempt.proposal i j a b (initial src) old 1 = some src ∧
    Attempt.proposal i j a (b.set 3 7) (initial src) old 1 = none ∧
    DeliveryLaw.Accepted env saved retained ⟨9,⟨0,t.r 24⟩,some data,src⟩ src ∧
    Settlement.release (Receipt.check env) {retained with latest := 10}
      (Receipt.reply saved env ⟨9,⟨0,t.r 24⟩,some data,src⟩) = {retained with latest := 10}

theorem atTicket {i j : Staging.Image} (e : DeliveryLaw.EndToEnd Arm.image i j)
    (env : Receipt.Tickets) (saved : Delta.Saved) (data : ByteArray)
    (parsed : Observe.decode (env 9).input = some [q.p,q.p])
    (index : (env 9).index = 1) (budget : (env 9).budget = 513)
    (yes : (Observe.checker.release (env 9).input (some data)).isSome) :
    ExampleAt i j env saved data := by
  obtain ⟨t,path,solved,go⟩ := e q s 24576 28672 valid wf (by decide) start outputs
  obtain ⟨hi,ha⟩ := sizes t 24576 28672 1
  have grant := room _ hi ha
  have now (slot : Settlement.Slot) := go env saved slot 9 [q.p] [] (some data) 0 parsed
    index budget a b (initial _) old grant
  have both : Staging.accepts a ∧ Staging.accepts b := by decide
  have current := now retained
  have later := now {retained with latest := 10}
  unfold DeliveryLaw.Tested at current later
  dsimp only at current later
  rw [ite_eq_left both] at current later
  let src := arrays t 24576 28672 1
  have short : Twin.Loan a (b.set 3 7) (initial src) src old :=
    ⟨grant.first,⟨grant.second.source,grant.second.dest,grant.second.width,by decide,
      grant.second.room,grant.second.space,grant.second.reply,grant.second.split,
      grant.second.keepSrc,grant.second.keepDst,grant.second.aligned⟩,
      grant.input,grant.dest,grant.retain,grant.protect⟩
  have fail := go env saved retained 9 [q.p] [] (some data) 0 parsed
    index budget a (b.set 3 7) (initial _) old short
  unfold DeliveryLaw.Tested at fail
  dsimp only at fail
  have no : ¬(Staging.accepts a ∧ Staging.accepts (b.set 3 7)) := by decide
  rw [ite_eq_right no] at fail
  refine ⟨t,path,solved,current.2.1,fail.2.1,?_,?_⟩
  · exact (outcomes current.2.2.2).1 rfl yes rfl (show 8 < 9 by decide)
  exact (outcomes later.2.2.2).2 (show 9 ≠ 10 by decide)

abbrev Example (i j : Staging.Image) := ExampleAt i j keys prev answer

theorem actual {i j : Staging.Image} (e : DeliveryLaw.EndToEnd Arm.image i j) : Example i j :=
  atTicket e keys prev answer decoded rfl rfl shown

end OneRow
