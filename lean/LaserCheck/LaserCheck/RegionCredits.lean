-- @ref LLP 0046.044#check-an-exact-body-at-entry
-- The graph is finite, the counters natural and each budget separate.
-- No execution sample, portable return value or heap data enters the proof.
import Std

namespace Laser.RegionCredits

-- Register 16 means "none". An edge grants knowledge only for the
-- counter whose nonzero value the branch establishes on that edge.
abbrev Edge := Nat × Nat
structure Step where
  dec : Nat
  cursor : Nat
  low : Int
  high : Int
  move : Int
  edges : List Edge
  deriving DecidableEq, Repr

structure Site where
  op : Step
  positive : List Nat
  deriving Repr

-- Each pointer gets a budget below and above the current position.
-- Budget 32 counts issued instructions, including the final return.
def need (key : Nat) (s : Step) : Int :=
  if key = 32 then 1 else if key = 2*s.cursor then s.low
  else if key = 2*s.cursor+1 then s.high else 0

def spend (key : Nat) (s : Step) : Int :=
  if key = 32 then 1 else if key = 2*s.cursor then -s.move
  else if key = 2*s.cursor+1 then s.move else 0

abbrev Counts := Nat → Nat
abbrev Rates := List (Nat × Nat)
structure Budget where
  key : Nat
  rates : Rates
  margin : List Int
  released : List Nat

def potential (c : Counts) : Rates → Nat
  | [] => 0
  | (r,k)::rs => c r * k + potential c rs

def unit (r : Nat) : Counts := fun j => if j = r then 1 else 0
def debit (c : Counts) (r : Nat) : Counts := fun j => c j - unit r j
def floorAt (s : Site) : Counts := fun j => if j ∈ s.positive then 1 else 0

theorem monotone {c d : Counts} (h : ∀ j, c j ≤ d j) (rs : Rates) :
    potential c rs ≤ potential d rs := by
  induction rs with
  | nil => exact Nat.le_refl _
  | cons x xs ih => exact Nat.add_le_add (Nat.mul_le_mul_right _ (h x.1)) ih

theorem debit_cost (c : Counts) (r : Nat) (rs : Rates) (h : 0 < c r) :
    potential (debit c r) rs + potential (unit r) rs = potential c rs := by
  induction rs with
  | nil => rfl
  | cons x xs ih =>
    obtain ⟨j,k⟩ := x
    have hc : debit c r j + unit r j = c j := by
      unfold debit unit
      split <;> rename_i hj
      · subst j; omega
      · simp
    have hm := congrArg (· * k) hc
    rw [Nat.add_mul] at hm
    simp only [potential]
    omega

def Budget.bias (b : Budget) (pc : Nat) := b.margin.getD pc 0
def Budget.ask (b : Budget) (pc : Nat) (c : Counts) : Int :=
  if b.released.contains pc then 0 else (potential c b.rates : Int) + b.bias pc

theorem askFloor (b : Budget) (pc : Nat) (s : Site) (c : Counts)
    (kept : ∀ j ∈ s.positive, 0 < c j) : b.ask pc (floorAt s) ≤ b.ask pc c := by
  have grow := monotone (c:=floorAt s) (d:=c) (by
    intro j
    unfold floorAt
    split
    · exact kept j ‹_›
    · exact Nat.zero_le _) b.rates
  unfold Budget.ask
  split <;> omega

def okAt (code : List Site) (b : Budget) (pc : Nat) (s : Site) : Bool :=
  let r := s.op.dec
  (r == 16 || s.positive.contains r) &&
  decide (need b.key s.op ≤ b.ask pc (floorAt s)) &&
  s.op.edges.all fun (to,gain) =>
    match code[to]? with
    | none => false
    | some next =>
      next.positive.all (fun j => j == gain || (j != r && s.positive.contains j)) &&
      (if b.released.contains to then
         decide (spend b.key s.op ≤ b.ask pc (floorAt s))
       else !b.released.contains pc && decide (spend b.key s.op + b.bias to ≤
         b.bias pc + (potential (unit r) b.rates : Int)))

def verified (code : List Site) (b : Budget) : Bool :=
  b.margin.length == code.length &&
  (List.range code.length).all fun pc =>
    code[pc]?.any fun s => okAt code b pc s

-- The overapproximation allows arbitrary branch outcomes except
-- that a nonzero witness must be true after the step. The dummy
-- counter at 16 is ignored. Debit saturates, even on malformed code:
-- the theorem proves the precondition for ordinary subtraction.
inductive Visit (code : List Site) (key : Nat) (start : Counts) :
    Nat → Counts → Int → Prop where
  | entry : Visit code key start 0 start 0
  | next {pc c used s to gain} :
      Visit code key start pc c used →
      code[pc]? = some s → (to,gain) ∈ s.op.edges →
      (gain ≠ 16 → 0 < debit c s.op.dec gain) →
      Visit code key start to (debit c s.op.dec) (used + spend key s.op)

def Holds (s : Site) (c : Counts) := ∀ j ∈ s.positive, 0 < c j

def Ready (code : List Site) (b : Budget) : Bool :=
  (code[0]?.any fun s => s.positive.isEmpty) &&
  b.rates.all (fun x => x.1 < 16) &&
  code.all (fun s => s.positive.all (· < 16)) && verified code b

theorem inspect {code b pc s} (v : verified code b)
    (here : code[pc]? = some s) : okAt code b pc s := by
  have len := List.getElem?_eq_some_iff.mp here
  have chk := List.all_eq_true.mp (Bool.and_eq_true_iff.mp v).2 pc
    (List.mem_range.mpr len.choose)
  simpa [here] using chk

theorem preserved {code b start pc c used} (ready : Ready code b)
    (visited : Visit code b.key start pc c used) :
    ∃ s, code[pc]? = some s ∧ Holds s c ∧ used + b.ask pc c ≤ b.ask 0 start := by
  simp only [Ready, Bool.and_eq_true] at ready
  obtain ⟨⟨⟨first,rates⟩,small⟩,valid⟩ := ready
  generalize hk : b.key = key at visited
  induction visited with
  | entry =>
    cases here : code[0]? with
    | none => simp [here] at first
    | some s =>
      simp [here] at first
      exact ⟨s,rfl,by simp [Holds,first],by simp⟩
  | @next pc c used s to gain _ here e pos ih =>
    subst key
    obtain ⟨t,atT,kept,bound⟩ := ih
    rw [here] at atT
    cases atT
    have chk := inspect valid here
    simp only [okAt, Bool.and_eq_true, Bool.or_eq_true, beq_iff_eq] at chk
    have follow := List.all_eq_true.mp chk.2 _ e
    cases dest : code[to]? with
    | none => simp [dest] at follow
    | some d =>
      simp only [dest,Bool.and_eq_true] at follow
      refine ⟨d,rfl,?_,?_⟩
      · intro j mem
        have js := List.all_eq_true.mp (List.all_eq_true.mp small
          d (List.mem_of_getElem? dest)) j mem
        have keep := List.all_eq_true.mp follow.1 j mem
        simp only [Bool.or_eq_true, Bool.and_eq_true, beq_iff_eq, bne_iff_ne,
          List.contains_iff_mem] at keep
        rcases keep with same | ⟨ne,old⟩
        · subst gain
          exact pos (by simp at js; omega)
        · simpa [debit,unit,ne] using kept j old
      · have paid : potential (debit c s.op.dec) b.rates +
            potential (unit s.op.dec) b.rates = potential c b.rates := by
          rcases chk.1.1 with absent | taken
          · rw [absent]
            clear follow
            generalize b.rates = rs at rates ⊢
            induction rs with
            | nil => rfl
            | cons item rest rec =>
              obtain ⟨j,k⟩ := item
              simp at rates
              have ne : j ≠ 16 := by omega
              simp only [potential]
              have dp : debit c 16 j = c j := by simp [debit,unit,ne]
              have z : unit 16 j = 0 := by simp [unit,ne]
              rw [dp,z,Nat.zero_mul]
              specialize rec (by simpa using rates.2)
              omega
          · exact debit_cost c _ _ (kept _ (List.contains_iff_mem.mp taken))
        have adj := follow.2
        by_cases ends : b.released.contains to = true
        · simp only [ends, ite_true,decide_eq_true_eq] at adj
          have grow := askFloor b pc s c kept
          rw [Budget.ask, ite_eq_left ends]
          omega
        · simp only [ite_eq_right ends, Bool.and_eq_true,decide_eq_true_eq] at adj
          rw [Budget.ask, ite_eq_right ends]
          have live : ¬b.released.contains pc = true := by
            intro ep
            have h := adj.1
            rw [ep] at h
            contradiction
          rw [Budget.ask, ite_eq_right live] at bound
          omega

theorem safe {code b start pc c used s} (ready : Ready code b)
    (visit : Visit code b.key start pc c used) (here : code[pc]? = some s) :
    (s.op.dec ≠ 16 → 0 < c s.op.dec) ∧
    used + need b.key s.op ≤ b.ask 0 start := by
  obtain ⟨t,ht,kept,bound⟩ := preserved ready visit
  rw [here] at ht
  cases ht
  have chk := (Bool.and_eq_true_iff.mp (inspect (Bool.and_eq_true_iff.mp ready).2 here)).1
  simp only [Bool.and_eq_true, Bool.or_eq_true, beq_iff_eq,List.contains_iff_mem,decide_eq_true_eq] at chk
  have grow := askFloor b pc s c kept
  constructor
  · exact fun h => kept _ (chk.1.resolve_left h)
  · have low := chk.2
    omega

end Laser.RegionCredits

namespace Laser.RegionCredits

-- Word checker for the streaming subset of the private Arm64 leaf ABI.
-- Only cursor, counter and control effects enter the projection. A data
-- operation can yield any value. No predicate is learned from data flags.
structure Clock where
  reg : Nat
  stride : Nat
  init : Nat
  mask : Nat
  stop : Nat

-- @ref LLP 0046.044.001#exact-indexed-access — the private ABI
-- can bind the full X count at entry. 256 is outside this graph.
def Clock.atEntry (c : Clock) := c.init == 256
def Clock.born (c : Clock) := if c.atEntry then 0 else
  c.init + (if c.mask == 0 then 1 else 3)
def Clock.live (c : Clock) (pc : Nat) := c.born ≤ pc && pc < c.stop
abbrev Bases := List (Nat × Bool)
abbrev Words := List Nat

def bits (w off n : Nat) := w / 2^off % 2^n
def signed (x n : Nat) : Int :=
  if x < 2^(n-1) then x else (x : Int) - 2^n

def dst (w : Nat) := bits w 0 5
def src (w : Nat) := bits w 5 5
def rhs (w : Nat) := bits w 16 5

def clockOK (ws : Words) (c : Clock) : Bool :=
  c.reg < 16 && (c.stride == 1 || c.stride == 2) &&
  c.born < c.stop && c.stop ≤ ws.length &&
  (if c.atEntry then c.stride == 1 && c.mask == 0 else
   ws[c.init]? == some (0x53007c00 + 33*c.reg) &&
  (c.mask == 0 || (c.mask < 65536 &&
    let v := ws.getD (c.init+1) 0
    dst v < 16 && dst v != c.reg &&
    v == 0xd2800000 + c.mask*32 + dst v &&
    ws[c.init+2]? == some (0x8a000000 + 33*c.reg + dst v*65536))))

def scalar (w : Nat) : Bool :=
  (w / 0x200000 == 0xd2800000 / 0x200000) ||
  [0x91000000,0xd1000000,0xf1000000].contains (w &&& 0xffc00000) ||
  (w &&& 0xffe0fc00 == 0x53007c00) ||
  [0x9ac02000,0xaa000000,0x8a000000,0x8a200000,0xca000000].contains (w &&& 0xffe0fc00) ||
  (w &&& 0xffe00000 == 0x8b000000) ||
  [0x4e083c00,0x4e183c00].contains (w &&& 0xfffffc00)

def vec (r : Nat) := r < 8 || r ≥ 16

def plain (w : Nat) : Bool :=
  w &&& 0xffe0fc1f == 0x6b00001f ||
  w &&& 0xffc0001f == 0x3100001f ||
  (vec (dst w) && (w &&& 0xfff8fc00 == 0x4f00e400 ||
    [0x4e201c00,0x4e601c00,0x4ea01c00,0x6e201c00].contains (w &&& 0xffe0fc00)))

def debitAt (cs : List Clock) (pc w : Nat) :=
  if cs.any (fun c => c.live pc &&
    w &&& 0xdfffffff == 0xd1000000 + c.stride*1024 + 33*c.reg)
  then dst w else 16

def freeReg (bs : Bases) (cs : List Clock) (pc r : Nat) :=
  !(bs.any (·.1 == r)) && !(cs.any fun c => c.reg == r && pc < c.stop)

def reads (w : Nat) := bits w 22 1 == 1

-- @ref LLP 0046.044.001#exact-indexed-access
-- The frame checker supplies a fixed address and W length and checks
-- that count*bytes fits. Register numbers for vectors are a separate bank.
structure Table where
  root : Nat
  cap : Nat
  bytes : Nat
  deriving DecidableEq

inductive Fact where
  | narrow (r : Nat)
  | compared (r cap : Nat)
  | below (r cap : Nat)
  | block (r : Nat) (t : Table)
  deriving DecidableEq

structure Index where
  tables : List Table
  claims : List (List Fact)

-- If an address is made with a smaller stride than the available
-- block width, the same bound holds. The closed high end is one past.
theorem blockFits {i count stride width offset size bytes : Nat}
    (below : i < count) (step : stride ≤ width) (enough : offset+size ≤ width)
    (view : count*width ≤ bytes) :
    i*stride + offset + size ≤ bytes := by
  have h := Nat.mul_le_mul_right width (Nat.succ_le_of_lt below)
  rw [Nat.succ_mul] at h
  have h' := Nat.mul_le_mul_left i step
  omega

def pairWord (w : Nat) := [0x28000000,0xa8000000,0xac000000].contains (w &&& 0xfe000000)
def vectorPair (w : Nat) := w &&& 0xfe000000 == 0xac000000
def loadDest (s : Step) (w r : Nat) :=
  s.cursor != 16 && reads w && !(vectorPair w) &&
    (r == dst w || (pairWord w && r == bits w 10 5))
def writes (s : Step) (w r : Nat) :=
  (scalar w && dst w == r) || loadDest s w r || (s.move != 0 && s.cursor == r)
def writesW (s : Step) (w r : Nat) :=
  (w &&& 0xffe0fc00 == 0x53007c00 && dst w == r) ||
  (loadDest s w r && (if pairWord w then bits w 31 1 == 0 else bits w 30 1 == 0))
def compareW (w : Nat) := w &&& 0xffe0fc1f == 0x6b00001f
def flags (w : Nat) := compareW w || w &&& 0xffc0001f == 0x3100001f ||
  w &&& 0xffc00000 == 0xf1000000
def lowerEdge (w pc to : Nat) :=
  let taken := bits w 5 19 != 1 && to != pc+1
  (w &&& 0xff00001f == 0x54000003 && taken) ||
  (w &&& 0xff00001f == 0x54000002 && bits w 5 19 != 1 && to == pc+1)

def scaled (w : Nat) := w &&& 0xffe00000 == 0x8b000000
def matchesTable (w : Nat) (t : Table) :=
  scaled w && src w == t.root && 2^(bits w 10 6) ≤ t.bytes

structure Arc where
  pc : Nat
  w : Nat
  s : Step
  to : Nat

-- Work backwards one instruction for each proposed fact. An address
-- survives an index replacement. A pending comparison cannot do so.
def prior (tabs : List Table) (e : Arc) (f : Fact) : Option (List Fact) :=
  let w := e.w
  let changed := writes e.s w
  let retain := fun r => if changed r then none else some [f]
  match f with
  | .narrow r => if writesW e.s w r then some [] else retain r
  | .compared r k =>
    if compareW w && src w == r && rhs w == k then some []
    else if flags w || changed k then none else retain r
  | .below r k => if changed k then none else retain r
  | .block r t =>
    if dst w == r && r != rhs w && tabs.contains t && matchesTable w t then
      some [.narrow (rhs w),.below (rhs w) t.cap]
    else retain r

-- A second independent comparison can establish another bound while
-- preserving the first. The witness may choose either derivation.
def support (tabs : List Table) (e : Arc) (f : Fact) : List (List Fact) :=
  let old := (prior tabs e f).toList
  match f with
  | .below r k => if lowerEdge e.w e.pc e.to then [.compared r k] :: old else old
  | _ => old

-- Each proof must work on every predecessor, including the first
-- entry to a loop. The path is newest edge first.
inductive Justified (tabs : List Table) : List Arc → Fact → Prop where
  | push {e path f needs} :
      needs ∈ support tabs e f →
      (∀ x ∈ needs, Justified tabs path x) → Justified tabs (e::path) f

inductive Walk (ws : Words) (code : List Site) : Nat → List Arc → Prop where
  | start : Walk ws code 0 []
  | next {pc path s to gain} :
      Walk ws code pc path → code[pc]? = some s → (to,gain) ∈ s.op.edges →
      Walk ws code to (⟨pc,ws.getD pc 0,s.op,to⟩ :: path)

def Index.atPC (ix : Index) (pc : Nat) := ix.claims.getD pc []

def indexedEdges (ws : Words) (code : List Site) (ix : Index) : Bool :=
  (ix.atPC 0).isEmpty &&
  (List.range code.length).all fun pc =>
    code[pc]?.any fun s =>
      s.op.edges.all fun (to,_) =>
        (ix.atPC to).all fun f =>
          (support ix.tables ⟨pc,ws.getD pc 0,s.op,to⟩ f).any fun needs =>
            needs.all (ix.atPC pc).contains

theorem onPath {ws code ix pc path} (checked : indexedEdges ws code ix)
    (walk : Walk ws code pc path) : ∀ f ∈ ix.atPC pc, Justified ix.tables path f := by
  unfold indexedEdges at checked
  obtain ⟨entry,edges⟩ := Bool.and_eq_true_iff.mp checked
  induction walk with
  | start => simp_all only [List.isEmpty_iff, List.not_mem_nil, false_implies, implies_true]
  | @next pc path s to gain _ here branch ih =>
    intro f hf
    have bound := List.getElem?_eq_some_iff.mp here
    have h := List.all_eq_true.mp edges pc (List.mem_range.mpr bound.choose)
    simp only [here,Option.any_some] at h
    have found := List.all_eq_true.mp (List.all_eq_true.mp h _ branch) f hf
    obtain ⟨needs,derivation,holds⟩ := List.any_eq_true.mp found
    exact .push derivation fun x hx =>
      ih x (List.contains_iff_mem.mp (List.all_eq_true.mp holds x hx))

def allowsBlock (bs : Bases) (fs : List Fact) (w : Nat) (s : Step) : Bool :=
  fs.any fun f => match f with
    | .block r t =>
      r == src w && s.low == 0 && s.move == 0 && 0 ≤ s.high && s.high ≤ (t.bytes : Int) &&
      (if pairWord w then bits w 23 2 == 2 else bits w 24 1 == 1) &&
      bs.any (fun b => b.1 == t.root && (reads w || b.2))
    | _ => false

-- A checked fixed-offset access carries a path derivation and edit
-- permission. Interpret its checked high endpoint for any concrete
-- index, length and shift satisfying the table premises.
def Covered (bs : Bases) (ix : Index) (path : List Arc) (w : Nat) (s : Step) : Prop :=
  ∃ t, Justified ix.tables path (.block (src w) t) ∧
    bs.any (fun b => b.1 == t.root && (reads w || b.2)) ∧ s.low = 0 ∧ s.move = 0 ∧ 0 ≤ s.high ∧
    ∀ i n stride bytes : Nat, i < n → stride ≤ t.bytes → n*t.bytes ≤ bytes →
      i*stride + s.high.toNat ≤ bytes

theorem coverAt {ws code ix pc path bs w s} (checked : indexedEdges ws code ix)
    (walk : Walk ws code pc path) (ok : allowsBlock bs (ix.atPC pc) w s) :
    Covered bs ix path w s := by
  obtain ⟨f,mem,chosen⟩ := List.any_eq_true.mp ok
  cases f with
  | block r t =>
    simp only [Bool.and_eq_true,beq_iff_eq,decide_eq_true_eq] at chosen
    obtain ⟨⟨⟨⟨⟨⟨eq,lo⟩,step⟩,nonneg⟩,hi⟩,_⟩,root⟩ := chosen
    subst r
    refine ⟨t,onPath checked walk _ mem,root,lo,step,nonneg,?_⟩
    intro i n stride bytes index scale extent
    have full := blockFits (offset:=0) (size:=s.high.toNat) index scale (by omega) extent
    simpa using full
  | _ => contradiction

def indexOK (bs : Bases) (ix : Index) (pc w : Nat) (s : Step) : Bool :=
  let fs := ix.atPC pc
  ix.tables.all (fun t => !(writes s w t.cap) && !(writes s w t.root)) &&
  -- A computed address is checked at formation, even without a use.
  (if scaled w && bs.any (·.1 == src w) then
    dst w != rhs w && fs.contains (.narrow (rhs w)) && ix.tables.any (fun t =>
      matchesTable w t && fs.contains (.below (rhs w) t.cap))
   else true)

-- Check both the accessed interval and the updated pointer, even
-- for a post-index stride larger than the accessed data.
def transfer (bs : Bases) (cs : List Clock) (pc w : Nat) (s : Step)
    (fs : List Fact := []) : Bool :=
  let pair := pairWord w
  let wide := vectorPair w
  let bytes : Int :=
    if pair then (if wide then 16 else if bits w 31 1 == 0 then 4 else 8)
    else if bits w 31 1 == 0 then 1 else if bits w 30 1 == 0 then 4 else 8
  let fixed := bits w 24 1 == 1
  let mode := if pair then bits w 23 2 else if fixed then 2 else bits w 10 2
  let delta := if pair then bytes * signed (bits w 15 7) 7
    else if fixed then bytes * bits w 10 12 else signed (bits w 12 9) 9
  let off := if mode == 1 then 0 else delta
  let move := if mode == 2 then 0 else delta
  let b := bits w 10 5
  (pair || ([0x38000000,0xb8000000,0xf8000000].contains (w &&& 0xfe800000) &&
    (fixed || (bits w 21 1 == 0 && mode != 2)))) &&
  mode != 0 && (bs.any (fun p => p.1 == src w && (reads w || p.2)) || allowsBlock bs fs w s) &&
  (!pair || !reads w || b != dst w) &&
  (if wide then vec (dst w) && vec b else
    dst w < 16 && (!pair || b < 16) &&
    (mode == 2 || (dst w != src w && (!pair || b != src w))) &&
    (!reads w || (freeReg bs cs pc (dst w) && (!pair || freeReg bs cs pc b)))) &&
  s.cursor == src w && s.low == max 0 (max (-off) (-move)) &&
  s.high == max 0 (max (off + (if pair then 2 else 1) * bytes) move) &&
  s.move == move

def clear (s : Step) := s.cursor == 16 && s.low == 0 && s.high == 0 && s.move == 0

def targets (ws : Words) (cs : List Clock) (pc w : Nat) (s : Step) : Bool :=
  let cb := w &&& 0x7e000000 == 0x34000000
  let tb := w &&& 0x7e000000 == 0x36000000
  let cc := w &&& 0xff00001c == 0x54000000
  let br := w &&& 0xfc000000 == 0x14000000
  let ret := w == 0xd65f03c0
  if ret then s.edges == [] else
  if !(cb || tb || cc || br) then s.edges == [(pc+1,16)] else
  let n := if br then 26 else if tb then 14 else 19
  let to := (pc : Int) + signed (bits w (if br then 0 else 5) n) n
  let prev := ws.getD (pc-1) 0
  let grant := if cb && cs.any (fun c => c.reg == dst w && c.live pc) then dst w
    else if cc && dst w < 2 && pc > 0 && bits prev 29 1 == 1
      then debitAt cs (pc-1) prev else 16
  let zero := (if cc then dst w else bits w 24 1) == 0
  to ≥ 0 && (if br then s.edges == [(to.toNat,16)] else
    s.edges == [(to.toNat,if zero then 16 else grant),(pc+1,if zero then grant else 16)])

def checkWord (ws : Words) (bs : Bases) (cs : List Clock) (pc w : Nat) (s : Step)
    (ix : Index := ⟨[],[]⟩) : Bool :=
  let dec := debitAt cs pc w
  let control := w == 0xd65f03c0 || w &&& 0xfc000000 == 0x14000000 ||
    w &&& 0xff00001c == 0x54000000 || [0x34000000,0x36000000].contains (w &&& 0x7e000000)
  w < 2^32 && indexOK bs ix pc w s && dec == s.dec && targets ws cs pc w s &&
  (if control || plain w then clear s
   else if scalar w then
     clear s && dst w < 16 &&
     (freeReg bs cs pc (dst w) || dec != 16 ||
       cs.any (fun c => c.reg == dst w && (pc == c.init || pc+1 == c.born)))
   else transfer bs cs pc w s (ix.atPC pc)) &&
  s.edges.all (fun e =>
    -- No entry past a conversion, repeated initialization, resurrection
    -- after retirement or branch into a flag consumer from another site.
    let to := e.1
    (pc+1 == to || ws.getD to 0 &&& 0xff00001e != 0x54000000) &&
    cs.all (fun c => pc+1 == to || to ≥ c.stop ||
      (!c.atEntry && pc < c.init && to ≤ c.init) || (c.live pc && c.live to)))


-- A mismatch or odd length may legitimately return before using any
-- view. Require a straight prefix, with each earlier branch also going
-- straight to a register-only exit. Bind the exact branch predicate.
inductive Predicate where
  | odd | maximum | unequal | atLeast
  deriving DecidableEq
structure ExitTest where
  how : Predicate
  pc : Nat
  a : Nat
  b : Nat

def simple (w : Nat) :=
  w &&& 0xffe00000 == 0xd2800000 || w &&& 0xffc00000 == 0xd1000000

def exits : Words → Bool
  | [] => false
  | w::ws => w == 0xd65f03c0 || (simple w && exits ws)

def short (ws : Words) (pc w : Nat) :=
  let odd := w &&& 0xfff80000 == 0x37000000
  let n := if odd then 14 else 19
  let to := (pc : Int) + signed (bits w 5 n) n
  (odd || [0x54000001,0x54000002].contains (w &&& 0xff00001f) ||
    w &&& 0xff000000 == 0xb4000000) && to > pc && exits (ws.drop to.toNat)

def checkExit (ws : Words) (t : ExitTest) : Bool :=
  let w := ws.getD t.pc 0
  t.a < 16 && short ws t.pc w &&
  (match t.how with
   | .odd => t.b == 16 && w &&& 0xfff8001f == 0x37000000 + t.a
   | .maximum => t.b == 16 && t.pc > 0 && w &&& 0xff000000 == 0xb4000000 &&
     ws[t.pc-1]? == some (0x91000400 + 32*t.a + dst w)
   | .unequal | .atLeast =>
     let cond := if t.how == .unequal then 1 else 2
     t.b < 16 && t.pc > 0 && w &&& 0xff00001f == 0x54000000 + cond &&
       ws[t.pc-1]? == some (0x6b00001f + 32*t.a + 65536*t.b)) &&
  (List.range t.pc).all fun pc =>
    let v := ws.getD pc 0
    ((simple v || v &&& 0xfffffc00 == 0x91000400) && dst v != t.a && dst v != t.b) ||
    v &&& 0xffe0fc1f == 0x6b00001f || short ws pc v

def validImage (ws : Words) (bs : Bases) (cs : List Clock) (ts : List ExitTest) (ix : Index)
    (code : List Site) (budgets : List Budget) : Bool :=
  ws.length == code.length && ws.length ≤ 256 &&
  bs.all (fun p => p.1 < 16) && (bs.map Prod.fst ++ cs.map Clock.reg).Nodup &&
  ix.tables.all (fun t => bs.any (·.1 == t.root) && t.cap < 16 &&
    !bs.any (·.1 == t.cap) && t.bytes > 0 && t.bytes ≤ 2^36) &&
  ts.all (checkExit ws) &&
  cs.all (fun c => clockOK ws c && (c.stride == 1 ||
    (c.mask == 0 && ts.any (fun t => t.a == c.reg && t.how == .odd)))) &&
  (List.range ws.length).all (fun pc =>
    code[pc]?.any (fun s => checkWord ws bs cs pc (ws.getD pc 0) s.op ix)) &&
  indexedEdges ws code ix &&
  budgets.map Budget.key == 32 :: bs.flatMap (fun p => [2*p.1,2*p.1+1]) &&
  budgets.all (fun b =>
    b.rates.map Prod.fst == cs.map Clock.reg && Ready code b)

def Checked (ws : Words) (bs : Bases) (cs : List Clock) (ts : List ExitTest) (ix : Index)
    (code : List Site) (budgets : List Budget) : Prop :=
    validImage ws bs cs ts ix code budgets ∧
    (∀ pc path, Walk ws code pc path → ∀ f ∈ ix.atPC pc, Justified ix.tables path f) ∧
    (∀ pc path, Walk ws code pc path → ∀ s, code[pc]? = some s →
      allowsBlock bs (ix.atPC pc) (ws.getD pc 0) s.op →
      Covered bs ix path (ws.getD pc 0) s.op) ∧
    ∀ b ∈ budgets, ∀ start pc c used s,
      Visit code b.key start pc c used → code[pc]? = some s →
      (s.op.dec ≠ 16 → 0 < c s.op.dec) ∧ used + need b.key s.op ≤ b.ask 0 start

theorem certified {ws bs cs ts ix code budgets}
    (h : validImage ws bs cs ts ix code budgets) :
    Checked ws bs cs ts ix code budgets := by
  refine ⟨h, ?_⟩
  unfold validImage at h
  have edges := (Bool.and_eq_true_iff.mp (Bool.and_eq_true_iff.mp
    (Bool.and_eq_true_iff.mp h).1).1).2
  refine ⟨fun _ _ walk => onPath edges walk, fun _ _ walk _ _ => coverAt edges walk, ?_⟩
  intro b hb _ _ _ _ _
  exact safe (Bool.and_eq_true_iff.mp
    (List.all_eq_true.mp (Bool.and_eq_true_iff.mp h).2 b hb)).2

end Laser.RegionCredits

namespace Laser.RegionCredits

-- LLVM MC fixtures. LDP w2,w3 / x2,x3 / q2,q3 from x0, using a
-- two-element displacement. Test displacement and width separately.
private def pairTrials (size : Int) (post pre ahead behind : Nat) : Bool :=
  let ok := fun w lo hi mov => transfer [(0,false)] [] 0 w ⟨16,0,lo,hi,mov,[]⟩
  ok post 0 size size && !(ok post 0 (size/2) (size/2)) &&
  ok pre size 0 (-size) && !(ok pre (size/2) 0 (-size/2)) &&
  ok ahead 0 (2*size) 0 && !(ok ahead 0 (2*size-1) 0) &&
  ok behind size 0 0 && !(ok behind (size-1) 0 0)

example : pairTrials 8 0x28c10c02 0x29ff0c02 0x29410c02 0x297f0c02 := by decide +kernel
example : pairTrials 16 0xa8c10c02 0xa9ff0c02 0xa9410c02 0xa97f0c02 := by decide +kernel
example : pairTrials 32 0xacc10c02 0xadff0c02 0xad410c02 0xad7f0c02 := by decide +kernel

-- Clobber a bridge register, a protected W/X alias or a second lane.
example : [0xa8c10c10,0x28c10c01,0xa8c14002,0xacc10c08,0x28c10802].all
    (fun w => !transfer [(0,false)] [⟨1,1,0,0,4⟩] 1 w
      ⟨16,0,0,if w == 0xacc10c08 then 32 else if w / 2^31 == 0 then 8 else 16,
        if w == 0xacc10c08 then 32 else if w / 2^31 == 0 then 8 else 16,[]⟩) := by decide +kernel

-- No re-entry into an active phase from a retired clock. No jumping
-- over normalization. No entering the middle of a flags dependency.
example : !(checkWord [] [] [⟨1,1,0,0,3⟩] 3 0x17ffffff
    ⟨16,16,0,0,0,[(2,16)]⟩) := by decide +kernel
example : !(checkWord [] [] [⟨1,1,1,0,3⟩] 0 0x14000002
    ⟨16,16,0,0,0,[(2,16)]⟩) := by decide +kernel
example : !(checkWord [0x14000002,0xf1000421,0x54ffffe1] [] [] 0 0x14000002
    ⟨16,16,0,0,0,[(2,16)]⟩) := by decide +kernel

-- Release must never hide a later access, even when its bias is zero.
example : !(Ready [⟨⟨16,16,0,0,0,[(1,16)]⟩,[]⟩,⟨⟨16,0,0,8,8,[]⟩,[]⟩]
    ⟨1,[],[8,8],[0]⟩) := by decide +kernel

end Laser.RegionCredits

namespace Laser.RegionCredits

-- CMP w2,w1 followed by B.HS, or B.NE with only the condition changed.
private def earlyWords : Words := [0x6b01005f,0x54000042,0xd65f03c0,0xd65f03c0]
example : checkExit earlyWords ⟨.atLeast,1,2,1⟩ := by decide +kernel
example : !(checkExit earlyWords ⟨.unequal,1,2,1⟩) := by decide +kernel
example : !(checkExit (earlyWords.set 1 0x54000041) ⟨.atLeast,1,2,1⟩) := by decide +kernel
example : checkExit (earlyWords.set 1 0x54000041) ⟨.unequal,1,2,1⟩ := by decide +kernel

-- Changing the compared low word before an otherwise valid prefix
-- must not make the test driver's original value authoritative.
example : !(checkExit (0xd2800002 :: earlyWords) ⟨.atLeast,2,2,1⟩) := by decide +kernel
example : !(checkExit (0xd1000421 :: earlyWords) ⟨.atLeast,2,2,1⟩) := by decide +kernel
example : !(checkExit (0x91000421 :: earlyWords) ⟨.atLeast,2,2,1⟩) := by decide +kernel

-- A full-width entry counter always spends one. No user-supplied
-- stride or predicate can authorize a truncated entry value.
example : !(clockOK [0xd65f03c0] ⟨3,2,256,0,1⟩) := by decide +kernel
example : !(clockOK [0x53007c21,0xd65f03c0] ⟨1,3,0,0,2⟩) := by decide +kernel

-- Sign-extending loads are outside the subset. Bypass edges cannot
-- reuse a carry comparison on the strength of another predecessor.
example : !(checkWord [] [(0,false)] [] 0 0xb9800001
    ⟨16,0,0,4,0,[(1,16)]⟩) := by decide +kernel
example : !(checkWord [] [(0,false)] [] 0 0x39800001
    ⟨16,0,0,1,0,[(1,16)]⟩) := by decide +kernel
example : !(checkWord [] [(0,false)] [] 0 0x69400801
    ⟨16,0,0,8,0,[(1,16)]⟩) := by decide +kernel
example : !(indexedEdges [0x34000042,0x6b01005f,0x54000042,0xd65f03c0,0xd65f03c0]
    [⟨⟨16,16,0,0,0,[(2,16),(1,16)]⟩,[]⟩,
     ⟨⟨16,16,0,0,0,[(2,16)]⟩,[]⟩,
     ⟨⟨16,16,0,0,0,[(4,16),(3,16)]⟩,[]⟩,
     ⟨⟨16,16,0,0,0,[]⟩,[]⟩,⟨⟨16,16,0,0,0,[]⟩,[]⟩]
    ⟨[],[[],[],[.compared 2 1],[.below 2 1],[]]⟩) := by decide +kernel

-- Cycle checks X2 and X6 against W1. The second B.HS fallthrough
-- keeps either established bound. Overwriting an index kills just
-- that comparison, while overwriting the shared cap kills both.
private def stillBelow (w r : Nat) :=
  (support [] ⟨1,w,⟨16,16,0,0,0,[]⟩,2⟩ (.below r 1)).contains [.below r 1]
example : stillBelow 0x54000042 2 && stillBelow 0x54000042 6 := by decide +kernel
example : !stillBelow 0xd2800002 2 && stillBelow 0xd2800002 6 := by decide +kernel
example : stillBelow 0xd2800006 2 && !stillBelow 0xd2800006 6 := by decide +kernel
example : !stillBelow 0xd2800001 2 && !stillBelow 0xd2800001 6 := by decide +kernel

-- STR X3,[X5,#8] ends exactly at byte 16. A read-only view or
-- a block just one byte smaller must fail independently of the parser.
private def storeBlock (size : Nat) (edit : Bool) :=
  transfer [(0,edit)] [] 4 0xf90004a3 ⟨16,5,0,16,0,[(5,16)]⟩
    [.block 5 ⟨0,1,size⟩]
example : storeBlock 16 true && !storeBlock 16 false && !storeBlock 15 true := by decide +kernel

-- Reuse the counter as data after retirement, but never resurrect it.
example : !(checkWord [] [] [⟨3,1,256,0,3⟩] 3 0x17ffffff
    ⟨16,16,0,0,0,[(2,16)]⟩) := by decide +kernel

end Laser.RegionCredits
