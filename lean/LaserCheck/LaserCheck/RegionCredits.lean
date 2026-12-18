-- @ref LLP 0046.044#check-an-exact-body-at-entry
-- The graph is finite, the counters natural and each budget separate.
-- No execution sample, portable return value or heap data enters the proof.
import Std

namespace Laser.RegionCredits

-- @ref LLP 0046.044.002#proposal — slot 16 means no debit.
-- A W test can establish several future positive logical counts.
abbrev Edge := Nat × List Nat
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
      next.positive.all (fun j => gain.contains j || (j != r && s.positive.contains j)) &&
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
      (∀ j ∈ gain, 0 < debit c s.op.dec j) →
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
        have keep := List.all_eq_true.mp follow.1 j mem
        simp only [Bool.or_eq_true, Bool.and_eq_true, bne_iff_ne,
          List.contains_iff_mem] at keep
        rcases keep with same | ⟨ne,old⟩
        · exact pos j same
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
-- A countdown has a logical identity, an entry source, and a
-- physical location for just this part of the graph.
-- @ref LLP 0046.044.003#proposal — aggregate fuel never stands
-- in for the local index. The input width belongs to the bound.
inductive Form where
  | down
  | masked (source apply : Nat)
  | up
  | widened (atPC : Nat)
  | wide
  | child (parent : Nat)
  | window (parent paid : Nat)
  deriving DecidableEq

-- One ascending step is exact, including the final step to the cap.
theorem advance {index left stride limit : Nat} (pos : 0 < left)
    (step : 0 < stride) (inv : index + left*stride = limit) :
    index + stride ≤ limit ∧ index + stride + (left-1)*stride = limit ∧
    (index + stride ≠ limit ↔ 0 < left-1) := by
  cases left with
  | zero => contradiction
  | succ n =>
    rw [Nat.succ_mul] at inv
    have : n*stride = 0 ↔ n = 0 := by simp only [Nat.mul_eq_zero, Nat.ne_of_gt step, or_false]
    simp only [Nat.add_sub_cancel]
    omega

-- A fresh traversal can discard unspent local work. Each reset
-- consumes a parent step and the global counter never increases.
inductive Reserve (passes quota : Nat) : Nat → Nat → Nat → Prop where
  | enter : Reserve passes quota passes 0 (passes*quota)
  | reset {p localLeft fuel} : Reserve passes quota (p+1) localLeft fuel →
      Reserve passes quota p quota fuel
  | step {p localLeft fuel} : Reserve passes quota p (localLeft+1) fuel →
      Reserve passes quota p localLeft (fuel-1)

theorem reservation {passes quota p loc fuel}
    (h : Reserve passes quota p loc fuel) :
    p*quota + loc ≤ fuel ∧ (0 < loc → 0 < fuel) := by
  induction h with
  | enter => simp
  | reset _ ih => rw [Nat.succ_mul] at ih; omega
  | step _ ih => omega

structure Clock where
  slot : Nat
  input : Nat
  dest : Nat
  stride : Nat
  init : Option Nat
  mask : Nat
  stop : Nat
  form : Form

def Clock.up (c : Clock) := match c.form with
  | .up | .wide | .widened _ | .window _ _ => true
  | _ => false

def Clock.child (c : Clock) := match c.form with
  | .child _ | .window _ _ => true
  | _ => false

def Clock.window (c : Clock) := c.child && c.up

def Clock.atEntry (c : Clock) := c.init.isNone
def Clock.start (c : Clock) := c.init.getD 0
def Clock.born (c : Clock) := if c.atEntry then 0 else
  match c.form with
  | .masked _ finish => finish + 1
  | _ => c.start + 1
def Clock.live (c : Clock) (pc : Nat) := c.born ≤ pc && pc < c.stop
def Clock.owns (c : Clock) (pc : Nat) := c.start ≤ pc && pc < c.stop
def Clock.disjoint (a b : Clock) :=
  a.slot == b.slot || a.dest != b.dest || a.stop ≤ b.start || b.stop ≤ a.start

abbrev Bases := List (Nat × Bool)
abbrev Words := List Nat

def bits (w off n : Nat) := w / 2^off % 2^n
def signed (x n : Nat) : Int :=
  if x < 2^(n-1) then x else (x : Int) - 2^n

def dst (w : Nat) := bits w 0 5
def src (w : Nat) := bits w 5 5
def rhs (w : Nat) := bits w 16 5

def clockOK (ws : Words) (c : Clock) : Bool :=
  c.slot < 16 && c.dest < 16 && c.input < 16 && (c.stride == 1 || c.stride == 2 || c.stride == 4) &&
  c.born < c.stop && c.stop ≤ ws.length &&
  (if c.up then
    !c.atEntry && c.input != c.dest && c.mask == 0 && (c.form != .wide || c.stride == 1) &&
    (c.window || ws[c.start]? == some (0xd2800000 + c.dest))
   else match c.form with
    | .masked source finish =>
      !c.atEntry && c.start < finish && source < finish && source != c.start &&
      c.mask > 0 && c.mask < 65536 &&
      ws[c.start]? == some (0x53007c00 + c.dest + 32*c.input) &&
      let v := ws.getD source 0
      let r := dst v
      r < 16 && r != c.dest && (source > c.start || r != c.input) &&
      v == 0xd2800000 + c.mask*32 + r &&
      let either := fun a b => ws[finish]? == some (0x8a000000 + c.dest + 32*a + 65536*b)
      either c.dest r || either r c.dest
    | _ => c.mask == 0 &&
      (if c.atEntry then !c.child && c.dest == c.input && c.stride == 1
       else ws[c.start]? == some (0x53007c00 + c.dest + 32*c.input)))

def preservesScalarFlags (w : Nat) : Bool :=
  (w / 0x200000 == 0xd2800000 / 0x200000) ||
  [0x91000000,0xd1000000].contains (w &&& 0xffc00000) ||
  (w &&& 0xffe0fc00 == 0x53007c00) ||
  [0x9ac02000,0xaa000000,0x8a000000,0x8a200000,0xca000000].contains (w &&& 0xffe0fc00) ||
  (w &&& 0xffe00000 == 0x8b000000) ||
  ([0x4e083c00,0x4e183c00].contains (w &&& 0xfffffc00) && (src w < 8 || src w ≥ 16))

def scalar (w : Nat) : Bool :=
  preservesScalarFlags w || w &&& 0xffc00000 == 0xf1000000

def vec (r : Nat) := r < 8 || r ≥ 16

-- @ref LLP 0048.003#revision — reconstruct the author's vector
-- operations independently from the words, including the source
-- arrangement, low/high selection and old destination dependencies.
inductive VectorLogic where
  | andBits | bic | orBits | xor
  deriving DecidableEq

-- @ref LLP 0048.005#proposal — routing and halving have no
-- register effects beyond their ordinary explicit operands.
inductive Half where
  | add | sub | rounded
  deriving DecidableEq

inductive VectorOp where
  | route (d a : Nat) (b : Option Nat) (bits : Nat) (full : Bool) (base : Nat) (lanes : List Nat)
  | table (d a index count : Nat) (full keep : Bool)
  | modular (d a b bits : Nat) (full subtract : Bool)
  | halve (d a b bits : Nat) (full unsigned : Bool) (action : Half)
  | pairQ (d b base : Nat) (load : Bool) (mode : Nat) (delta : Int)
  | splat (d byte : Nat)
  | insert (d x lane : Nat)
  | extract (x a lane : Nat)
  | logic (op : VectorLogic) (d a b : Nat)
  | pair (d a bits : Nat) (full unsigned accumulate : Bool)
  | combine (d a b bits : Nat) (upper unsigned subtract wide : Bool)
  | narrow (d a bits : Nat) (upper round : Bool) (shift : Nat)
  | single (d base bytes : Nat) (load : Bool) (mode : Nat) (delta : Int)
  | tuple (d base bytes lane count fields : Nat) (load post : Bool)
  deriving DecidableEq

def routeOp (w : Nat) : Option VectorOp :=
  let d := dst w
  let a := src w
  let b := rhs w
  let q := bits w 30 1 == 1
  let n := 8 * 2^(bits w 22 2)
  let width := if q then 128 else 64
  let rev := w &&& 0xbf3ffc00
  let group := if rev == 0x0e200800 then 64 else if rev == 0x2e200800 then 32
    else if rev == 0x0e201800 then 16 else 0
  let count := width / n
  let pair := fun (size : Nat) (lanes : List Nat) =>
    some (VectorOp.route d a (some b) size q (w &&& 0xffe0fc00) lanes)
  if !vec d || !vec a then none
  else if n < group then
    let stride := group / n
    some (.route d a none n q (w &&& 0xfffffc00)
      ((List.range count).map fun i => (i / stride + 1) * stride - 1 - i % stride))
  else if !vec b then none
  else if w &&& 0xbfe08400 == 0x2e000000 && bits w 11 4 < width / 8 then
    pair 8 ((List.range (width / 8)).map fun i => bits w 11 4 + i)
  else if w &&& 0xbf208c00 == 0x0e000800 && count ≥ 2 then
    let side := bits w 14 1
    let ids := List.range count
    match bits w 12 2 with
    | 1 => pair n (ids.map fun i => 2*i + side)
    | 2 => pair n (ids.map fun i => i/2 * 2 + side + i%2 * count)
    | 3 => pair n (ids.map fun i => i/2 + side * (count/2) + i%2 * count)
    | _ => none
  else none

def laneOp (w : Nat) : Option VectorOp :=
  let d := dst w
  let a := src w
  let size := bits w 22 2
  let q := bits w 30 1 == 1
  let unsigned := bits w 29 1 == 1
  let n := 8 * 2^size
  let arith := w &&& 0x9f20fc00
  -- @ref LLP 0049.015.000#revision — four lengths, Q and miss policy.
  -- All implicitly encoded successors must lie in the private bank.
  let count := bits w 13 2 + 1
  if w < 2^32 && w &&& 0xbfe08c00 == 0x0e000000 && vec d && vec (rhs w) &&
      (List.range count).all (fun i => vec ((a+i)%32)) then
    some (.table d a (rhs w) count q (bits w 12 1 == 1))
  -- @ref LLP 0049.014.000#revision — for same-width ADD/SUB bit 29
  -- selects subtraction. Only the 128-bit form admits doublewords.
  else if arith == 0x0e208400 && (q || size < 3) && vec d && vec a && vec (rhs w) then
    some (.modular d a (rhs w) n q (bits w 29 1 == 1))
  else if [0x0e200400,0x0e201400,0x0e202400].contains arith && size < 3 &&
      vec d && vec a && vec (rhs w) then
    some (.halve d a (rhs w) n q unsigned
      (if arith == 0x0e200400 then .add else if arith == 0x0e201400 then .rounded else .sub))
  else if w &&& 0x9f3fbc00 == 0x0e202800 && size < 3 && vec d && vec a then
    some (.pair d a (8 * 2^size) q unsigned (bits w 14 1 == 1))
  else if w &&& 0x9f20cc00 == 0x0e200000 && size < 3 && vec d && vec a && vec (rhs w) then
    some (.combine d a (rhs w) (8 * 2^size) q unsigned (bits w 13 1 == 1) (bits w 12 1 == 1))
  else if w &&& 0xbfc0f400 == 0x0f008400 && vec d && vec a then
    let imm := bits w 16 6
    let n := if imm < 16 then 8 else if imm < 32 then 16 else 32
    if imm < 8 then none else some (.narrow d a n q (bits w 11 1 == 1) (2*n-imm))
  else none

#guard laneOp 0x4ea08484 == some (.modular 4 4 0 32 true false)
#guard laneOp 0x6ee18400 == some (.modular 0 0 1 64 true true)
#guard laneOp 0x2e218400 == some (.modular 0 0 1 8 false true)
#guard laneOp 0x0ee18400 == none
#guard laneOp 0x4ea88484 == none

def vectorAccess (w : Nat) : Option VectorOp :=
  let d := dst w
  let base := src w
  let load := bits w 22 1 == 1
  if base ≥ 16 || !vec d then none else
  if [0x3c800000,0xfc000000].contains (w &&& 0xfe800000) then
    let bytes := if bits w 23 1 == 1 then 16 else 8
    if bits w 24 1 == 1 then
      some (.single d base bytes load 2 (bytes * bits w 10 12 : Nat))
    else if bits w 21 1 == 0 && bits w 10 1 == 1 then
      some (.single d base bytes load (bits w 10 2) (signed (bits w 12 9) 9))
    else none
  else
    -- @ref LLP 0048.006#proposal — the opcode encodes both list
    -- length and ordering. Fixed forms reserve Rm. Immediate post
    -- indexing requires Rm=31. Other writebacks remain unavailable.
    let op := w &&& 0xbfbf0000
    let post := op == 0x0c9f0000
    let bytes := if bits w 30 1 == 1 then 16 else 8
    let lane := 2^(bits w 10 2)
    let (count, fields) := match bits w 12 4 with
      | 0 => (4,4)
      | 2 => (4,1)
      | 4 => (3,3)
      | 6 => (3,1)
      | 7 => (1,1)
      | 8 => (2,2)
      | 10 => (2,1)
      | _ => (0,0)
    if (post || op == 0x0c000000) && count > 0 && (fields == 1 || lane < bytes) &&
        d + count ≤ 32 && (List.range count).all (fun r => vec (d+r)) then
      some (.tuple d base bytes lane count fields load post)
    else none

def oldVector (w : Nat) : Option VectorOp :=
  let d := dst w
  let a := src w
  let b := rhs w
  let move := w &&& 0xfffffc00
  let logic := w &&& 0xffe0fc00
  if w &&& 0xfe000000 == 0xac000000 && vec d && vec (bits w 10 5) then
    some (.pairQ d (bits w 10 5) a (bits w 22 1 == 1) (bits w 23 2) (16 * signed (bits w 15 7) 7))
  else if w &&& 0xfff8fc00 == 0x4f00e400 then
    some (.splat d (32*bits w 16 3 + bits w 5 5))
  else if [0x4e081c00,0x4e181c00].contains move then some (.insert d a (bits w 20 1))
  else if [0x4e083c00,0x4e183c00].contains move then some (.extract d a (bits w 20 1))
  else if logic == 0x4e201c00 then some (.logic .andBits d a b)
  else if logic == 0x4e601c00 then some (.logic .bic d a b)
  else if logic == 0x4ea01c00 then some (.logic .orBits d a b)
  else if logic == 0x6e201c00 then some (.logic .xor d a b)
  else none

def decodeVector (w : Nat) :=
  (laneOp w).orElse fun _ => (routeOp w).orElse fun _ => (vectorAccess w).orElse fun _ => oldVector w

def vectorImage (words : Words) : List (Nat × VectorOp) :=
  words.zipIdx.filterMap fun (w,i) => (decodeVector w).map (i,·)

-- Only whole-register definitions are admitted. Even a D load or
-- a low narrowing operation defines the high half (zero). Insertion,
-- accumulation and a high narrow instead need the old destination.
private def deps (op : VectorOp) : Nat × Nat :=
  let reg := fun r : Nat => (2^r : Nat)
  let both := fun a b => reg a ||| reg b
  let data := fun (load : Bool) (rs : Nat) => if load then (0,rs) else (rs,0)
  match op with
  | .pair d a _ _ _ acc | .narrow d a _ acc _ _ =>
    (if acc then both d a else reg a, reg d)
  | .table d a index count _ keep =>
    let start := if keep then both d index else reg index
    ((List.range count).foldl (fun mask i => mask ||| reg ((a+i)%32)) start, reg d)
  | .route d a none .. => (reg a, reg d)
  | .route d a (some b) .. => (both a b, reg d)
  | .modular d a b .. | .halve d a b .. | .combine d a b .. | .logic _ d a b => (both a b,reg d)
  | .splat d _ => (0,reg d)
  | .insert d .. => (reg d,reg d)
  | .extract _ a _ => (reg a,0)
  | .single d _ _ load .. => data load (reg d)
  | .tuple d _ _ _ count _ load _ => data load ((2^count - 1) * reg d)
  | .pairQ d b _ load .. => data load (both d b)

-- @ref LLP 0048.003#revision — independently check a live-in mask
-- at every instruction, including joins and backedges. The harness
-- supplies the designated registers at the initial entry only.
def vectorReads (w outputs : Nat) :=
  if w == 0xd65f03c0 then outputs else (((decodeVector w).map deps).getD (0,0)).1
def vectorWrites (w : Nat) := (((decodeVector w).map deps).getD (0,0)).2
def vectorFits (available used : Nat) := available &&& used == used

def vectorFlow (ws : Words) (code : List Site) (live : List Nat) (inputs outputs : Nat) :=
  vectorFits 0xffff00ff (inputs ||| outputs) &&
  code.length == ws.length && live.length == ws.length && vectorFits inputs (live.getD 0 0) &&
  (List.range ws.length).all fun i =>
    let w := ws.getD i 0
    let before := live.getD i 0
    vectorFits 0xffff00ff (before ||| vectorWrites w) && vectorFits before (vectorReads w outputs) &&
    code[i]?.any fun s => s.op.edges.all fun edge =>
      edge.1 < live.length && vectorFits (before ||| vectorWrites w) (live.getD edge.1 0)

-- @ref LLP 0048.004#revision — replay a resolved outer use. An
-- earlier definition discharges a later read. An in-place update
-- needs the incoming value when no earlier definition exists.
structure RegisterProgram where
  start : Nat
  words : Words
  inputs : Nat
  outputs : Nat

def programStep (acc : Option (Nat × Nat)) (w : Nat) : Option (Nat × Nat) := do
  let (need,done) ← acc
  let op ← decodeVector w
  match op with
  | .single .. | .tuple .. | .pairQ .. | .insert .. | .extract .. => none
  | _ =>
    let (r,d) := deps op
    some (need ||| (r - (r &&& done)), done ||| d)

def programOK (ws : Words) (code : List Site) (p : RegisterProgram) :=
  let first := p.start
  let stop := first + p.words.length
  first < stop && stop ≤ ws.length && ws.length == code.length &&
  (ws.drop first).take p.words.length == p.words &&
  vectorFits 0xffff00ff (p.inputs ||| p.outputs) &&
  p.words.foldl programStep (some (0,0)) == some (p.inputs,p.outputs) &&
  code.zipIdx.all fun (s,i) =>
    (!(first ≤ i && i < stop) || s.op.edges == [(i+1,[])]) &&
    s.op.edges.all fun e => e.1 ≤ first || stop ≤ e.1 || i+1 == e.1

def orderedPrograms : Nat → List RegisterProgram → Bool
  | _, [] => true
  | pos, p :: ps => pos ≤ p.start && orderedPrograms (p.start+p.words.length) ps

def programsOK (ws : Words) (code : List Site) (requested : List (Nat × Nat))
    (ps : List RegisterProgram) :=
  ps.map (fun p => (p.start, p.words.length)) == requested &&
  orderedPrograms 0 ps && ps.all (programOK ws code)

def plain (w : Nat) : Bool :=
  (laneOp w).isSome || (routeOp w).isSome ||
  w &&& 0xffe0fc1f == 0x6b00001f ||
  w &&& 0xffc0001f == 0x3100001f ||
  (vec (dst w) && (w &&& 0xfff8fc00 == 0x4f00e400 ||
    ([0x4e081c00,0x4e181c00].contains (w &&& 0xfffffc00) && src w < 16) ||
    vec (src w) && vec (rhs w) && [0x4e201c00,0x4e601c00,0x4ea01c00,0x6e201c00].contains (w &&& 0xffe0fc00)))

def debitAt (cs : List Clock) (pc w : Nat) :=
  let found := cs.find? (fun c => c.live pc &&
    (if c.up then w == 0x91000000 + c.stride*1024 + 33*c.dest
     else w &&& 0xdfffffff == 0xd1000000 + c.stride*1024 + 33*c.dest))
  (found.map Clock.slot).getD 16

def freeReg (bs : Bases) (cs : List Clock) (pc r : Nat) :=
  !(bs.any (·.1 == r)) && !(cs.any fun c => c.dest == r && c.owns pc && !(c.window && pc == c.start))

def reads (w : Nat) := bits w 22 1 == 1

end Laser.RegionCredits
