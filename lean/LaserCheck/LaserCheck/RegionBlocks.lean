import LaserCheck.RegionCredits

namespace Laser.RegionCredits

-- @ref LLP 0046.044.001#exact-indexed-access
-- The frame checker supplies a fixed address and W length and checks
-- that count*bytes fits. Register numbers for vectors are a separate bank.
structure Table where
  root : Nat
  cap : Nat
  bytes : Nat
  alignBits : Nat
  deriving DecidableEq

-- @ref LLP 0046.044.001#complete-a-traversal-before-reloading-a-field
-- At entry the two cursors denote the same immutable byte sequence.
-- The adapter checks its size against the original, widened count.
structure Loan where
  scan : Nat
  reader : Nat
  clock : Nat
  init : Nat
  stride : Nat
  cap : Nat
  alignBits : Nat
  deriving DecidableEq

-- Semantic part of the rule. Each successful debit supplies the
-- predicate on the immutable field at exactly this offset. The ISA
-- interpretation and identity of storage are explicit premises.
inductive Prefix (field : Nat → Nat) (ok : Nat → Prop) (stride total : Nat) :
    Nat → Nat → Prop where
  | start : Prefix field ok stride total 0 total
  | step {pos n} : Prefix field ok stride total pos (n+1) →
      ok (field pos) → Prefix field ok stride total (pos+stride) n

theorem coveredPrefix {field ok stride total pos n} (h : Prefix field ok stride total pos n) :
    ∀ i, i < pos → i % stride = 0 → ok (field i) := by
  induction h with
  | start => intro i lt; omega
  | @step p _ _ good ih =>
    intro i lt aligned
    by_cases before : i < p
    · exact ih i before aligned
    · have div : stride ∣ i := Nat.dvd_of_mod_eq_zero aligned
      have alignedPos : ∀ a b, Prefix field ok stride total a b → stride ∣ a := by
        intro a b walk
        induction walk with
        | start => simp
        | step _ _ prev => exact Nat.dvd_add prev (Nat.dvd_refl _)
      have dp := alignedPos p _ ‹Prefix field ok stride total p _›
      have d := Nat.dvd_sub div dp
      have eq : i - p = 0 := by
        by_cases nz : i-p = 0
        · exact nz
        · have := Nat.le_of_dvd (by omega) d
          omega
      rw [show i = p by omega]
      exact good

theorem endPos {field ok stride total pos n}
    (h : Prefix field ok stride total pos n) : pos + n * stride = total * stride := by
  induction h with
  | start => simp
  | step _ _ ih => rw [Nat.succ_mul] at ih; omega

theorem completeReload {field ok stride count off size}
    (done : Prefix field ok stride count size 0)
    (inBounds : off + 4 ≤ count * stride) (aligned : off % stride = 0) :
    ok (field off) := by
  have extent := endPos done
  simp at extent
  exact coveredPrefix done off (by omega) aligned

-- @ref LLP 0046.044.006#review-revision — optional word offsets
-- are properties of one lane in a grouped immutable table.
structure Column where
  table : Table
  lane : Nat
  deriving DecidableEq

inductive Fact where
  | optional (r : Nat) (c : Column)
  | maximum (r : Nat)
  | stepped (r : Nat)
  | copied (r : Nat)
  | narrow (r : Nat)
  | compared (r cap : Nat)
  | below (r cap : Nat)
  | block (r : Nat) (t : Table)
  | zeroBit (r bit : Nat)
  | scanned (l : Loan)
  | pending (l : Loan) (r : Nat)
  | tested (l : Loan)
  | complete (l : Loan)
  deriving DecidableEq

-- @ref LLP 0046.044.002#proposal — every use of a copied cursor
-- needs a path through the one authorized zero-displacement ADD.
structure CursorCopy where
  dest : Nat
  root : Nat
  pc : Nat

structure Index where
  tables : List Table
  claims : List (List Fact)
  loans : List Loan
  copies : List CursorCopy
  walks : List (Nat × Table)
  columns : List Column

-- If an address is made with a smaller stride than the available
-- block width, the same bound holds. The closed high end is one past.
theorem blockFits {i count stride width offset size bytes group : Nat}
    (below : i < count) (step : stride ≤ width) (enough : offset+size ≤ group*width)
    (view : count*width ≤ bytes) (index : group ∣ i) (cap : group ∣ count) :
    i*stride + offset + size ≤ bytes := by
  have gap := Nat.le_of_dvd (Nat.sub_pos_of_lt below) (Nat.dvd_sub cap index)
  have h := Nat.mul_le_mul_right width (show i + group ≤ count by omega)
  rw [Nat.add_mul] at h
  have h' := Nat.mul_le_mul_left i step
  omega

def Table.width (t : Table) := 2^t.alignBits * t.bytes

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
  | .optional r _ => retain r
  | .maximum r => if flags w then none else retain r
  | .stepped r => if e.s.dec != 16 && dst w == r then some [] else retain r
  | .copied _ => some [f]
  | .narrow r => if writesW e.s w r then some [] else retain r
  | .compared r k =>
    if compareW w && src w == r && rhs w == k then some []
    else if flags w || changed k then none else retain r
  | .below r k => if changed k then none else retain r
  | .block r t =>
    if dst w == r && r != rhs w && tabs.contains t && matchesTable w t then
      some ([.narrow (rhs w),.below (rhs w) t.cap] ++
        (List.range t.alignBits).map (Fact.zeroBit (rhs w)))
    else retain r
  | .zeroBit r _ => retain r
  | .scanned l =>
    if e.pc == l.init then some []
    else if e.s.dec == l.clock || changed l.scan then none else some [f]
  | .pending l r =>
    if e.s.dec == l.clock || changed l.scan then none else retain r
  | .tested _ => none
  | .complete _ => some [f]

-- Decoded W field offset, including the second lane of a pair.
-- Byte loads, X loads and vector pairs do not carry this evidence.
def fieldOffset (e : Arc) (r : Nat) : Option Int :=
  let w := e.w
  if !loadDest e.s w r then none else
  if pairWord w then
    if bits w 31 1 != 0 then none else
    let off := if bits w 23 2 == 1 then 0 else 4 * signed (bits w 15 7) 7
    some (off + if dst w == r then 0 else 4)
  else if bits w 30 2 != 2 then none
  else if bits w 24 1 == 1 then some (4 * (bits w 10 12 : Int))
  else some (if bits w 10 2 == 1 then 0 else signed (bits w 12 9) 9)

def reloads (ix : Index) (e : Arc) (r : Nat) (accept : Loan → Bool) : List (List Fact) :=
  match fieldOffset e r with
  | none => []
  | some off => ix.loans.filterMap fun l =>
    if e.s.cursor == l.reader && off % (l.stride : Int) == 0 && accept l
    then some [.complete l] else none

def paid (e : Arc) (l : Loan) : List (List Fact) :=
  if e.s.dec != l.clock then [] else
  (List.range 16).map fun r =>
    [.pending l r,.below r l.cap] ++ (List.range l.alignBits).map (Fact.zeroBit r)

-- The exit must consume flags from the debit on this very path.
-- No other instruction propagates .tested, even if it preserves flags.
def exhausted (e : Arc) :=
  let w := e.w
  w &&& 0xff00001e == 0x54000000 && bits w 5 19 != 1 &&
    ((dst w == 1) == (e.to == e.pc+1))

-- A zero length completes the traversal vacuously. The opposite
-- edge must carry a checked grant for this live normalized counter.
def emptyEdge (l : Loan) (e : Arc) :=
  e.w &&& 0x7e000000 == 0x34000000 && e.s.edges.any (fun (to,gain) =>
    to != e.to && gain.contains l.clock)

def clearEdge (e : Arc) (r b : Nat) :=
  e.w &&& 0xff00001f == 0x37000000 + r && r < 16 && bits e.w 19 5 == b &&
    bits e.w 5 14 != 1 && e.to == e.pc+1

def Column.readsLane (c : Column) (e : Arc) (r : Nat) :=
  reads e.w && (if pairWord e.w then bits e.w 31 1 == 0 && !vectorPair e.w else bits e.w 30 2 == 2) &&
  e.s.move == 0 && e.s.cursor == src e.w &&
  (if pairWord e.w then bits e.w 23 2 == 2 else bits e.w 24 1 == 1) &&
  fieldOffset e r == some (4 * (c.lane : Int))

def isMaximum (w r : Nat) := r < 16 && w == 0x3100041f + 32*r

-- B.EQ with distinct successors, on the fall-through edge only.
def missesMaximum (e : Arc) :=
  e.w &&& 0xff00001f == 0x54000000 && bits e.w 5 19 != 1 && e.to == e.pc+1

def refineColumns (ix : Index) (e : Arc) (r : Nat) (accept : Column → Bool) :=
  if missesMaximum e then ix.columns.filterMap fun c =>
    if accept c then some [Fact.optional r c, .maximum r] else none
  else []

def support (ix : Index) (e : Arc) (f : Fact) : List (List Fact) :=
  let old := (prior ix.tables e f).toList
  match f with
  | .optional r c =>
    if ix.columns.contains c && c.readsLane e r then [[.block (src e.w) c.table]] else old
  | .maximum r => if isMaximum e.w r then [[]] else old
  | .block r t =>
    if dst e.w == r && ix.walks.contains (e.pc,t) then [[]] else old
  | .copied r => if ix.copies.any (fun a => a.pc == e.pc && a.dest == r)
    then [[]] else old
  | .below r k =>
    if lowerEdge e.w e.pc e.to then [.compared r k] :: old
    else (old ++ reloads ix e r (·.cap == k)) ++ refineColumns ix e r (·.table.cap == k)
  | .zeroBit r b =>
    if clearEdge e r b then [[]]
    else (old ++ reloads ix e r (fun l => b < l.alignBits)) ++
      refineColumns ix e r (fun c => b < c.table.alignBits)
  | .scanned l => if ix.loans.contains l then old ++ paid e l else []
  | .pending l r =>
    if e.s.cursor == l.scan && e.s.move == (l.stride : Int) && fieldOffset e r == some 0
    then [[.scanned l]] else old
  | .tested l => if bits e.w 29 1 == 1 then paid e l else []
  | .complete l => if exhausted e then [.tested l] :: old
    else if emptyEdge l e then [.scanned l] :: old else old
  | _ => old

-- Each proof must work on every predecessor, including the first
-- entry to a loop. The path is newest edge first.
inductive Justified (ix : Index) : List Arc → Fact → Prop where
  | push {e path f needs} :
      needs ∈ support ix e f →
      (∀ x ∈ needs, Justified ix path x) → Justified ix (e::path) f

inductive Walk (ws : Words) (code : List Site) : Nat → List Arc → Prop where
  | start : Walk ws code 0 []
  | next {pc path s to gain} :
      Walk ws code pc path → code[pc]? = some s → (to,gain) ∈ s.op.edges →
      Walk ws code to (⟨pc,ws.getD pc 0,s.op,to⟩ :: path)

def Index.atPC (ix : Index) (pc : Nat) := ix.claims.getD pc []

-- @ref LLP 0046.044.009#revision — the weaker stride bound for
-- ordinary blocks cannot establish which element a row selects.
-- Read set for GPRs in the admitted instruction subset. All
-- remaining memory operations read the base. A scalar store
-- also reads its data registers. Never count an immediate or
-- vector lane number as a GPR.
def readsRoot (w r : Nat) : Bool :=
  if w == 0xd65f03c0 || w &&& 0xfc000000 == 0x14000000 ||
      w &&& 0xff00001c == 0x54000000 then false
  else if [0x34000000,0x36000000].contains (w &&& 0x7e000000) then dst w == r
  else if scaled w || compareW w ||
      [0x9ac02000,0xaa000000,0x8a000000,0x8a200000,0xca000000].contains (w &&& 0xffe0fc00)
    then src w == r || rhs w == r
  else if w &&& 0xffe00000 == 0xd2800000 ||
      [0x4e083c00,0x4e183c00].contains (w &&& 0xfffffc00) then false
  else if scalar w || w &&& 0xffc0001f == 0x3100001f ||
      [0x4e081c00,0x4e181c00].contains (w &&& 0xfffffc00) then src w == r
  else if plain w then false
  else src w == r || (!reads w && !vectorPair w &&
      (dst w == r || (pairWord w && bits w 10 5 == r)))

-- Never use the general terminal-register exception at a row
-- root. The count may only be zero-extended from its own W alias.
def fixedRows (ws : Words) (code : List Site) (requests : List (Table × Nat)) : Bool :=
  requests.all fun (t,_) =>
    (List.range ws.length).all fun pc =>
      let w := ws.getD pc 0
      code[pc]?.any fun s => !writes s.op w t.root &&
        (!writes s.op w t.cap || w == 0x53007c00 + 33*t.cap)

def exactRows (ws : Words) (ix : Index) (requests : List (Table × Nat)) : Bool :=
  !requests.isEmpty && (requests.map (fun x => x.1.root)).Nodup &&
  requests.all fun (t, size) =>
    ix.tables.contains t && ix.tables.all (fun u => u.root != t.root || u == t) &&
    (t.alignBits == 1 || t.alignBits == 2) && t.width == size &&
    ws.any (fun w => scaled w && src w == t.root) &&
    (List.range ws.length).all fun pc =>
      let w := ws.getD pc 0
      let facts := ix.atPC pc
      !readsRoot w t.root ||
        (scaled w && src w == t.root && rhs w != t.root && 2^(bits w 10 6) == t.bytes &&
          (ix.walks.contains (pc,t) ||
            (facts.contains (.narrow (rhs w)) && facts.contains (.below (rhs w) t.cap) &&
              (List.range t.alignBits).all (fun b => facts.contains (.zeroBit (rhs w) b)))))

theorem rowAddress {i n stride size group : Nat} (positive : 0 < group)
    (aligned : group ∣ i) (below : i < n * group) (scale : group * stride = size) :
    i * stride = (i / group) * size ∧ i / group < n := by
  refine ⟨?_, (Nat.div_lt_iff_lt_mul positive).mpr below⟩
  rw [← scale, ← Nat.mul_assoc, Nat.div_mul_cancel aligned]

def indexedEdges (ws : Words) (code : List Site) (ix : Index) : Bool :=
  (ix.atPC 0).isEmpty &&
  (List.range code.length).all fun pc =>
    code[pc]?.any fun s =>
      s.op.edges.all fun (to,_) =>
        (ix.atPC to).all fun f =>
          (support ix ⟨pc,ws.getD pc 0,s.op,to⟩ f).any fun needs =>
            needs.all (ix.atPC pc).contains

theorem onPath {ws code ix pc path} (checked : indexedEdges ws code ix)
    (walk : Walk ws code pc path) : ∀ f ∈ ix.atPC pc, Justified ix path f := by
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
      r == src w && s.low == 0 && s.move == 0 && 0 ≤ s.high && s.high ≤ (t.width : Int) &&
      (if pairWord w then bits w 23 2 == 2 else bits w 24 1 == 1) &&
      bs.any (fun b => b.1 == t.root && (reads w || b.2))
    | _ => false

-- A checked fixed-offset access carries a path derivation and edit
-- permission. Interpret its checked high endpoint for any concrete
-- index, length and shift satisfying the table premises.
def Covered (bs : Bases) (ix : Index) (path : List Arc) (w : Nat) (s : Step) : Prop :=
  ∃ t, Justified ix path (.block (src w) t) ∧
    bs.any (fun b => b.1 == t.root && (reads w || b.2)) ∧ s.low = 0 ∧ s.move = 0 ∧ 0 ≤ s.high ∧
    ∀ i n stride bytes : Nat, i < n → stride ≤ t.bytes → n*t.bytes ≤ bytes →
      2^t.alignBits ∣ i → 2^t.alignBits ∣ n → i*stride + s.high.toNat ≤ bytes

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
    intro i n stride bytes index scale extent aligned grouped
    have full := blockFits (offset:=0) (size:=s.high.toNat) index scale
      (by unfold Table.width at hi; omega) extent aligned grouped
    simpa using full
  | _ => contradiction

def indexOK (bs : Bases) (ix : Index) (pc w : Nat) (s : Step) (retire : Bool) : Bool :=
  let fs := ix.atPC pc
  ix.copies.all (fun a => s.cursor != a.dest || fs.contains (.copied a.dest)) &&
  ix.tables.all (fun t => (!(writes s w t.cap) || w == 0x53007c00 + 33*t.cap) &&
    (retire || !(writes s w t.root))) &&
  -- A computed address is checked at formation, even without a use.
  (if scaled w && bs.any (·.1 == src w) then
    dst w != rhs w && (ix.walks.any (·.1 == pc) ||
      (fs.contains (.narrow (rhs w)) && ix.tables.any (fun t =>
        matchesTable w t && fs.contains (.below (rhs w) t.cap))))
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

-- @ref LLP 0046.044.002#proposal — a test of an unchanged input
-- word can serve several exact, unmasked divisions. A test of X
-- before W normalization could see unrelated upper bits.
-- @ref LLP 0046.044.003#revision — a nonzero index is not
-- evidence of remaining work. Compare for inequality to the cap.
def xorTest (prev w : Nat) (c : Clock) :=
  c.form == .wide && w &&& 0xfe000000 == 0xb4000000 &&
  prev == 0xca000000 + 65536*c.input + 32*c.dest + dst w

def capTest (pc w : Nat) (c : Clock) :=
  c.up && !c.window && pc < c.stop && dst w == c.input && (match c.form with
    | .wide => bits w 31 1 == 1
    | .widened n => bits w 31 1 == 0 || pc > n
    | _ => bits w 31 1 == 0)

def observes (pc prev w : Nat) (c : Clock) :=
  if c.up then capTest pc w c || (pc > 0 && c.live (pc-1) && c.live pc && xorTest prev w c)
  else (c.dest == dst w && c.live pc) ||
    (!c.child && pc < c.start && c.input == dst w && c.mask == 0 && bits w 31 1 == 0)

def cmpCount (pc prev : Nat) (window : Bool) (c : Clock) :=
  c.up && c.window == window && c.form != .wide && pc > 0 && c.live (pc-1) && c.live pc &&
    prev == 0x6b00001f + c.dest*32 + c.input*65536

def targets (ws : Words) (cs : List Clock) (pc w : Nat) (s : Step) : Bool :=
  let cb := w &&& 0x7e000000 == 0x34000000
  let tb := w &&& 0x7e000000 == 0x36000000
  let cc := w &&& 0xff00001c == 0x54000000
  let br := w &&& 0xfc000000 == 0x14000000
  let ret := w == 0xd65f03c0
  if ret then s.edges == [] else
  if !(cb || tb || cc || br) then s.edges == [(pc+1,[])] else
  let n := if br then 26 else if tb then 14 else 19
  let to := (pc : Int) + signed (bits w (if br then 0 else 5) n) n
  let prev := ws.getD (pc-1) 0
  let grant := if cb then (cs.filter (observes pc prev w)).map Clock.slot
    else if cc && dst w < 2 && pc > 0 && bits prev 29 1 == 1 then
      let r := debitAt cs (pc-1) prev
      if r == 16 then (cs.filter (cmpCount pc prev false)).map Clock.slot else [r]
    else if cc && dst w == 2 then (cs.filter (cmpCount pc prev true)).map Clock.slot
    else []
  let zero := (if cc then dst w % 2 else bits w 24 1) == 0
  to ≥ 0 && (if br then s.edges == [(to.toNat,[])] else
    s.edges == [(to.toNat,if zero then [] else grant),(pc+1,if zero then grant else [])])

def checkWord (ws : Words) (bs : Bases) (cs : List Clock) (pc w : Nat) (s : Step)
    (ix : Index := ⟨[],[],[],[],[],[]⟩) : Bool :=
  let dec := debitAt cs pc w
  let retire := w &&& 0xffe00000 == 0xd2800000 && ws[pc+1]? == some 0xd65f03c0 &&
    bs.any (·.1 == dst w)
  let control := w == 0xd65f03c0 || w &&& 0xfc000000 == 0x14000000 ||
    w &&& 0xff00001c == 0x54000000 || [0x34000000,0x36000000].contains (w &&& 0x7e000000)
  cs.all (fun c => (!c.child && !c.up && pc ≥ c.start) || !(writes s w c.input) ||
    (c.form != .wide && w == 0x53007c00 + 33*c.input)) &&
  w < 2^32 && indexOK bs ix pc w s retire && dec == s.dec && targets ws cs pc w s &&
  (if control || plain w then clear s
   else if scalar w then
     clear s && dst w < 16 &&
     (freeReg bs cs pc (dst w) || dec != 16 ||
       retire || ix.copies.any (fun a => a.dest == dst w && pc == a.pc) ||
       cs.any (fun c => !c.atEntry && c.dest == dst w && (pc == c.start || pc+1 == c.born)))
   else transfer bs cs pc w s (ix.atPC pc)) &&
  s.edges.all (fun e =>
    -- No entry past a conversion, repeated initialization, resurrection
    -- after retirement or branch into a flag consumer from another site.
    let to := e.1
    (pc+1 == to || ws.getD to 0 &&& 0xff00001c != 0x54000000) &&
    cs.all (fun c =>
      (pc+1 == to || !c.live to || to == 0 ||
        !xorTest (ws.getD (to-1) 0) (ws.getD to 0) c) &&
      (pc+1 == to || to ≥ c.stop || (c.child && to < c.start) ||
        (!c.atEntry && !c.child && pc < c.start && to ≤ c.start) || (c.live pc && c.live to))))


-- A mismatch or odd length may legitimately return before using any
-- view. Require a straight prefix, with each earlier branch also going
-- straight to a register-only exit. Bind the exact branch predicate.
inductive Predicate where
  | odd | bitSet | maximum | unequal | atLeast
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
  let testBit := w &&& 0xff000000 == 0x37000000
  let n := if testBit then 14 else 19
  let to := (pc : Int) + signed (bits w 5 n) n
  (testBit || [0x54000001,0x54000002].contains (w &&& 0xff00001f) ||
    w &&& 0xff000000 == 0xb4000000) && to > pc && exits (ws.drop to.toNat)

def checkExit (ws : Words) (t : ExitTest) : Bool :=
  let w := ws.getD t.pc 0
  t.a < 16 && short ws t.pc w &&
  (match t.how with
   | .odd => t.b == 16 && w &&& 0xfff8001f == 0x37000000 + t.a
   | .bitSet => t.b < 32 && w &&& 0xfff8001f == 0x37000000 + t.b*2^19 + t.a
   | .maximum => dst w < 16 && t.b == 16 && t.pc > 0 && w &&& 0xff000000 == 0xb4000000 &&
     ws[t.pc-1]? == some (0x91000400 + 32*t.a + dst w)
   | .unequal | .atLeast =>
     let cond := if t.how == .unequal then 1 else 2
     t.b < 16 && t.pc > 0 && w &&& 0xff00001f == 0x54000000 + cond &&
       ws[t.pc-1]? == some (0x6b00001f + 32*t.a + 65536*t.b)) &&
  (List.range t.pc).all fun pc =>
    let v := ws.getD pc 0
    ((simple v || v &&& 0xfffffc00 == 0x91000400) && dst v != t.a && dst v != t.b) ||
    v &&& 0xffe0fc1f == 0x6b00001f || short ws pc v

-- No overflow on the ADD, no stale pretest on a later visit and
-- no X test of a W input whose upper bits have not been cleared.
def initialOnly (ws : Words) (code : List Site) (c : Clock) (test : Nat) :=
  (List.range code.length).all fun pc =>
    code[pc]?.any fun s =>
      if pc < test then s.op.dec != c.slot
      else s.op.edges.all fun e => e.1 > test || exits (ws.drop e.1)

-- @ref LLP 0046.044.003#revision — the parent step dominates
-- a one-shot initialization. No alternate entry into the strip.
-- A loaded start may be arbitrary. Its first use needs its own
-- aligned unsigned comparison with the stable limit.
def windowOK (ws : Words) (code : List Site) (cs : List Clock) (ix : Index)
    (c : Clock) (parent paid : Nat) :=
  paid < c.start && cs.any (fun p => p.slot == parent && !p.window) &&
  (code[paid]?.any fun s => s.op.dec == parent) &&
  (code[c.start]?.any fun s => !s.positive.contains c.slot &&
    loadDest s.op (ws.getD c.start 0) c.dest && writesW s.op (ws.getD c.start 0) c.dest) &&
  (List.range code.length).all fun pc =>
    code[pc]?.any fun s =>
      s.op.edges.all fun (to,gain) =>
        (to ≤ paid || c.start < to || pc+1 == to) &&
        (!gain.contains c.slot ||
          ((c.stride == 1 || (ix.atPC pc).contains (.zeroBit c.dest 0)) &&
           (c.stride != 4 || (ix.atPC pc).contains (.zeroBit c.dest 1))))

def controlOK (ws : Words) (code : List Site) (cs : List Clock) (ix : Index) (c : Clock) : Bool :=
  (match c.form with
    | .window parent paid => windowOK ws code cs ix c parent paid
    | .child parent =>
      c.start > 0 && c.mask == 0 && c.dest != c.input &&
      cs.any (fun p => p.up && !p.window && p.slot == parent) &&
      (code[c.start-1]?.any fun s => s.op.dec == parent) &&
      (code[c.start]?.any fun s => !s.positive.contains c.slot)
    | .widened n =>
      ws[n]? == some (0x53007c00 + 33*c.input) &&
      (List.range n).all fun pc => code[pc]?.any fun s =>
        s.op.edges.all fun e => e.1 ≤ n || exits (ws.drop e.1)
    | _ => true) &&
  (!c.up || (List.range ws.length).all fun pc =>
    let w := ws.getD pc 0
    w &&& 0x7e000000 != 0x34000000 || !capTest pc w c || initialOnly ws code c pc)

def loanOK (code : List Site) (bs : Bases) (cs : List Clock) (ix : Index) (l : Loan) :=
  l.scan != l.reader && bs.contains (l.scan,false) && bs.contains (l.reader,false) &&
  l.stride ≥ 4 && l.stride ≤ 128 &&
  cs.any (fun c => c.form == .down && c.slot == l.clock && c.init == some l.init &&
    l.stride == 4*c.stride && c.mask == 0) &&
  ix.tables.any (fun t => t.cap == l.cap && t.alignBits == l.alignBits) &&
  (List.range code.length).all fun pc =>
    code[pc]?.any fun s =>
      (pc > l.init || s.op.cursor != l.scan || s.op.move == 0) &&
      (s.op.cursor != l.reader || s.op.move % (l.stride : Int) == 0)

def copyOK (ws : Words) (bs : Bases) (code : List Site) (ix : Index) (a : CursorCopy) :=
  bs.any (fun p => p.1 == a.root && bs.contains (a.dest,p.2)) &&
  !ix.copies.any (·.dest == a.root) && !ix.tables.any (·.root == a.dest) &&
  ws[a.pc]? == some (0x91000000 + 32*a.root + a.dest) &&
  ix.loans.all (fun l => l.scan != a.dest || (ix.atPC l.init).contains (.copied a.dest)) &&
  (List.range code.length).all fun pc =>
    code[pc]?.any fun s =>
      (pc ≥ a.pc || !writes s.op (ws.getD pc 0) a.root) &&
      (pc < a.pc || s.op.edges.all fun edge => edge.1 > a.pc)

-- @ref LLP 0046.044.003#revision — derive a block only at a
-- matching ADD. Ascending uses the strict bound before a debit.
-- Descending uses the strict bound established by the last debit.
def walkOK (ws : Words) (code : List Site) (cs : List Clock) (ix : Index)
    (pc : Nat) (t : Table) :=
  let w := ws.getD pc 0
  ix.tables.contains t && matchesTable w t && dst w != rhs w &&
  cs.any fun c =>
    c.live pc && c.dest == rhs w && c.input == t.cap && !c.atEntry && c.mask == 0 &&
    c.form != .wide && c.stride % 2^t.alignBits == 0 &&
    (if c.up then code[pc]?.any (fun s => s.positive.contains c.slot)
     else (ix.atPC pc).contains (.stepped c.dest))

def columnOK (ws : Words) (bs : Bases) (ix : Index) (c : Column) :=
  let t := c.table
  ix.tables.contains t && bs.contains (t.root, false) && t.bytes == 4 &&
  (t.alignBits == 1 || t.alignBits == 2) && c.lane < 2^t.alignBits &&
  ws.all (fun w => !scaled w || src w != t.root || bits w 10 6 == 2)

def validImage (ws : Words) (bs : Bases) (cs : List Clock) (ts : List ExitTest) (ix : Index)
    (code : List Site) (budgets : List Budget) : Bool :=
  ws.length == code.length && ws.length ≤ 256 &&
  bs.all (fun p => p.1 < 16) && (bs.map Prod.fst).Nodup && (cs.map Clock.slot).Nodup &&
  ix.tables.all (fun t => bs.any (·.1 == t.root) && t.cap < 16 &&
    !bs.any (·.1 == t.cap) && t.bytes > 0 && t.bytes ≤ 2^36 && t.alignBits ≤ 2) &&
  (ix.copies.map CursorCopy.dest).Nodup && ix.copies.all (copyOK ws bs code ix) &&
  ix.walks.all (fun a => walkOK ws code cs ix a.1 a.2) &&
  ix.loans.all (loanOK code bs cs ix) &&
  ix.columns.all (columnOK ws bs ix) &&
  ts.all (checkExit ws) &&
  cs.all (fun c => clockOK ws c && controlOK ws code cs ix c && cs.all c.disjoint &&
    !bs.any (fun p => p.1 == c.dest || p.1 == c.input) && (c.stride == 1 ||
    (c.mask == 0 && ts.any (fun t => t.a == c.input && t.how == .odd) &&
      (c.stride == 2 || ts.any (fun t => t.a == c.input && t.how == .bitSet && t.b == 1))))) &&
  (List.range ws.length).all (fun pc =>
    code[pc]?.any (fun s => checkWord ws bs cs pc (ws.getD pc 0) s.op ix)) &&
  indexedEdges ws code ix &&
  -- Fixed roots used only for checked address formation spend
  -- no cursor budget. Reconstruct the entire demand from the
  -- decoded memory sites, including direct and copied streams.
  budgets.map Budget.key == 32 :: (bs.filter fun p =>
    code.any (fun s => s.op.cursor == p.1)).flatMap (fun p => [2*p.1,2*p.1+1]) &&
  budgets.all (fun b =>
    b.rates.map Prod.fst == cs.map Clock.slot && Ready code b)

-- @ref LLP 0046.044.002#revision — an entry count already owns its
-- register at instruction zero. A masked initializer owns its full prefix.
example : !(checkWord [] [] [⟨3,3,3,1,none,0,3,.down⟩] 0 0xd2800003
    ⟨16,16,0,0,0,[(1,[])]⟩) := by decide +kernel
example : !Clock.disjoint ⟨1,3,2,1,some 0,0,5,.down⟩ ⟨2,3,2,1,some 4,3,10,.down⟩ := by decide +kernel
example : Clock.disjoint ⟨1,3,2,1,some 0,0,5,.down⟩ ⟨2,3,2,1,some 5,3,10,.down⟩ := by decide +kernel
example : !clockOK [0x53007c62,0xd65f03c0] ⟨2,4,2,1,some 0,0,2,.down⟩ := by decide +kernel

private def splitCounts : List Clock :=
  [⟨0,3,2,2,some 9,0,18,.down⟩,⟨2,3,2,2,some 3,0,9,.down⟩,⟨5,3,5,1,some 12,3,18,.down⟩]
private def pretest (w : Nat) (gain : List Nat) :=
  targets [] splitCounts 0 w ⟨16,16,0,0,0,[(2,[]),(1,gain)]⟩
example : pretest 0x34000043 [0,2] && !pretest 0x34000043 [0,2,5] &&
    pretest 0xb4000043 [] && !pretest 0xb4000043 [0,2] := by decide +kernel
example : !(checkWord [] [] splitCounts 6 0x17fffffd
    ⟨16,16,0,0,0,[(3,[])]⟩) := by decide +kernel
example : !(checkWord [] [(0,false)] [] 0 0xd2800000
    ⟨16,16,0,0,0,[(1,[])]⟩) := by decide +kernel

end Laser.RegionCredits

namespace Laser.RegionCredits

-- @ref LLP 0046.044.001#complete-a-traversal-before-reloading-a-field
-- The W register containing the second field of an eight-byte
-- record has no proof, even though the entire pair fits.
private def pairLoad (word : Nat) : Arc :=
  ⟨1,word,⟨16,0,0,8,8,[(2,[])]⟩,2⟩
private def exampleLoan : Loan := ⟨4,0,5,1,8,1,2⟩
private def exampleIndex : Index := ⟨[⟨2,1,8,2⟩],[],[exampleLoan],[],[],[]⟩
private def reuse (word r : Nat) :=
  (support exampleIndex (pairLoad word) (.below r 1)).contains [.complete exampleLoan]
example : reuse 0x28c10c02 2 && !reuse 0x28c10c02 3 &&
    !reuse 0xa8c10c02 2 && !reuse 0x39400002 2 := by decide +kernel
example : fieldOffset (pairLoad 0x297f0c02) 3 == some (-4) := by decide +kernel
example : !(support exampleIndex (pairLoad 0x28c10c02) (.zeroBit 2 2)).contains
    [.complete exampleLoan] := by decide +kernel

-- INS with the same low register bits as a protected scalar is legal.
-- A preserved vector register or a different lane width is outside the ABI.
example : plain 0x4e181c11 && !plain 0x4e181c08 && !plain 0x4e141c10 := by decide +kernel
example : checkExit [0x37080041,0xd65f03c0,0xd65f03c0] ⟨.bitSet,0,1,1⟩ &&
    !checkExit [0x37080041,0xd65f03c0,0xd65f03c0] ⟨.bitSet,0,1,2⟩ := by decide +kernel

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
    (fun w => !transfer [(0,false)] [⟨1,1,1,1,some 0,0,4,.down⟩] 1 w
      ⟨16,0,0,if w == 0xacc10c08 then 32 else if w / 2^31 == 0 then 8 else 16,
        if w == 0xacc10c08 then 32 else if w / 2^31 == 0 then 8 else 16,[]⟩) := by decide +kernel

-- No re-entry into an active phase from a retired clock. No jumping
-- over normalization. No entering the middle of a flags dependency.
example : !(checkWord [] [] [⟨1,1,1,1,some 0,0,3,.down⟩] 3 0x17ffffff
    ⟨16,16,0,0,0,[(2,[])]⟩) := by decide +kernel
example : !(checkWord [] [] [⟨1,1,1,1,some 1,0,3,.down⟩] 0 0x14000002
    ⟨16,16,0,0,0,[(2,[])]⟩) := by decide +kernel
example : !(checkWord [0x14000002,0xf1000421,0x54ffffe1] [] [] 0 0x14000002
    ⟨16,16,0,0,0,[(2,[])]⟩) := by decide +kernel

-- Release must never hide a later access, even when its bias is zero.
example : !(Ready [⟨⟨16,16,0,0,0,[(1,[])]⟩,[]⟩,⟨⟨16,0,0,8,8,[]⟩,[]⟩]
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

-- Register 31 means SP for ADD and XZR for CBZ.
example : !checkExit [0x9100043f,0xb400005f,0xd65f03c0,0xd65f03c0]
    ⟨.maximum,1,1,16⟩ := by decide +kernel

-- A full-width entry counter always spends one. No user-supplied
-- stride or predicate can authorize a truncated entry value.
example : !(clockOK [0xd65f03c0] ⟨3,3,3,2,none,0,1,.down⟩) := by decide +kernel
example : !(clockOK [0x53007c21,0xd65f03c0] ⟨1,1,1,3,some 0,0,2,.down⟩) := by decide +kernel

-- Sign-extending loads are outside the subset. Bypass edges cannot
-- reuse a carry comparison on the strength of another predecessor.
example : !(checkWord [] [(0,false)] [] 0 0xb9800001
    ⟨16,0,0,4,0,[(1,[])]⟩) := by decide +kernel
example : !(checkWord [] [(0,false)] [] 0 0x39800001
    ⟨16,0,0,1,0,[(1,[])]⟩) := by decide +kernel
example : !(checkWord [] [(0,false)] [] 0 0x69400801
    ⟨16,0,0,8,0,[(1,[])]⟩) := by decide +kernel
example : !(indexedEdges [0x34000042,0x6b01005f,0x54000042,0xd65f03c0,0xd65f03c0]
    [⟨⟨16,16,0,0,0,[(2,[]),(1,[])]⟩,[]⟩,
     ⟨⟨16,16,0,0,0,[(2,[])]⟩,[]⟩,
     ⟨⟨16,16,0,0,0,[(4,[]),(3,[])]⟩,[]⟩,
     ⟨⟨16,16,0,0,0,[]⟩,[]⟩,⟨⟨16,16,0,0,0,[]⟩,[]⟩]
    ⟨[],[[],[],[.compared 2 1],[.below 2 1],[]],[],[],[],[]⟩) := by decide +kernel

-- Cycle checks X2 and X6 against W1. The second B.HS fallthrough
-- keeps either established bound. Overwriting an index kills just
-- that comparison, while overwriting the shared cap kills both.
private def stillBelow (w r : Nat) :=
  (support ⟨[],[],[],[],[],[]⟩ ⟨1,w,⟨16,16,0,0,0,[]⟩,2⟩ (.below r 1)).contains [.below r 1]
example : stillBelow 0x54000042 2 && stillBelow 0x54000042 6 := by decide +kernel
example : !stillBelow 0xd2800002 2 && stillBelow 0xd2800002 6 := by decide +kernel
example : stillBelow 0xd2800006 2 && !stillBelow 0xd2800006 6 := by decide +kernel
example : !stillBelow 0xd2800001 2 && !stillBelow 0xd2800001 6 := by decide +kernel

-- STR X3,[X5,#8] ends exactly at byte 16. A read-only view or
-- a block just one byte smaller must fail independently of the parser.
private def storeBlock (size : Nat) (edit : Bool) :=
  transfer [(0,edit)] [] 4 0xf90004a3 ⟨16,5,0,16,0,[(5,[])]⟩
    [.block 5 ⟨0,1,size,0⟩]
example : storeBlock 16 true && !storeBlock 16 false && !storeBlock 15 true := by decide +kernel

-- Reuse the counter as data after retirement, but never resurrect it.
example : !(checkWord [] [] [⟨3,3,3,1,none,0,3,.down⟩] 3 0x17ffffff
    ⟨16,16,0,0,0,[(2,[])]⟩) := by decide +kernel

end Laser.RegionCredits
