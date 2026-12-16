-- @ref LLP 0047.001#compose-a-validated-interval-with-a-field-loan
-- A projection of a partition validator, a forward or reverse walk
-- and the loop inside a record. All lengths here count u32 elements.
import LaserCheck.RegionLoan

namespace Laser.RegionInterval
open RegionBounds RegionLoan

structure Layout where
  table : Nat
  width : Nat
  reverse : Bool
  full : Bool

-- During a successful validation the two trailing words are the
-- interval endpoints. Their arithmetic is unsigned. Count, endpoint
-- and index registers must fit the ABI's u32 lengths.
def low (l : Layout) (m : Memory) (i : Nat) := load m l.table (i + (l.width-2))
def high (l : Layout) (m : Memory) (i : Nat) := load m l.table (i + (l.width-1))

def Interval (l : Layout) (m : Memory) (n i : Nat) : Prop :=
  let a := low l m i
  let b := high l m i
  2 ∣ a ∧ a ≤ b ∧ 2 ∣ b ∧ b ≤ n

-- The next accepted start must be the previous end, including on
-- empty intervals. The part grows by one whole row at a time.
inductive Prefix (l : Layout) (m : Memory) (n : Nat) : Nat → Nat → Prop where
  | empty : Prefix l m n 0 0
  | visit {i last : Nat} : Prefix l m n i last → low l m i = last →
      Interval l m n i → Prefix l m n (i+l.width) (high l m i)

theorem Prefix.even {l m n p last} (h : Prefix l m n p last) : 2 ∣ last := by
  cases h with
  | empty => exact Nat.dvd_zero _
  | visit _ _ valid => exact valid.2.2.1

theorem Prefix.walk {l m n p last} (h : Prefix l m n p last) :
    Walk l.width (Interval l m n) p := by
  induction h with
  | empty => exact .empty
  | visit _ _ valid ih => exact ih.visit valid

-- Successful block effects. Rejection and stopping transitions have
-- no continuation to a use. A restart discards both loop cursors.
inductive Phase where
  | initial | scan | checks | close | ready | rows | enter | usePair | work | commit
  deriving DecidableEq, Repr

structure State where
  phase : Phase
  i : Nat := 0
  a : Nat := 0
  b : Nat := 0
  deriving Repr, DecidableEq

def initial : State := {phase := .initial}
def row (l : Layout) (r : Nat) := if l.reverse then r-l.width else r
def next (l : Layout) (r : Nat) := if l.reverse then r else r+l.width
def remaining (l : Layout) (size r : Nat) := if l.reverse then r != 0 else r != size

-- One nontrivial step of the abstract machine. Idle edges are handled
-- separately. No predicate about the current interval is supplied.
def closed (l : Layout) : Phase := if l.full then .close else .ready

def advance (l : Layout) (m : Memory) (size n : Nat) (s : State) : Option State :=
  match s.phase with
  | .initial => some {phase := if size == 0 then closed l else .scan}
  | .scan => some {s with phase := .checks}
  | .checks =>
    let a := low l m s.i
    let b := high l m s.i
    let i := s.i + l.width
    if a != s.b || decide (b < a) || decide (n < b) || b%2 != 0 then none
    else some {phase := if i == size then closed l else .scan, i, b}
  | .close => if (!l.full || s.b == n) then some {phase := .ready} else none
  | .ready => if size == 0 then none else
      some {phase := .rows, i := if l.reverse then size else 0}
  | .rows =>
    let i := row l s.i
    some {phase := .enter, i, a := low l m i, b := high l m i}
  | .enter => some {s with phase := if s.a == s.b then .commit else .usePair}
  | .usePair => some {s with phase := .work}
  | .work => some {s with a := s.a+2, phase := if s.a+2 == s.b then .commit else .usePair}
  | .commit =>
    let i := next l s.i
    if remaining l size i then some {phase := .rows, i} else some {phase := .ready}

structure Domain (l : Layout) (size n : Nat) : Prop where
  width : 2 ≤ l.width
  rows : l.width ∣ size
  small : size < 2^32
  limit : n < 2^32

def Valid (l : Layout) (m : Memory) (size n : Nat) (s : State) : Prop :=
  let part := Prefix l m n
  let complete := ∃ last, part size last ∧ (l.full → last = n)
  let before := l.width ∣ s.i ∧ s.i < size
  let openPair := low l m s.i ≤ s.a ∧ 2 ∣ s.a ∧ s.a < s.b ∧ s.b = high l m s.i
  match s.phase with
  | .initial => True
  | .scan | .checks => part s.i s.b ∧ s.i < size
  | .close => part size s.b
  | .ready => complete
  | .rows => complete ∧ l.width ∣ s.i ∧
      (if l.reverse then 0 < s.i ∧ s.i ≤ size else s.i < size)
  | .enter => complete ∧ before ∧ s.a = low l m s.i ∧ s.b = high l m s.i
  | .usePair | .work => complete ∧ before ∧ openPair
  | .commit => complete ∧ before ∧ s.a = high l m s.i


theorem preserve {l : Layout} {m : Memory} {size n : Nat} {s t : State}
    (d : Domain l size n) (good : Valid l m size n s)
    (step : advance l m size n s = some t) : Valid l m size n t := by
  have hw := d.width
  have hm := d.rows
  obtain ⟨phase,i,a,b⟩ := s
  cases phase <;> simp only [advance, Valid, Option.some.injEq] at good step
  case initial =>
    subst t
    by_cases h : size = 0
    · subst size; cases full : l.full <;> simp [Valid,closed,full]
      · exact ⟨0,.empty⟩
      · exact .empty
    · simp [Valid,h]; exact ⟨.empty, by omega⟩
  case scan => subst t; exact good
  case checks =>
    obtain ⟨prev, inside⟩ := good
    have bound := room prev.walk.exact hm inside
    split at step
    · contradiction
    rename_i passed
    simp at passed
    obtain ⟨⟨⟨ha, ho⟩, hn⟩, he⟩ := passed
    have now := prev.visit ha ⟨ha.symm ▸ prev.even, ho,Nat.dvd_of_mod_eq_zero he, hn⟩
    cases step
    by_cases last : i+l.width = size
    · cases full : l.full <;> simp [Valid,last,closed,full] <;> rw [← last]
      · exact ⟨_,now⟩
      · exact now
    · simp [Valid,last]; exact ⟨now,by omega⟩
  case close =>
    split at step
    · rename_i matchEnd
      cases step
      exact ⟨b,good,by intro h; simpa [h] using matchEnd⟩
    · contradiction
  case ready =>
    split at step
    · contradiction
    rename_i ne
    cases step
    simp at ne
    cases h : l.reverse <;> simp [Valid,h]
    · exact ⟨good,by omega⟩
    · exact ⟨good,hm,by omega⟩
  case rows =>
    subst t
    obtain ⟨accepted,multiple,range⟩ := good
    suffices h : l.width ∣ row l i ∧ row l i < size from ⟨accepted,h,rfl,rfl⟩
    unfold row
    split
    · rename_i rev
      simp [rev] at range
      exact ⟨Nat.dvd_sub multiple (Nat.dvd_refl _), by omega⟩
    · rename_i fwd
      exact ⟨multiple, by simpa [fwd] using range⟩
  case enter =>
    subst t
    obtain ⟨complete,⟨multiple,inside⟩,rfl,rfl⟩ := good
    obtain ⟨_,walk,_⟩ := id complete
    obtain ⟨even,order,_,_⟩ := walk.walk.read multiple inside
    split
    · rename_i eq; exact ⟨complete,⟨multiple,inside⟩, beq_iff_eq.mp eq⟩
    · rename_i ne
      simp at ne
      exact ⟨complete,⟨multiple,inside⟩,Nat.le_refl _,even,Nat.lt_of_le_of_ne order ne,rfl⟩
  case usePair => subst t; exact good
  case work =>
    subst t
    obtain ⟨complete,⟨multiple,inside⟩,start,even,lt,rfl⟩ := good
    obtain ⟨_,walk,_⟩ := id complete
    have last := (walk.walk.read multiple inside).2.2.1
    have fit := room even last lt
    split
    · rename_i eq; exact ⟨complete,⟨multiple,inside⟩, beq_iff_eq.mp eq⟩
    · rename_i ne
      simp at ne
      exact ⟨complete,⟨multiple,inside⟩,Nat.le_trans start (Nat.le_add_right _ _), Nat.dvd_add even (Nat.dvd_refl _),Nat.lt_of_le_of_ne fit ne,rfl⟩
  case commit =>
    obtain ⟨complete,⟨multiple,inside⟩,_⟩ := good
    have fit := room multiple hm inside
    split at step
    · rename_i more
      cases step
      cases rev : l.reverse <;> simp [Valid,remaining,next,rev] at more ⊢
      · exact ⟨complete, Nat.dvd_add multiple (Nat.dvd_refl _), by omega⟩
      · exact ⟨complete,multiple,by omega,by omega⟩
    · cases step; exact complete

-- The compiler proposes a label at every instruction. Zero means no
-- path back to this reload. One is internal to a checked block. The
-- other labels contain the phase and whether this is a block boundary.
def number : Phase → Nat
  | .initial => 0 | .scan => 1 | .checks => 2 | .close => 3 | .ready => 4
  | .rows => 5 | .enter => 6 | .usePair => 7 | .work => 8 | .commit => 9

structure Plan where
  layout : Layout
  base : Nat
  items : Nat
  size : Nat
  extent : Nat
  count : Nat
  last : Nat
  cursor : Nat
  left : Nat
  right : Nat
  position : Nat
  address : Nat
  first : Nat
  limit : Nat
  edits : List Nat
  joins : List Nat
  tags : List Nat

def tag (p : Plan) (pc : Nat) := p.tags[pc]?.getD 999
def phaseAt (p : Plan) (pc : Nat) (k : Phase) := tag p pc / 2 == 1 + number k
def active (p : Plan) (pc : Nat) := tag p pc % 2 == 1
def word (code : List Nat) (pc : Nat) := code[pc]?.getD 0
def distinct (rs : List Nat) := rs.all (· < 16) && rs.eraseDups.length == rs.length

-- A word-level projection for the admitted integer register writes.
-- Compare and branch instructions do not change scalar registers.
-- A write to W destroys X. A post-indexed load also kills its base.
def writes (w : Nat) : Option (List Nat) :=
  let d := w%32
  let a := w/32%32
  let b := w/1024%32
  let top := w/2^24
  if top == 0x28 && w/2^22 == 0x28c00000/2^22 then some [d,b,a]
  else if w/2^22 == 0x29400000/2^22 then some [d,b]
  else if w/2^22 == 0xf9400000/2^22 || w/2^22 == 0xb9400000/2^22 then some [d]
  else if w/2^21 == 0xb8400000/2^21 && w/1024%4 == 1 then some [d,a]
  else if w/2^22 == 0xad400000/2^22 then some []
  else if [0x53,0x8a,0x8b,0x91,0x9a,0xaa,0xca,0xd1,0xd2,0xf1].contains top then some [d]
  else if top == 0x4e then
    if [0x4e083c00,0x4e183c00].contains (w/1024*1024) then some [d]
    else if [0x4e081c00,0x4e181c00].contains (w/1024*1024) ||
        [0x4ea01c00,0x4e201c00,0x4e601c00].contains (w/2^21*2^21 + w/1024%64*1024) then some []
    else none
  else if w/2^26 == 5 || [0x54,0x34,0x35,0xb4,0xb5,0x36,0x37,0xb6,0xb7,
      0x4f,0x6e].contains top then some []
  else if (top == 0x31 || top == 0x6b) && d == 31 then some []
  else none

def pins (p : Plan) (q : Claim) :=
  [p.base,p.items,p.size,q.base] ++ p.edits.filter (· != q.base)

def live (p : Plan) (q : Claim) (k : Phase) : List Nat :=
  pins p q ++ match k with
  | .initial => [p.extent]
  | .close => [p.last,p.extent]
  | .checks => [p.extent,p.count,p.last,p.cursor,p.left,p.right]
  | .enter | .work => [p.position,p.first,p.limit]
  | .rows | .commit => [p.position]
  | _ => []

def shifted (dst base i shift : Nat) :=
  0x8b000000 + i*65536 + shift*1024 + base*32 + dst
def inc (r delta : Nat) := 0x91000000 + 1024*delta + 33*r
def copyW (d a : Nat) := 0x53007c00 + 32*a+d
def cmp (a b : Nat) := 0x6b00001f + 32*a + 65536*b
def pair (a b base : Nat) (post : Bool) :=
  (if post then 0x28c10000 else 0x29400000) + b*1024 + base*32+a

-- Track a store address back to a unique definition in this straight
-- line of the commit phase. A join requires a fresh definition.
def addressFrom (p : Plan) (code : List Nat) (r : Nat) : Nat → Bool
  | 0 => false
  | pc+1 =>
    let w := word code pc
    if tag p pc != 20 || p.joins.contains (pc+1) then false
    else if p.edits.any (fun base => w == shifted r base p.position 3) then true
    else if w/32768 == 0xad000000/32768 then addressFrom p code r pc
    else match writes w with
      | some rs => !rs.contains r && addressFrom p code r pc
      | none => false

def neutral (p : Plan) (q : Claim) (code : List Nat) (pc : Nat) (k : Phase) : Bool :=
  let w := word code pc
  if w/32768 == 0xad000000/32768 then
    k == .commit && p.layout.width == 4 && addressFrom p code (w/32%32) pc
  else match writes w with
    | some rs => rs.all fun r => !(live p q k).contains r
    | none => false

-- The checks in a validator may be permuted. Decode operand order,
-- branch polarity and reject destination as one guarded comparison.
def branchTo (p : Plan) (code : List Nat) (pc cc : Nat) : Option Nat := do
  let w := word code pc
  guard (w/2^24 == 0x54 && w%32 == cc)
  let dest ← target 19 pc (w/32)
  guard (dest < p.tags.length)
  return dest

def guarded (p : Plan) (code : List Nat) (pc : Nat) : Nat → Option (List Nat)
  | 0 => some []
  | k+1 => do
    let w := word code pc
    if w/2^19 == 0x37000000/2^19 && w%32 == p.right then
      let to ← target 14 pc (w/32)
      guard (tag p to == 0)
      return 3 :: (← guarded p code (pc+1) k)
    let (a,b,cc,id) ←
      if w == cmp p.left p.last then some (p.left,p.last,1,0)
      else if w == cmp p.right p.left then some (p.right,p.left,3,1)
      else if w == cmp p.extent p.right then some (p.extent,p.right,3,2)
      else none
    let to ← branchTo p code (pc+1) cc
    guard (tag p to == 0 && w == cmp a b)
    return id :: (← guarded p code (pc+2) k)


def compareJump (p : Plan) (code : List Nat) (pc a b : Nat) (allowLower : Bool) : Option Nat := do
  guard (word code pc == cmp a b)
  let cc := (word code (pc+1))%32
  guard (cc == 1 || (allowLower && cc == 3))
  branchTo p code (pc+1) cc

def zeroJump (code : List Nat) (pc reg : Nat) (nonzero : Bool) : Option Nat := do
  let w := word code pc
  guard (w / 2^24 == (if nonzero then 0xb5 else 0xb4) && w%32 == reg)
  target 19 pc (w/32)

def testEven (p : Plan) (code : List Nat) (pc r k : Nat) : Bool :=
  let w := word code pc
  w / 2^19 == 0x37000000/2^19 + k && w%32 == r &&
    (target 14 pc (w/32)).any fun to => tag p to == 0

def readEnds (p : Plan) (q : Claim) (code : List Nat) (pc base x y : Nat)
    (validating : Bool) : Option Nat := do
  let wide := p.layout.width == 4
  if wide then
    let w := word code pc
    let a := w%32
    let b := w/1024%32
    let held := if validating then [p.extent,p.last,p.count] else [p.position]
    guard (w == pair a b base true && distinct ([a,b,base] ++ held ++ pins p q))
  let final := pc + (if wide then 1 else 0)
  guard (word code final == pair x y base validating)
  return final+1

-- Every macro block reports the end (exclusive) and every surviving
-- edge. All internal branches to a failing path must point into a
-- closed set from which the selected reload cannot be reached.
abbrev Exits := Nat × List (Nat × Phase)
def block (p : Plan) (q : Claim) (code : List Nat) (pc : Nat) (k : Phase) : Option Exits := do
  let l := p.layout
  let w := word code pc
  match k with
  | .initial =>
    guard (testEven p code pc p.size 0)
    if l.width == 4 then guard (testEven p code (pc+1) p.size 1)
    let atLen := pc+l.width/2
    guard (testEven p code atLen p.extent 0)
    guard (word code (atLen+1) == copyW p.size p.size)
    guard (word code (atLen+2) == copyW p.extent p.extent)
    guard (word code (atLen+3) == 0xd2800000+p.count)
    guard (word code (atLen+4) == 0xd2800000+p.last)
    guard (word code (atLen+5) == shifted p.cursor p.base p.count 0)
    let skip ← zeroJump code (atLen+6) p.size false
    return (atLen+7,[(skip,closed l),(atLen+7,.scan)])
  | .scan =>
    let endPc ← readEnds p q code pc p.cursor p.left p.right true
    return (endPc,[(endPc,.checks)])
  | .checks =>
    let guards ← guarded p code pc 4
    guard ([0,1,2,3].all guards.contains)
    let save := copyW p.last p.right
    let grow := inc p.count l.width
    let both := [word code (pc+7),word code (pc+8)]
    guard (both == [save,grow] || both == [grow,save])
    let again ← compareJump p code (pc+9) p.count p.size false
    return (pc+11,[(again,.scan),(pc+11,closed l)])
  | .close =>
    let fail ← compareJump p code pc p.last p.extent false
    guard (l.full && tag p fail == 0)
    return (pc+2,[(pc+2,.ready)])
  | .ready =>
    guard (w == (if l.reverse then copyW p.position p.size else 0xd2800000+p.position))
    let r := if l.reverse then p.position else p.size
    let stop ← zeroJump code (pc+1) r false
    guard (tag p stop == 0)
    return (pc+2,[(pc+2,.rows)])
  | .rows =>
    if l.reverse then guard (w == 0xd1000000 + l.width*1024 + 33*p.position)
    let atAdd := pc + (if l.reverse then 1 else 0)
    guard (word code atAdd == shifted p.address p.base p.position 2)
    let endPc ← readEnds p q code (atAdd+1) p.address p.first p.limit false
    return (endPc,[(endPc,.enter)])
  | .enter =>
    let first ← compareJump p code pc p.first p.limit true
    return (pc+2,[(first,.usePair),(pc+2,.commit)])
  | .usePair =>
    guard (pc+1 == q.reload && w == shifted q.cursor p.items p.first 2)
    return (pc+1,[(pc+1,.work)])
  | .work =>
    guard (w == inc p.first 2)
    let again ← compareJump p code (pc+1) p.first p.limit true
    return (pc+3,[(again,.usePair),(pc+3,.commit)])
  | .commit =>
    if l.reverse then
      let again ← zeroJump code pc p.position true
      return (pc+1,[(again,.rows),(pc+1,.ready)])
    else
      guard (w == inc p.position l.width)
      let again ← compareJump p code (pc+1) p.position p.size false
      return (pc+3,[(again,.rows),(pc+3,.ready)])

def phases := [Phase.initial,.scan,.checks,.close,.ready,.rows,.enter,.usePair,.work,.commit]

def liftAt (p : Plan) (q : Claim) (code : List Nat) (pc : Nat) (k : Phase) : Option Exits := do
  guard (phaseAt p pc k)
  if active p pc then block p q code pc k
  else
    guard ([Phase.initial,.checks,.close,.ready,.rows,.enter,.work,.commit].contains k && neutral p q code pc k)
    let edges ← successors pc (word code pc)
    return (pc+1, edges.map fun to => (to,k))

def audit (p : Plan) (q : Claim) (code : List Nat) (pc : Nat) : Bool :=
  let t := tag p pc
  if t == 0 then (successors pc (word code pc)).any fun edges => edges.all fun to => tag p to == 0
  else if t == 1 then true
  else
    let k := phases[t/2-1]?.getD .initial
    (liftAt p q code pc k).any fun (stop,edges) =>
      stop ≤ code.length &&
      (List.range (stop-pc-1)).all (fun i => tag p (pc+1+i) == 1) &&
      edges.all fun (to,dest) =>
        (to == pc+1 || tag p to == 0 || p.joins.contains to) &&
        (to != q.reload || (k == .usePair && active p pc)) &&
        (phaseAt p to dest || (tag p to == 0 &&
          (!active p pc || (k == .commit && dest == .ready))))

def verified (p : Plan) (s : Scan) (q : Claim) (code : List Nat) : Bool :=
  let l := p.layout
  let fixed := pins p q
  (l.width == 2 || l.width == 4) && l.table != q.source && l.table != q.target &&
  s.stride == 2 && q.lane == 0 && s.lengthReg == p.extent &&
  (s.group == 1 || (s.group == l.width && p.size == s.cap)) &&
  distinct ([p.count,p.last,p.cursor,p.left,p.right,p.extent] ++ fixed) &&
  distinct ([p.position,p.address,p.first,p.limit] ++ fixed) &&
  distinct ([p.position,q.cursor,p.first,p.limit] ++ fixed) &&
  p.tags.length == code.length && phaseAt p 0 .initial && phaseAt p q.reload .work &&
  tag p (q.reload-1) == 17 && (List.range code.length).all (audit p q code)


-- A path supplies only block addresses. Live state and all computed
-- indices come from the words and the input. In particular the caller
-- cannot supply either a row index or an edge index.
def execute (p : Plan) (q : Claim) (code : List Nat) (m : Memory) (size n : Nat)
    (pc : Nat) (s : State) : List Nat → Option State
  | [] => if pc == q.reload && s.phase == .work then some s else none
  | to :: rest =>
    match liftAt p q code pc s.phase with
    | none => none
    | some (_,edges) =>
      match (if active p pc then advance p.layout m size n s else some s) with
      | none => none
      | some t => if edges.contains (to,t.phase) then execute p q code m size n to t rest else none

theorem stable {p q code m size n pc s t route}
    (d : Domain p.layout size n) (inv : Valid p.layout m size n s)
    (run : execute p q code m size n pc s route = some t) :
    Valid p.layout m size n t ∧ t.phase = .work := by
  induction route generalizing pc s with
  | nil =>
    simp only [execute] at run
    split at run
    · rename_i reached
      cases run
      exact ⟨inv, by simpa using (Bool.and_eq_true_iff.mp reached).2⟩
    · contradiction
  | cons x xs ih =>
    simp only [execute] at run
    cases h : liftAt p q code pc s.phase with
    | none => simp [h] at run
    | some pair =>
      obtain ⟨stop,edges⟩ := pair
      simp only [h] at run
      by_cases activeStep : active p pc
      · cases nextStep : advance p.layout m size n s with
        | none => simp [activeStep,nextStep] at run
        | some v =>
          simp only [activeStep,ite_true,nextStep] at run
          split at run
          · exact ih (preserve d inv nextStep) run
          · contradiction
      · simp [activeStep] at run
        exact ih inv run.2

-- Explicit storage and ABI facts remain. The integer projection
-- includes the successful preheader bit tests for both lengths.
def run (p : Plan) (q : Claim) (code : List Nat) (m : Memory) (size n : Nat)
    (route : List Nat) : Option State :=
  if size % p.layout.width == 0 && n%2 == 0 then
    execute p q code m size n 0 initial route
  else none

-- Project to the participating views. For the frame lemma, keep the
-- final contents of all other views on both sides. Disjoint writes
-- to a second edit are observable elsewhere in K and unconstrained here.
def before (p : Plan) (q : Claim) (start now : Memory) : Memory :=
  fun k => if k = p.layout.table ∨ k = q.source ∨ k = q.target then start k else now k

structure Input (p : Plan) (s : Scan) (q : Claim) (code : List Nat)
    (start now : Memory) (size extent cap : Nat) : Prop where
  tableSmall : size < 2^32
  inputSmall : extent < 2^32
  capSmall : cap < 2^32
  sameLength : s.group ≠ 1 → cap = size
  path : Path s code (load start q.source) cap extent q.reload
  edits : Updates q.target (cap*q.width) (before p q start now) now

def Conclusion (p : Plan) (_s : Scan) (q : Claim) (code : List Nat)
    (start now : Memory) (size extent cap : Nat) (t : State) : Prop :=
  (∃ last, Prefix p.layout start extent size last ∧ (p.layout.full → last = extent)) ∧
  t.i + p.layout.width ≤ size ∧
  low p.layout now t.i ≤ t.a ∧ 2 ∣ t.a ∧
  t.a + 2 ≤ high p.layout now t.i ∧ high p.layout now t.i ≤ extent ∧
  ∃ bytes, endpoint q code now t.a = some bytes ∧ bytes ≤ cap*q.width

theorem compose {p : Plan} {s : Scan} {q : Claim} {code cold} (h : Checked s q cold code)
    (minWidth : 2 ≤ p.layout.width) (apart : p.layout.table ≠ q.target)
    (stride : s.stride = 2) (lane : q.lane = 0)
    (group : s.group = 1 ∨ s.group = p.layout.width)
    {start now : Memory} {size extent cap route t}
    (input : Input p s q code start now size extent cap)
    (trace : run p q code start size extent route = some t) :
    Conclusion p s q code start now size extent cap t := by
  unfold run at trace
  split at trace
  · rename_i lengths
    simp at lengths
    have hm := Nat.dvd_of_mod_eq_zero lengths.1
    have domain : Domain p.layout size extent :=
      ⟨minWidth,hm,input.tableSmall,input.inputSmall⟩
    obtain ⟨inv,phase⟩ := stable domain (by trivial : Valid p.layout start size extent initial) trace
    simp only [Valid,phase] at inv
    obtain ⟨complete,⟨aligned,inside⟩,le,even,lt,hi⟩ := inv
    obtain ⟨_,rows,_⟩ := id complete
    obtain ⟨_,_,endEven,bound⟩ := rows.walk.read aligned inside
    rw [hi] at lt
    have pair := room even endEven lt
    have same := frame input.edits apart
    simp [before] at same
    have unchanged : load (before p q start now) q.source = load start q.source := by
      funext i; simp [load,before]
    have eq : load now p.layout.table = load start p.layout.table := by
      funext i; simp [load,same]
    have groups : s.group ∣ cap := by
      by_cases one : s.group = 1
      · rw [one]; exact Nat.one_dvd _
      · rw [input.sameLength one,group.resolve_left one]; exact hm
    have req : Assumptions s q code (before p q start now) now extent cap t.a :=
      ⟨by rw [unchanged]; exact input.path, by rw [stride]; exact Nat.dvd_of_mod_eq_zero lengths.2,
        groups,input.edits,by omega,by simpa [stride,lane]⟩
    unfold Conclusion low high
    rw [eq]
    exact ⟨complete,room aligned hm inside,le,even,pair,bound,h.bound req⟩
  · contradiction

-- A concrete projected example with two records in one nonempty
-- interval. It is separate from the checks on actual executions.
def exampleMem (p : Plan) : Memory :=
  fun key byte => if key == p.layout.table && byte == 4*(p.layout.width-1) then 4 else 0

structure Result (p : Plan) (s : Scan) (q : Claim) (code : List Nat) : Prop where
  decoded : verified p s q code
  examplePath : ∃ path t, run p q code (exampleMem p) p.layout.width 4 path = some t
  safe : ∀ {start now size n cap route t}, Input p s q code start now size n cap →
    run p q code start size n route = some t →
    Conclusion p s q code start now size n cap t

end Laser.RegionInterval
