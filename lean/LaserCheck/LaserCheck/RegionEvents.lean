import LaserCheck.RegionBlocks

namespace Laser.RegionCredits

-- @ref LLP 0047.010.001#revision — the names, bindings and sites are
-- supplied by the authoring interface. Check the actual operations
-- and every Walk of the same image already checked by validImage.
structure AccessRequest where
  write : Bool
  mark : Nat
  via : Nat
  site : Nat
  root : Nat
  index : Nat
  shift : Nat
  address : Nat
  offset : Nat
  bytes : Nat
  lane : Option (Nat × Nat)

structure StoreOrder where
  first : Nat
  finish : Nat
  abort : Option Nat
  sites : List Nat

inductive EventRequest where
  | access (q : AccessRequest)
  | stores (q : StoreOrder)

-- Fixed unsigned singles and signed-offset pairs only. A signed
-- negative pair offset must not turn into a request for byte zero.
def fixedAccess (q : AccessRequest) (w : Nat) : Bool :=
  let pair := pairWord w
  let unit := if pair then
      if vectorPair w then 16 else if bits w 31 1 == 0 then 4 else 8
    else match (w ||| 0x00400000) &&& 0xffc00000 with
      | 0x39400000 => 1
      | 0xb9400000 => 4
      | 0xf9400000 | 0xfd400000 => 8
      | 0x3dc00000 => 16
      | _ => 0
  unit > 0 && (reads w != q.write) && src w == q.address &&
    q.bytes == (if pair then 2 * unit else unit) &&
    (if pair then bits w 23 2 == 2 &&
      signed (bits w 15 7) 7 * unit == (q.offset : Int)
     else bits w 10 12 * unit == q.offset)

def AccessRequest.shape (q : AccessRequest) (ws : Words) (bs : Bases)
    (earlier : List EventRequest) : Bool :=
  let add := ws.getD q.via 0
  q.mark < ws.length && q.site != q.mark &&
  bs.any (fun b => b.1 == q.root && (!q.write || b.2)) && q.index < 16 && q.address < 16 &&
  scaled add && src add == q.root && rhs add == q.index &&
  bits add 10 6 == q.shift && dst add == q.address &&
  fixedAccess q (ws.getD q.site 0) &&
  match q.lane with
  | none => true
  | some (pc,k) =>
    let w := ws.getD pc 0
    w &&& 0xffc00000 == 0x29400000 && k < 2 &&
    (if k == 0 then dst w else bits w 10 5) == q.index &&
    earlier.any fun r => match r with
      | .access p => !p.write && p.site == pc && p.mark == q.mark
      | _ => false

def eventStore (s : Step) (w : Nat) := s.cursor != 16 && !reads w

-- The base can be written even when s.move is zero. For
-- pre/post-indexed pairs and singles use the addressing mode.
-- Tuple post-increments are always positive.
def eventWrites (s : Step) (w r : Nat) :=
  writes s w r || (s.cursor != 16 && s.cursor == r &&
    (if pairWord w then bits w 23 2 != 2
     else if w &&& 0xbf000000 == 0x0c000000 then bits w 23 1 == 1
     else bits w 24 1 == 0 && bits w 10 1 == 1))

-- @ref LLP 0047.010.001#the-prior-iteration — count actual stores
-- over the whole region. Only a straight exit may abandon a fresh row.
def StoreOrder.shape (q : StoreOrder) (ws : Words) (code : List Site)
    (earlier : List EventRequest) :=
  let store := fun pc => code[pc]?.any fun s => eventStore s.op (ws.getD pc 0)
  let markers := q.first :: q.finish :: q.abort.toList
  ws.getD q.first 0 != 0xd65f03c0 &&
  decide markers.Nodup && markers.all (fun pc => pc < ws.length && !store pc) &&
  !q.sites.isEmpty && q.sites.length ≤ 16 && decide q.sites.Nodup &&
  q.sites.all store && q.abort.all (fun pc => exits (ws.drop pc)) &&
  q.sites.all fun pc => earlier.any fun r => match r with
    | .access p => p.write && p.site == pc && p.mark == q.first
    | _ => false

-- State zero is outside. Positive state k requires store k next,
-- or the closing marker when k is one past the end of the list.
def StoreOrder.advance (q : StoreOrder) (pc w : Nat) (s : Step) (n : Nat) : Option Nat :=
  if pc == q.first then if n == 0 then some 1 else none
  else if pc == q.finish then if n == q.sites.length + 1 then some 0 else none
  else if q.abort == some pc then if n ≤ 1 then some 0 else none
  else if eventStore s w then
    if n > 0 && q.sites[n-1]? == some pc then some (n+1) else none
  else if w == 0xd65f03c0 && n != 0 then none
  else some n

-- Bits 0, 1 and 2 mean a current snapshot (marker only for a write), a fresh pair result and
-- a fresh address. The snapshot is taken *before* the marker executes.
-- A held address is independent of later changes to its index.
def AccessRequest.advance (q : AccessRequest) (pc w : Nat) (s : Step) (n : Nat) : Option Nat :=
  let old := if pc == q.mark then 1 else n
  let clean := old.testBit 0 && (q.write || !eventStore s w)
  let fromPair := pc != q.via && (q.lane.any (·.1 == pc) ||
    (old.testBit 1 && !eventWrites s w q.index))
  let formed := if pc == q.via then q.lane.isNone || old.testBit 1
    else pc != q.site && old.testBit 2 && !eventWrites s w q.address
  if eventWrites s w q.root || (pc == q.site && !(old.testBit 0 && old.testBit 2)) then none
  else some (clean.toNat + 2 * fromPair.toNat + 4 * formed.toNat)

def EventRequest.advance (q : EventRequest) (pc w : Nat) (s : Step) (n : Nat) :=
  match q with
  | .access r => r.advance pc w s n
  | .stores r => r.advance pc w s n

-- Semantics over the whole path, newest edge first. No certificate
-- or state supplied by the producer occurs in this definition.
def history (q : EventRequest) : List Arc → Option Nat
  | [] => some 0
  | e :: p => (history q p).bind (q.advance e.pc e.w e.s)

def Follows (ws : Words) (code : List Site) (q : EventRequest) : Prop :=
  ∀ pc path s, Walk ws code pc path → code[pc]? = some s →
    ∃ n after, history q path = some n ∧ q.advance pc (ws.getD pc 0) s.op n = some after

def eventEdges (ws : Words) (code : List Site) (q : EventRequest) (states : List (List Nat)) :=
  let atPC := fun i => states.getD i []
  states.length == code.length && (atPC 0).contains 0 &&
  (List.range code.length).all fun pc =>
    code[pc]?.any fun s =>
      (atPC pc).all fun n =>
        (q.advance pc (ws.getD pc 0) s.op n).any fun after =>
          s.op.edges.all fun e => (atPC e.1).contains after

theorem followsFromEdges {ws code q states} (ok : eventEdges ws code q states) :
    Follows ws code q := by
  unfold eventEdges at ok
  dsimp only at ok
  obtain ⟨⟨_,entry⟩,edges⟩ := Bool.and_eq_true_iff.mp ok |>.imp_left Bool.and_eq_true_iff.mp
  have localStep : ∀ pc s n, code[pc]? = some s → n ∈ states.getD pc [] →
      ∃ after, q.advance pc (ws.getD pc 0) s.op n = some after ∧
      ∀ e ∈ s.op.edges, after ∈ states.getD e.1 [] := by
    intro pc s n here mem
    have bound := List.getElem?_eq_some_iff.mp here
    have h := List.all_eq_true.mp edges pc (List.mem_range.mpr bound.choose)
    simp only [here,Option.any_some] at h
    have held := List.all_eq_true.mp h n mem
    cases e : q.advance pc (ws.getD pc 0) s.op n with
    | none => rw [e] at held; contradiction
    | some after =>
      simp only [e, Option.any_some, List.all_eq_true, List.contains_iff_mem] at held
      exact ⟨after,rfl,held⟩
  have reached : ∀ pc path, Walk ws code pc path →
      ∃ n, history q path = some n ∧ n ∈ states.getD pc [] := by
    intro pc path walk
    induction walk with
    | start => exact ⟨0,rfl,List.contains_iff_mem.mp entry⟩
    | @next pc path s to gain _ here edge ih =>
      obtain ⟨n,atN,mem⟩ := ih
      obtain ⟨after,step,keep⟩ := localStep pc s n here mem
      exact ⟨after, by simp only [history,atN,Option.bind_some,step],keep _ edge⟩
  intro pc path s walk here
  obtain ⟨n,atN,mem⟩ := reached pc path walk
  obtain ⟨after,step,_⟩ := localStep pc s n here mem
  exact ⟨n,after,atN,step⟩

def EventRequest.shape (q : EventRequest) (ws : Words) (bs : Bases) (code : List Site)
    (earlier : List EventRequest) : Bool :=
  match q with
  | .access r => r.shape ws bs earlier
  | .stores r => r.shape ws code earlier

-- Closure alone permits a disconnected component. Validate a walk
-- from entry to every instruction, using a proposed order of edges.
def spansCode (code : List Site) (seen : List Nat) : List (Nat × Nat) → Bool
  | [] => (List.range code.length).all seen.contains
  | (pc,dest) :: rest =>
    seen.contains pc && (code[pc]?.any fun s => s.op.edges.any (·.1 == dest)) &&
      spansCode code (dest :: seen) rest

def ConnectedCode (ws : Words) (code : List Site) : Prop :=
  ∀ pc, pc < code.length → ∃ path, Walk ws code pc path

theorem spansReach {ws code seen tree}
    (start : ∀ pc ∈ seen, ∃ path, Walk ws code pc path)
    (ok : spansCode code seen tree) : ConnectedCode ws code := by
  induction tree generalizing seen with
  | nil =>
    intro pc h
    exact start pc (List.contains_iff_mem.mp
      (List.all_eq_true.mp ok pc (List.mem_range.mpr h)))
  | cons pair rest ih =>
    obtain ⟨pc,dest⟩ := pair
    simp only [spansCode, Bool.and_eq_true, List.contains_iff_mem] at ok
    obtain ⟨⟨hpc,step⟩,tail⟩ := ok
    refine ih ?_ tail
    intro j hj
    rcases List.mem_cons.mp hj with rfl | old
    · obtain ⟨path,h⟩ := start pc hpc
      cases here : code[pc]? with
      | none => rw [here] at step; contradiction
      | some s =>
        simp only [here,Option.any_some,List.any_eq_true,beq_iff_eq] at step
        obtain ⟨⟨target,gain⟩,mem,rfl⟩ := step
        exact ⟨_,.next h here mem⟩
    · exact start j old

-- Prove one table at a time to bound reduction space in the kernel.
def eventAt (ws : Words) (bs : Bases) (code : List Site)
    (requests : List EventRequest) (tables : List (List (List Nat))) (i : Nat) :=
  requests[i]?.any fun q => q.shape ws bs code (requests.take i) &&
    eventEdges ws code q (tables.getD i [])

theorem addEvent {f : Nat → Bool} {n : Nat} (next : f n)
    (prior : (List.range n).all f) : (List.range (n+1)).all f := by
  rw [List.range_succ, List.all_append]
  simp [next,prior]

def requestSet (requests : List EventRequest) : Bool :=
  let sites := requests.filterMap fun q => match q with
    | .access r => some r.site
    | .stores _ => none
  !sites.isEmpty && sites.length ≤ 16 && decide sites.Nodup &&
    (requests.length == sites.length ||
      (requests.length == sites.length+1 && requests.getLast?.any fun q => match q with
        | .stores _ => true
        | _ => false))

def eventsOK (ws : Words) (bs : Bases) (code : List Site)
    (requests : List EventRequest) (tables : List (List (List Nat))) (tree : List (Nat × Nat)) :=
  requestSet requests && spansCode code [0] tree && tables.length == requests.length &&
  (List.range requests.length).all (eventAt ws bs code requests tables)

def EventHistories (ws : Words) (bs : Bases) (code : List Site)
    (requests : List EventRequest) : Prop :=
  requestSet requests ∧ ConnectedCode ws code ∧ ∀ i q, requests[i]? = some q → q.shape ws bs code (requests.take i) ∧ Follows ws code q

theorem verifiedEvents {ws bs code requests tables tree} (ok : eventsOK ws bs code requests tables tree) :
    EventHistories ws bs code requests := by
  obtain ⟨⟨⟨valid,span⟩,_⟩,all⟩ := Bool.and_eq_true_iff.mp ok |>.imp_left
    (fun h => (Bool.and_eq_true_iff.mp h).imp_left Bool.and_eq_true_iff.mp)
  refine ⟨valid, spansReach ?_ span, ?_⟩
  · intro pc h
    simp only [List.mem_singleton] at h
    subst pc
    exact ⟨[],.start⟩
  intro i q here
  have bound := List.getElem?_eq_some_iff.mp here
  have h := List.all_eq_true.mp all i (List.mem_range.mpr bound.choose)
  simp only [eventAt, here, Option.any_some, Bool.and_eq_true] at h
  exact ⟨h.1,followsFromEdges h.2⟩

end Laser.RegionCredits
