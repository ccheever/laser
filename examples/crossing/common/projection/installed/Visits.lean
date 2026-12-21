-- @ref LLP 0049.017.014#chunk-contracts
import Images

namespace ReaderISA.Sample
open O2.ISA LaserP.Settlement
set_option maxHeartbeats 2000000
set_option maxRecDepth 10000

-- A successful first publication whose acknowledgement was dropped.
-- Give the two acquisitions seed and seed+1, in that order.
def issued (snap : Snapshot) : Owned.Store := Owned.applyWord Owners.empty snap true 1
def both (snap : Snapshot) := Across.two (issued snap) (seed-1) 0
def after (snap replacement : Snapshot) := Across.gone (issued snap) (seed-1) 0 replacement

theorem afterImage (snap replacement : Snapshot) (i : Nat) :
    (after snap replacement).heap.data i = (table snap).heap.data i := by
  change (if 1 = i then none else if 1 = i then some replacement else
    if 0 = i then some snap else none) = _
  rw [single]
  by_cases eq : 1 = i
  · subst i; rfl
  rw [ite_eq_right eq,ite_eq_right eq]


def places (d : ByteArray) : AccessAt.Location := fun i =>
  if i = 0 then dataBase else dataBase+d.size

-- Only lifetime zero is present at the endpoints. Reserve a distinct
-- second address for the intervening generation throughout the history.
theorem atEnds {t : Pins.Table} {snap : Snapshot} {s : K}
    (image : ∀ j, t.heap.data j = (table snap).heap.data j)
    (res : AccessAt.Resident (table snap) (fun _ => dataBase) (regs s) (view s)) :
    AccessAt.Resident t (places (Receipt.joined snap.pair)) (regs s) (view s) := by
  have only {j x} (l : t.heap.data j = some x) : j = 0 := by
    rw [image,single] at l
    split at l
    · omega
    contradiction
  refine ⟨res.result,?_,?_⟩
  · intro j k x y ne left right
    exact (ne ((only left).trans (only right).symm)).elim
  intro j x h
  have := only h
  subst j
  exact res.image 0 x ((image 0).symm.trans h)

theorem useAt {a : IndexRead.Code} {snap : Snapshot} {t : Pins.Table}
    (client : Client a t (places (Receipt.joined snap.pair)) 0 (seed+1) snap)
    (image : ∀ j, t.heap.data j = (table snap).heap.data j)
    (fit : site a) (shape : Shape (Receipt.joined snap.pair)) (want : U) (index : I) :
    let d := Receipt.joined snap.pair
    let s := call a d true want index
    Loaded (words a) s.mem (uv a.base) ∧ Joint a s dataBase d ∧
      SafeReturn a s (expected s d) t (places (Receipt.joined snap.pair)) := by
  intro d s
  have res := resident fit shape want index
  refine ⟨loaded fit,client s rfl rfl ?_ ?_ (grant fit shape want index)⟩
  · change Shape d at shape
    change d.size = 4 * (low (uv (d.size/4))).toNat
    unfold Shape at shape
    rw [low,BitVec.toNat_setWidth,uv,BitVec.toNat_ofNat]
    omega
  exact atEnds image res


def startAt (snap : Snapshot) := Pins.start (issued snap) (seed-1) 0
def prev (snap replacement : Snapshot) := Pins.swap (both snap) replacement

theorem trail (snap replacement : Snapshot) :
    Pins.Path (startAt snap) [.acquire,.reserve,.publish (both snap).heap.next replacement] (prev snap replacement) :=
  .replace (Across.schedule (h := issued snap) (i := 0) (seed := seed-1)
    rfl (by decide) replacement).1 _

theorem active (snap replacement : Snapshot) :
    seed ∈ (prev snap replacement).names 0 := by
  simp [prev,both,Across.two,Pins.pin,Pins.swap,Pins.start,Pins.beginAt,seed]

theorem live (snap replacement : Snapshot) :
    seed+1 ∈ (after snap replacement).names 0 := by
  simp [after,Across.gone,Across.two,Pins.close,Pins.drop,Pins.pin,Pins.swap,Pins.start,
    Pins.beginAt,seed]

theorem last (snap replacement : Snapshot) :
    Pins.Path (Pins.drop (prev snap replacement) 0 seed) [.close] (after snap replacement) :=
  .shutdown .nil

theorem requested (a : IndexRead.Code) (d : ByteArray) (index : I) :
    ((call a d true (uv seed) index).x 3).toNat = seed := rfl
theorem pinned (a : IndexRead.Code) (d : ByteArray) (index : I) :
    ((call a d true (uv seed) index).x 2).toNat = seed+1 := rfl
theorem release {a : IndexRead.Code} (proof : Checked a) (fit : site a)
    (snap replacement : Snapshot) (shape : Shape (Receipt.joined snap.pair)) (index : I) :
    let d := Receipt.joined snap.pair
    let s := call a d true (uv seed) index
    let t := after snap replacement
    Loaded (words a) s.mem (uv a.base) ∧ SafeReturn a s miss t (places (Receipt.joined snap.pair)) := by
  intro d s t
  have v : Pins.Valid (startAt snap) := Pins.validStart (i := 0) (h := issued snap) rfl (by decide)
  have p := trail snap replacement
  have rights := grant fit shape (uv seed) index
  refine ⟨loaded fit,refusedSafe proof (Pins.safe p v) (Pins.unique p v Pins.uniqueStart)
    (j := 0) (i := 0) (later := [.close]) ?_ ?_ ?_ ?_ rights.reply rights.write⟩
  · rw [requested]; exact active _ _
  · rw [requested]; exact last _ _
  · rw [pinned]; exact live _ _
  have res := resident fit shape (uv seed) index
  have same := afterImage snap replacement
  exact atEnds same res

def Visit (a : IndexRead.Code) (t : Pins.Table) (snap : Snapshot) :=
  ∀ (index : I),
    let data := Receipt.joined snap.pair
    let s := call a data true (uv (seed+1)) index
    Loaded (words a) s.mem (uv a.base) ∧ Joint a s dataBase data ∧
      SafeReturn a s (expected s data) t (places (Receipt.joined snap.pair))

theorem pair {a b : IndexRead.Code} (first : Checked a) (second : Checked b)
    (fa : site a) (fb : site b) (keys : Receipt.Tickets) (calls : List Owned.Call)
    (snap replacement : Snapshot) (issuedOnce : (Owned.execute keys calls).storage = issued snap)
    (shape : Shape (Receipt.joined snap.pair)) :
    Accepted keys snap ∧ Visit a (both snap) snap ∧ Visit b (after snap replacement) snap ∧
    ∀ (index : I),
      let s := call b (Receipt.joined snap.pair) true (uv seed) index
      Loaded (words b) s.mem (uv b.base) ∧
        SafeReturn b s miss (after snap replacement) (places (Receipt.joined snap.pair)) := by
  have start : (Owned.execute keys calls).storage.root = some 0 := by rw [issuedOnce]; rfl
  have room : seed-1+2 < 2^64 := by decide
  have one := (Across.schedule start room replacement).1
  have events : Pins.Path (both snap)
      [.reserve,.publish (both snap).heap.next replacement,.release 0,.close] (after snap replacement) :=
    .shutdown (.release (.replace .nil replacement) (active snap replacement))
  have pin : seed+1 ∈ (both snap).names 0 := by
    simp [both,Across.two,Pins.pin,Pins.start,Pins.beginAt,seed]
  have fresh : seed+1 ∉ (after snap replacement).retiredIds := by
    simp [after,Across.gone,Across.two,Pins.pin,Pins.start,Pins.beginAt,
      Pins.close,Pins.drop,Pins.swap,seed]
  have path : Pins.Path (Pins.start (Owned.execute keys calls).storage (seed-1) 0)
      [.acquire] (both snap) := by rw [issuedOnce] at one ⊢; exact one
  have actual : (Owned.visible (Owned.execute keys calls)).current = snap := by
    rw [Owned.visible,issuedOnce]
    rfl
  have result := retain first second start (by omega) path pin events fresh (places (Receipt.joined snap.pair))
  dsimp only at result
  rw [actual] at result
  obtain ⟨ok,l,r⟩ := result
  exact ⟨ok,useAt l (fun _ => rfl) fa shape _,useAt r (afterImage _ _) fb shape _,
    release second fb snap replacement shape⟩

-- First accepted submission, then a replacement after both readers
-- have acquired the first result. No claim about which replacement wins.
def one (saved : Delta.Saved) (offer : Receipt.Offer) : List Owned.Call :=
  [.issue,.submit saved offer true]

def initial : Owned.State := ⟨1,Owners.empty⟩

theorem firstPublication (keys : Receipt.Tickets) (saved : Delta.Saved) (offer : Receipt.Offer)
    (yes : OwnerGate.native (Owned.visible initial) (Receipt.reply saved keys offer) = 1) :
    (Owned.execute keys (one saved offer)).storage =
      issued (Owned.proposed initial (Receipt.reply saved keys offer)) := by
  change Owned.applyWord Owners.empty (Owned.proposed initial (Receipt.reply saved keys offer))
    true (OwnerGate.native (Owned.visible initial) (Receipt.reply saved keys offer)) = _
  rw [yes]
  rfl

theorem acceptedPair (keys : Receipt.Tickets) (saved : Delta.Saved) (offer : Receipt.Offer)
    (yes : OwnerGate.native (Owned.visible initial) (Receipt.reply saved keys offer) = 1)
    (shape : Shape (Receipt.joined (Receipt.reply saved keys offer).pair))
    (replacement : Snapshot) :
    let snap := Owned.proposed initial (Receipt.reply saved keys offer)
    Accepted keys snap ∧ Visit IndexRead.indexed (both snap) snap ∧
      Visit IndexRead.unfolded (after snap replacement) snap ∧
      ∀ index,
        let s := call IndexRead.unfolded (Receipt.joined snap.pair) true (uv seed) index
        Loaded (words IndexRead.unfolded) s.mem (uv IndexRead.unfolded.base) ∧
          SafeReturn IndexRead.unfolded s miss (after snap replacement) (places (Receipt.joined snap.pair)) :=
  pair Images.scaled Images.separate (by decide) (by decide) keys (one saved offer)
    _ replacement (firstPublication keys saved offer yes) shape

-- Exercise the premises on the public two-row example in Ultra's
-- receipts/ReceiptCases.lean. This is an executable check, separate
-- from the universal conditional theorem.
def acceptedInput : Bool := Id.run do
  let tableBytes := ByteArray.mk (#[2,64,0,0] ++ Array.replicate 1020 0)
  let word := fun b => ByteArray.mk #[b,0,0,0]
  let header := word 1 ++ ByteArray.mk #[0,1,0,0] ++ word 2 ++ word 4 ++ word 0
  let req : Observe.Request := ⟨tableBytes,header ++ ByteArray.mk #[0,0,0,1]⟩
  let row := fun a => ByteArray.mk (#[a] ++ Array.replicate 31 0)
  let data := row 3 ++ row 2 ++ row 2 ++ row 0
  let some ok := Delta.certify {} req data | return false
  let saved := Delta.Saved.mk _ _ ok
  let keys : Receipt.Tickets := fun _ => ⟨req,0,1025⟩
  let offer : Receipt.Offer := ⟨1,⟨0,2⟩,some data,Publication.splitPair 2 data⟩
  let reply := Receipt.reply saved keys offer
  let store := (Owned.execute keys (one saved offer)).storage
  let snap := Owned.proposed initial reply
  let done := after snap Owned.blank
  return OwnerGate.native (Owned.visible initial) reply == 1 &&
    (Receipt.joined reply.pair).size == 128 && store.root == some 0 &&
    (both snap).names 0 == [seed+1,seed] && done.names 0 == [seed+1] &&
    done.heap.root == none && done.heap.held 0 == 1 && done.retiredIds == [seed]

#guard acceptedInput
#print axioms acceptedPair
#print axioms refusedSafe
#print axioms safe
end ReaderISA.Sample
