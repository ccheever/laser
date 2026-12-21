-- @ref LLP 0049.017.014#chunk-contracts
import HandoffNames

namespace Handoff
open O2.ISA InPlace ReaderISA ReaderISA.Sample LaserP.Settlement
set_option maxHeartbeats 2300000
set_option maxRecDepth 10000

-- Reverse-order slice ABI. The linked relay must restore logical order
-- before control reaches the two-region reader.
def call (d : Layout) (m : Mem) (id : Nat) (want : U) (index : I) : K :=
  ⟨⟨fun i => match i.toNat with
    | 0 => uv d.y
    | 1 | 3 => uv (8*d.n)
    | 2 => uv d.x
    | 4 => uv id
    | 5 => want
    | 6 => widen index
    | 7 => d.out
    | 30 => 65536
    | _ => 91⟩,4096,Arm64.PState.zero,m⟩

def Read (d : Layout) (t : Arm.S) (m : Mem) (id : Nat) (sn : Snapshot) :=
  ∀ (want : U) (index : I), let s := call d m id want index
    Will Split.relay IndexRead.unfolded d t s (request sn s) ∧
    (uv id ≠ want → Will Split.relay IndexRead.unfolded d t s miss)

variable {q : Arm.Graph.Plan} {t : Arm.S} {b : Batch q} {x y : Nat}
  {tab : Pins.Table} {actions : List (Owners.Action Snapshot)} {id : Nat}
  {m : Mem} {d : Layout} {map : Places}

theorem useAt (g : Granted b t x y)
    (path : Pins.Path (startAt (snap b t x y)) actions tab)
    (member : id ∈ tab.names 0) (assigned : map 0 = ⟨x,y,q.pcs.length⟩)
    (auth : Allowed tab map id (place d)) (ok : Ready d t m)
    (sites : LoadedChain m) : Read d t m id (snap b t x y) := by
  obtain ⟨valid,_,owner,_,fixed⟩ := retain g path member map
  have address := ((fixed _).mp auth).trans assigned
  obtain ⟨left,right,size⟩ := Span.mk.inj address
  have width : 4*(low (uv (8*d.n))).toNat = 32*d.n := by
    have room := ok.fit
    rw [low,BitVec.toNat_setWidth,uv,BitVec.toNat_ofNat]
    omega
  intro want index s
  have loan : Loan tab 0 id d t (Relay.ordered s) := by
    refine ⟨valid,member,rfl,?_,ok,rfl,rfl,width,width,rfl⟩
    intro sn h
    rw [Option.some.inj (h.symm.trans owner),left,right,size]
    rfl
  have yes := Relay.linked (s:=s) Relay.link branched Images.separate sites.1 sites.2 loan owner
  refine ⟨yes,fun bad => ?_⟩
  rw [request,Split.logical,ite_eq_right (fun h => bad h.2)] at yes
  exact yes

-- A surviving reader constrains only its own allocation. Other
-- placements need no guessed addresses or fictitious reservations.
def Reads (q : Arm.Graph.Plan) (b : Batch q) (t : Arm.S) (sn : Snapshot) :=
  let n := q.pcs.length
  let d := rows n
  let m := viewAt t n
  ∀ map : Places, map 0 = place d →
  sn = snap b t d.x d.y ∧
  Ready d t m ∧ LoadedChain m ∧ exposed m d.x d.y n = Arm.Forward.arrays t d.x d.y n ∧
  Accepted b.keys sn ∧
  Read d t m (seed+1) sn ∧
  ∀ replacement : Snapshot, let table := after sn replacement
    table.heap.data 0 = some sn ∧ table.heap.freed 0 = 0 ∧
    Owners.current table.heap = none ∧
    (∀ p, ¬Allowed table map seed p) ∧
    (∀ p, Allowed table map (seed+1) p ↔ p = place d) ∧
    ∀ m', Ready d t m' → LoadedChain m' → Read d t m' (seed+1) sn

theorem consume (g : Granted b t (rows q.pcs.length).x (rows q.pcs.length).y)
    (size : q.pcs.length ≤ 2^23) :
    Reads q b t (snap b t (rows q.pcs.length).x (rows q.pcs.length).y) := by
  let n := q.pcs.length
  let d := rows n
  intro map assigned
  let sn := snap b t d.x d.y
  have root : (issued sn).root = some 0 := rfl
  have ok := Handoff.ready t size
  have hold : ∀ tab actions, Pins.Path (startAt sn) actions tab → seed+1 ∈ tab.names 0 →
      ∀ m, Ready d t m → LoadedChain m → Read d t m (seed+1) sn := by
    intro tab actions path member m ready sites
    exact useAt (map:=map) g path member assigned ⟨0,member,assigned⟩ ready sites
  have path := (Across.schedule root (by decide : seed-1+2 < 2^64) sn).1
  have member : seed+1 ∈ (both sn).names 0 :=
    (Across.schedule root (by decide : seed-1+2 < 2^64) sn).2.2.1
  refine ⟨rfl,ok,loaded,observed ok.first ok.second,(retain g path member map).2.1,
    hold _ _ path member _ ok loaded,?_⟩
  intro replacement table
  obtain ⟨_,complete,_,held,gone,closed⟩ :=
    Across.schedule root (by decide : seed-1+2 < 2^64) replacement
  obtain ⟨_,_,data,safe,only⟩ := retain g complete held map
  rw [assigned] at only
  refine ⟨data,safe,closed,?_,only,hold _ _ complete held⟩
  rintro p ⟨i,old,_⟩
  exact gone i old

-- Compose three uses with the exact output memory of the preceding
-- call. The host supplies register arguments between uses. Retirement
-- changes the abstract pin table, leaving the surviving allocation live.
def Turn (d : Layout) (t : Arm.S) (m : Mem) (want : U) (i : I)
    (v : U) (q : CPU) (prog : Program) (u : CPU) :=
  let s := call d m (seed+1) want i
  Path prog (s.place q (uv Split.relay.base)) u ∧
    Split.Exit Split.relay IndexRead.unfolded s v q u ∧ Ready d t u.mem ∧ LoadedChain u.mem

theorem advance {want i v} (sites : LoadedChain m)
    (read : Will Split.relay IndexRead.unfolded d t (call d m (seed+1) want i) v)
    (cpu : CPU) (prog : Program) :
    ∃ u, Turn d t m want i v cpu prog u := by
  obtain ⟨u,path,done,ready⟩ := (read cpu prog).1
  refine ⟨u,path,done,ready,?_⟩
  obtain ⟨_,rfl,_,_,_,_,_,preserved,_,_⟩ := done
  exact ⟨preserved.loaded _ sites.1,preserved.loaded _ sites.2.1,preserved.loaded _ sites.2.2⟩

def expected (d : Layout) (sn : Snapshot) (m : Mem) (i : I) :=
  request sn (call d m (seed+1) (uv (seed+1)) i)

theorem again {sn : Snapshot} (reads : Reads q b t sn) (replacement : Snapshot)
    (assigned : map 0 = place (rows q.pcs.length))
    (i j k : I) (cpu : CPU) (prog : Program) :
    let d := rows q.pcs.length
    let m := viewAt t q.pcs.length
    ∃ u v w,
      Turn d t m (uv (seed+1)) i (expected d sn m i) cpu prog u ∧
      Turn d t u.mem (uv seed) j miss u prog v ∧
      Turn d t v.mem (uv (seed+1)) k (expected d sn v.mem k) v prog w := by
  intro d m
  obtain ⟨_,_,sites,_,_,first,rest⟩ := reads map assigned
  obtain ⟨_,_,_,_,_,resume⟩ := rest replacement
  obtain ⟨u,a⟩ := advance sites (first (uv (seed+1)) i).1 cpu prog
  have stale := (resume u.mem a.2.2.1 a.2.2.2 (uv seed) j).2 (by decide)
  obtain ⟨v,c⟩ := advance a.2.2.2 stale u prog
  have last := (resume v.mem c.2.2.1 c.2.2.2 (uv (seed+1)) k).1
  obtain ⟨w,e⟩ := advance c.2.2.2 last v prog
  exact ⟨u,v,w,a,c,e⟩

#print axioms advance
#print axioms again
#print axioms useAt
#print axioms consume
end Handoff
