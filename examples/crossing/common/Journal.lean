-- @ref LLP 0049.017.014#replaying-effects
import Transport

namespace Journal
open Route

abbrev Memory := Word → Word

-- Little endian, four-byte cell starts. Never infer byte ownership
-- or alignment from equality of the resulting maps.
def put (m : Memory) (a v : Word) : Memory := fun i => if i = a then v else m i
def pair (m : Memory) (a : Word) := low (m a) ||| (low (m (a+4)) <<< 32)

structure Write where
  address : Word
  value : Word
  wide : Bool
  deriving DecidableEq

def Write.apply (w : Write) (m : Memory) : Memory :=
  let next := put m w.address (low w.value)
  if w.wide then put next (w.address+4) (low (w.value >>> 32)) else next

def Write.cells (w : Write) : List Word :=
  if w.wide then [w.address,w.address+4] else [w.address]

-- The callee sees the BL link in x30. Its contract supplies the
-- returning state and its declared writes, in program order. Calls
-- are explicit boundaries. They do not certify the callee's body.
abbrev Call := Int → State → Memory → Option (State × List Write)

inductive Event where
  | read (address value : Word) (wide : Bool)
  | write (w : Write)
  | call (target : Int) (entry : State) (changes : List Write)

def Event.apply (e : Event) (m : Memory) : Memory :=
  match e with
  | .read .. => m
  | .write w => w.apply m
  | .call _ _ changes => changes.foldl (fun mem w => w.apply mem) m

def Event.cells : Event → List Word
  | .read .. => []
  | .write w => w.cells
  | .call _ _ ws => ws.flatMap Write.cells

abbrev History := List Event

-- The most recent event is at the head, so this is a right fold.
def replay (m : Memory) (l : History) := l.foldr Event.apply m

inductive Stop where
  | exit (pc : Nat)
  | back (link : Word)
  deriving DecidableEq

structure Answer (σ : Type) where
  state : State
  stop : Stop
  data : σ

def Answer.map {σ τ : Type} (f : σ → τ) (y : Answer σ) : Answer τ :=
  ⟨y.state,y.stop,f y.data⟩

-- A requested byte is neither a successful load nor a branch.
def policy {σ : Type} (get : σ → Memory) (add : Event → σ → σ)
    (call : Call) (exits : List Nat) : Policy σ (Answer σ) where
  fetch := extended
  exits := exits
  load a l :=
    let v := low (get l a)
    some (v,add (.read a v false) l)
  store a v l := some (add (.write ⟨a,v,false⟩) l)
  load64 a l :=
    let v := pair (get l) a
    some (v,add (.read a v true) l)
  store64 a v l := some (add (.write ⟨a,v,true⟩) l)
  call dest link s l := do
    let entry := s.set 30 link
    let (t,ws) ← call dest entry (get l)
    return (t,add (.call dest entry ws) l)
  obs s l act := match act with
    | .exit pc => some ⟨s,.exit pc,l⟩
    | .read .. => none
  done s l link := some ⟨s,.back link,l⟩

def record (m : Memory) := policy (replay m) List.cons
def direct := policy id Event.apply

theorem transfer (m : Memory) (c : Call) (stops : List Nat) :
    Transport (record m c stops) (direct c stops) (replay m) (Answer.map (replay m)) := by
  refine ⟨rfl,rfl,fun _ => rfl,?_,fun _ _ _ => rfl,?_,fun _ _ => rfl,fun _ _ => rfl,fun _ _ => rfl,
    fun _ _ _ => rfl,fun _ _ _ => rfl,fun _ _ _ => rfl⟩
  · intro s l a;cases a <;> rfl
  intro dest link s l
  simp only [record,direct,policy,id_eq]
  cases c dest (s.set 30 link) (replay m l) with
  | none => rfl
  | some p => cases p; rfl

theorem Write.frame (w : Write) (m : Memory) {a} (miss : a ∉ w.cells) :
    w.apply m a = m a := by
  cases w with
  | mk b v wide =>
    cases wide <;> simp [cells] at miss <;> simp [apply,put,miss]

theorem Event.frame (e : Event) (m : Memory) {a} (miss : a ∉ e.cells) :
    e.apply m a = m a := by
  cases e with
  | read => rfl
  | write w => exact w.frame m miss
  | call _ _ ws =>
    simp only [cells,apply] at *
    induction ws generalizing m with
    | nil => rfl
    | cons w ws ih =>
      simp only [List.flatMap_cons,List.mem_append,not_or] at miss
      exact (ih _ miss.2).trans (w.frame m miss.1)

theorem frame (m : Memory) (l : History) {a} (miss : a ∉ l.flatMap Event.cells) :
    replay m l a = m a := by
  induction l with
  | nil => rfl
  | cons e l ih =>
    simp only [List.flatMap_cons,List.mem_append,not_or] at miss
    exact (e.frame (replay m l) miss.1).trans (ih miss.2)

structure Job where
  code : Code
  stops : List Nat
  fuel : Nat
  pc : Int

def trace (j : Job) (c : Call) (s : State) (m : Memory) :=
  execute j.code (record m c j.stops) j.fuel j.pc s []

def run (j : Job) (c : Call) (s : State) (m : Memory) :=
  execute j.code (direct c j.stops) j.fuel j.pc s m

theorem project (j : Job) (c : Call) (s : State) (m : Memory) :
    run j c s m = (trace j c s m).map (Answer.map (replay m)) :=
  (transfer m c j.stops).run _ _ _ _ []

def Result (j : Job) (c : Call) (s : State) (m : Memory) (y : Answer History) :=
  trace j c s m = some y ∧ run j c s m = some (y.map (replay m)) ∧
    ∀ a, a ∉ y.data.flatMap Event.cells → replay m y.data a = m a

theorem result {j c s m y} (h : trace j c s m = some y) : Result j c s m y :=
  ⟨h,by rw [project,h]; rfl,fun _ miss => frame m y.data miss⟩

-- A separate admission condition for clients relying on aligned
-- storage. A call exposes only declared writes. The callback itself
-- can inspect memory, so this condition cannot bound callee reads.
structure Region where
  start : Nat
  bytes : Nat

def Region.fits (r : Region) (a : Word) (wide : Bool) :=
  r.start + r.bytes ≤ 2^64 ∧ a.toNat % 4 = 0 ∧ r.start ≤ a.toNat ∧
    a.toNat + (if wide then 8 else 4) ≤ r.start + r.bytes

def Event.within (r : Region) : Event → Prop
  | .read a _ wide => r.fits a wide
  | .write w => r.fits w.address w.wide
  | .call _ _ changes => ∀ w ∈ changes, r.fits w.address w.wide

def Within (r : Region) (l : History) := ∀ e ∈ l, e.within r

-- Separates the two starting cells only. Wide accesses may overlap.
theorem Region.apartCells {r : Region} {a b : Word} {x y : Bool} (left : r.fits a x)
    (right : r.fits b y) (different : a ≠ b) :
    a.toNat + 4 ≤ b.toNat ∨ b.toNat + 4 ≤ a.toNat := by
  have ne : a.toNat ≠ b.toNat := fun h => different (BitVec.eq_of_toNat_eq h)
  unfold fits at *
  omega

theorem Region.member {r : Region} {w : Write} {a : Word} (ok : r.fits w.address w.wide)
    (inside : a ∈ w.cells) : r.fits a false := by
  rcases w with ⟨b,v,wide⟩
  cases wide <;> simp [Write.cells] at inside
  · subst a; exact ok
  rcases inside with rfl|rfl
  · simp [fits] at *
    omega
  · simp [fits,BitVec.toNat_add] at *
    omega

theorem Within.writes {r : Region} {l : History} (ok : Within r l) (a : Word)
    (h : a ∈ l.flatMap Event.cells) : r.fits a false := by
  obtain ⟨e,mem,hit⟩ := List.mem_flatMap.mp h
  have grant := ok e mem
  cases e with
  | read => cases hit
  | write w => exact Region.member (w:=w) grant hit
  | call _ _ ws =>
    obtain ⟨w,inCall,cell⟩ := List.mem_flatMap.mp hit
    exact Region.member (w:=w) (grant w inCall) cell

theorem Within.unchanged {r : Region} {l : History} (ok : Within r l) (a : Word)
    (outside : ¬r.fits a false) (m : Memory) : replay m l a = m a :=
  frame m l (fun h => outside (ok.writes a h))

end Journal
