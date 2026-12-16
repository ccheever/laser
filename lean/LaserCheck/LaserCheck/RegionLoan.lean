-- @ref LLP 0047.001#follow-the-validated-field — local, conditional
-- evidence. The CLI appends literal data and instantiates these theorems.
import LaserCheck.RegionBounds

namespace Laser.RegionLoan
open RegionBounds

-- All PCs here are word indices. A certificate describes roles. Unknown
-- operations fail the projection rather than supplying a guard.
structure Scan where
  head : Nat
  last : Nat
  reject : Nat
  cursor : Nat
  index : Nat
  cap : Nat
  counter : Nat
  stride : Nat
  group : Nat
  lengthReg : Nat
  skip : Option Nat
  deriving Repr

inductive Op where
  | low (k : Nat)
  | cmp | hs | sub | subs | ne | nz | bad
  deriving DecidableEq, Repr

def disp (bits pc dest : Nat) := ((dest + 2^bits - pc) % 2^bits) * 32

def decode (s : Scan) (pc w : Nat) : Op :=
  let dec := 1024*s.stride + 33*s.counter
  let k := (w/2^19)%32
  if k < 8 && w == 0x37000000 + k*2^19 + disp 14 pc s.reject + s.index then .low k
  else if w == 0x6b00001f + 32*s.index + 65536*s.cap then .cmp
  else if w == 0x54000002 + disp 19 pc s.reject then .hs
  else if w == 0xd1000000 + dec then .sub
  else if w == 0xf1000000 + dec then .subs
  else if w == 0x54000001 + disp 19 pc s.head then .ne
  else if w == 0xb5000000 + disp 19 pc s.head + s.counter then .nz
  else .bad

def body (s : Scan) (code : List Nat) : List Op :=
  (List.range (s.last-s.head)).map fun j =>
    let pc := s.head+1+j
    decode s pc (code[pc]?.getD 0)

def scanOK (s : Scan) (code : List Nat) : Bool :=
  let regs := [s.cursor,s.index,s.cap,s.counter]
  regs.all (· < 16) && regs.eraseDups.length == 4 &&
  0 < s.stride && s.stride < 64 && 0 < s.group &&
  s.head < s.last && s.last+1 < code.length && s.reject < code.length &&
  (s.reject < s.head || s.reject > s.last+1) &&
  code[s.head]? == some (0xb8400400 + 16384*s.stride + 32*s.cursor + s.index)

-- A W load is zero-extended. x and cap are its unsigned value and
-- the unsigned comparison bound. Only C and Z can affect these exits.
-- SUB is evaluated on a counter with at least one full group left.
-- Reject a second decrement, regardless of its flags.
inductive Exit where
  | more (n : Nat)
  | done (n : Nat)
  | invalid
  deriving DecidableEq, Repr

def eval (stride x cap n : Nat) (c z used : Bool) (ops : List Op) : Exit :=
  match ops with
  | [.ne] => if z then .done n else .more n
  | [.nz] => if n == 0 then .done n else .more n
  | .low k :: t => if x / 2^k % 2 = 0 then eval stride x cap n c z used t else .invalid
  | .cmp :: t => eval stride x cap n (decide (cap ≤ x)) (x == cap) used t
  | .hs :: t => if c then .invalid else eval stride x cap n c z used t
  | .sub :: t => if used then .invalid else eval stride x cap (n-stride) c z true t
  | .subs :: t => if used then .invalid else
      eval stride x cap (n-stride) (decide (stride ≤ n)) (n == stride) true t
  | _ => .invalid

def Meaning (stride group : Nat) (ops : List Op) : Prop :=
  ∀ x cap n c z, stride ≤ n →
    eval stride x cap n c z false ops =
      if x < cap ∧ x % group = 0 then
        if n = stride then .done 0 else .more (n-stride)
      else .invalid

-- Trace of a completion. The operation list comes from the words.
-- Each iteration reads the field at the current post-increment cursor.
-- Count zero at entry is handled separately by a vacuous validation.
inductive Complete (s : Scan) (ops : List Op) (input : Nat → Nat) (cap : Nat) :
    Nat → Nat → Prop where
  | last {p n c z left} : 0 < n →
      eval s.stride (input p) cap n c z false ops = .done left →
      Complete s ops input cap p n
  | next {p n c z left} : 0 < n →
      eval s.stride (input p) cap n c z false ops = .more left →
      Complete s ops input cap (p+s.stride) left → Complete s ops input cap p n

theorem covered {s : Scan} {ops : List Op} {input : Nat → Nat} {cap p n : Nat}
    (good : Meaning s.stride s.group ops)
    (trace : Complete s ops input cap p n)
    (multiple : s.stride ∣ n)
    (seen : Walk s.stride (fun i => input i < cap ∧ input i % s.group = 0) p) :
    Walk s.stride (fun i => input i < cap ∧ input i % s.group = 0) (p+n) := by
  induction trace with
  | @last p n c z left pos branch =>
    rw [good _ _ _ _ _ (Nat.le_of_dvd pos multiple)] at branch
    split at branch
    · rename_i ok
      split at branch
      · rename_i eq
        rw [eq]
        exact seen.visit ok
      · contradiction
    · contradiction
  | @next p n c z left pos branch more ih =>
    have room := Nat.le_of_dvd pos multiple
    rw [good _ _ _ _ _ room] at branch
    split at branch
    · rename_i ok
      split at branch
      · contradiction
      · cases branch
        have next := ih (Nat.dvd_sub multiple (Nat.dvd_refl _)) (seen.visit ok)
        rwa [show p + s.stride + (n-s.stride) = p+n by omega] at next
    · contradiction

-- Two-lane reload and exact requested touch. Registers at the use
-- cutpoint name the immutable cursor and the start of the target.
structure Claim where
  source : Nat
  target : Nat
  reload : Nat
  cursor : Nat
  base : Nat
  lane : Nat
  add : Nat
  access : Nat
  width : Nat
  bytes : Nat
  store : Bool

inductive Value where
  | unknown | base | field (lane : Nat) | addr (lane pc width : Nat)

-- Only two kinds of target access in this projection. Track all
-- scalar writes, even intermediate loads before a requested store.
def touch (w : Nat) : Option (Nat × Bool) :=
  if w/1024 == 0xf9400000/1024 then some (8,false)
  else if w/1024 == 0xf9000000/1024 then some (8,true)
  else if w/32768 == 0xad400000/32768 && w%32 != w/1024%32 then some (32,false)
  else none

def put (r : Nat → Value) (d : Nat) (v : Value) : Nat → Value :=
  fun i => if i = d then v else r i

structure Touch where
  pc : Nat
  lane : Nat
  add : Nat
  scale : Nat
  bytes : Nat
  store : Bool
  deriving DecidableEq

def expected (q : Claim) : Touch :=
  ⟨q.access,q.lane,q.add,q.width,q.bytes,q.store⟩

def follow (pc : Nat) (r : Nat → Value) : List Nat → Option Touch
  | [] => none
  | w :: rest =>
    let d := w%32
    let base := w/32%32
    let i := w/65536%32
    let shift := w/1024%64
    if w == 0x8b000000 + 65536*i + 1024*shift + 32*base+d then
      match r base, r i with
      | .base, .field lane =>
        if d < 16 then follow (pc+1) (put r d (.addr lane pc (2^shift))) rest else none
      | _, _ => none
    else
      match touch w, r base with
      | some (bytes,store), .addr lane add scale =>
        if rest.isEmpty then some ⟨pc,lane,add,scale,bytes,store⟩
        else if bytes == 8 && scale == 8 then
          follow (pc+1) (if store then r else put r d .unknown) rest
        else none
      | _, _ => none

def consumer (q : Claim) (code : List Nat) : Option Touch :=
  let w := code[q.reload]?.getD 0
  let a := w%32
  let b := w/1024%32
  let regs := [a,b,q.cursor,q.base]
  let pair := 1024*b + 32*q.cursor + a
  if regs.all (· < 16) && regs.eraseDups.length == 4 &&
    q.source != q.target && q.width == 8 &&
    (w == 0x29400000 + pair || w == 0x28c10000 + pair) &&
    q.reload < q.add && q.add < q.access && q.access < code.length then
    follow (q.reload+1)
      (put (put (put (fun _ => .unknown) q.base .base) a (.field 0)) b (.field 1))
      ((code.drop (q.reload+1)).take (q.access-q.reload))
  else none

-- Project just the two participating views. Edits to any third,
-- disjoint view are invisible. The frame is over storage identities. Physical separation,
-- nonwrapping addresses and the absence of additional writers are ABI
-- obligations. Any number of already bounded writes to the edit view
-- preserve this immutable snapshot, including repeated exchanges.
abbrev Memory := Nat → Nat → Nat

inductive Updates (dest limit : Nat) (start : Memory) : Memory → Prop where
  | refl : Updates dest limit start start
  | write {mem : Memory} {offset size : Nat} (bytes : Nat → Nat) :
      Updates dest limit start mem → offset + size ≤ limit →
      Updates dest limit start (fun key i =>
        if key = dest ∧ offset ≤ i ∧ i < offset+size then bytes (i-offset) else mem key i)

theorem frame {dest limit : Nat} {start now : Memory}
    (steps : Updates dest limit start now) {src : Nat} (hne : src ≠ dest) :
    now src = start src := by
  induction steps with
  | refl => rfl
  | write bytes prev fits ih => funext i; simp [hne, ih]

-- A u32 cell of the snapshot is abstract. Only equality of its four
-- bytes across the loan matters here.
def load (mem : Memory) (key i : Nat) :=
  let b := mem key
  b (4*i) + 256*b (4*i+1) + 65536*b (4*i+2) + 16777216*b (4*i+3)

-- Check a proposed set of PCs reachable from entry before the
-- validation fallthrough. A CBZ on the remaining count can skip an
-- empty scan. Its operand at that cutpoint must equal the extent.
def target (bits pc w : Nat) : Option Nat :=
  let size := 2^bits
  let d := w % size
  if d < size/2 then some (pc+d)
  else if pc+d < size then none else some (pc+d-size)

def successors (pc w : Nat) : Option (List Nat) := do
  let b := w/2^24
  if w == 0xd65f03c0 then return []
  if w/2^26 == 5 then return [← target 26 pc w]
  if [0x54,0x34,0x35,0xb4,0xb5].contains b then return [← target 19 pc (w/32),pc+1]
  if [0x36,0x37,0xb6,0xb7].contains b then return [← target 14 pc (w/32),pc+1]
  if [0x28,0x29,0x31,0x4e,0x4f,0x53,0x6b,0x6e,0x8a,0x8b,0x91,0x9a,
      0xaa,0xad,0xb8,0xca,0xd1,0xd2,0xf1,0xf9].contains b then return [pc+1]
  none

def emptySkip (s : Scan) (pc w to : Nat) : Bool :=
  s.skip == some pc && pc < s.head && to == s.last+1 && to != pc+1 &&
  w == 0xb4000000 + disp 19 pc to + s.counter

def finish (s : Scan) (pc to : Nat) : Bool := pc == s.last && to == pc+1

def entryOK (first last pc to : Nat) : Bool :=
  to ≤ first || last < to || pc+1 == to

def edgeOK (s : Scan) (q : Claim) (cold : Nat) (code : List Nat) (pc to : Nat) : Bool :=
  to < code.length && entryOK s.head s.last pc to && entryOK q.reload q.access pc to &&
    (!cold.testBit pc || cold.testBit to || finish s pc to ||
      emptySkip s pc (code[pc]?.getD 0) to)

def atPC (s : Scan) (q : Claim) (cold : Nat) (code : List Nat) (pc : Nat) : Bool :=
  match successors pc (code[pc]?.getD 0) with
  | none => false
  | some edges => edges.all (edgeOK s q cold code pc)

def cutOK (s : Scan) (q : Claim) (cold : Nat) (code : List Nat) : Bool :=
  cold.testBit 0 && !cold.testBit q.reload &&
    (List.range code.length).all (atPC s q cold code)

-- A path in the projection. At a completion edge assume the scan
-- actually ran from the specified cursor and counter. At an empty
-- shortcut assume the tested register was the length. No assumption
-- that completion dominates the reload or that any index is valid.
inductive Path (s : Scan) (code : List Nat) (xs : Nat → Nat) (cap extent : Nat) :
    Nat → Prop where
  | entry : Path s code xs cap extent 0
  | step {pc to : Nat} {edges : List Nat} :
      Path s code xs cap extent pc → pc < code.length →
      successors pc (code[pc]?.getD 0) = some edges → to ∈ edges →
      (finish s pc to → Complete s (body s code) xs cap 0 extent) →
      (emptySkip s pc (code[pc]?.getD 0) to → extent = 0) →
      Path s code xs cap extent to

theorem crossing {s : Scan} {code : List Nat} {q : Claim} {cold pc cap extent : Nat}
    {xs : Nat → Nat} (cut : cutOK s q cold code)
    (path : Path s code xs cap extent pc) (nonempty : 0 < extent)
    (hot : cold.testBit pc = false) : Complete s (body s code) xs cap 0 extent := by
  simp only [cutOK, Bool.and_eq_true, List.all_eq_true, List.mem_range] at cut
  induction path with
  | entry => simp [cut.1.1] at hot
  | @step pc to edges _ inside succ mem done skip ih =>
    have h := cut.2 pc inside
    simp [atPC,succ,List.all_eq_true] at h
    have arc := h to mem
    cases hpc : cold.testBit pc with
    | false => exact ih hpc
    | true =>
      simp [edgeOK, hpc, hot] at arc
      rcases arc.2 with yes | no
      · exact done yes
      · have := skip no; omega

structure Assumptions (s : Scan) (q : Claim) (code : List Nat)
    (start now : Memory) (extent cap pos : Nat) : Prop where
  -- Enter the scan with cursor 0 and counter extent. The acceptance
  -- trace must reach the completion edge in the current invocation.
  path : Path s code (load start q.source) cap extent q.reload
  records : s.stride ∣ extent
  groups : s.group ∣ cap
  edits : Updates q.target (cap*q.width) start now
  -- At the paired reload the cursor addresses source element pos.
  pair : pos+2 ≤ extent
  slot : s.stride ∣ pos+q.lane

theorem extentBound {s : Scan} {q : Claim} {code : List Nat}
    {cold : Nat} (cut : cutOK s q cold code)
    (meaning : Meaning s.stride s.group (body s code))
    (apart : q.source ≠ q.target) (lane : q.lane < 2)
    (fits : q.bytes ≤ s.group*q.width)
    {start now : Memory} {extent cap pos : Nat}
    (h : Assumptions s q code start now extent cap pos) :
    load now q.source (pos+q.lane) * q.width + q.bytes ≤ cap*q.width := by
  have positive : 0 < extent := by have := h.pair; omega
  have hot : cold.testBit q.reload = false := by
    simp only [cutOK, Bool.and_eq_true, Bool.not_eq_true'] at cut
    exact cut.1.2
  have walk := covered meaning (crossing cut h.path positive hot) h.records .empty
  rw [Nat.zero_add] at walk
  have hi : pos + q.lane < extent := by have := h.pair; omega
  have bound := walk.read h.slot hi
  have same := frame h.edits apart
  have heq : load now q.source = load start q.source := by
    funext i
    simp [load, same]
  rw [heq]
  exact groupedBytes (Nat.dvd_of_mod_eq_zero bound.2) h.groups bound.1 fits


-- A nonempty example in the projection. A route witnesses
-- reachability in the decoded graph, without claiming feasibility
-- of every branch in the full ISA. The complete scan is real in eval.
-- A nonempty witness must follow the nonzero edge of every CBZ
-- or CBNZ on the entry length before the scan. As with emptySkip,
-- the length register must still hold the extent at those tests.
def lenEdge (s : Scan) (pc w to : Nat) : Bool :=
  let top := w/2^24
  if pc < s.head && w%32 == s.lengthReg && [0x34,0x35,0xb4,0xb5].contains top then
    if top%2 == 0 then to == pc+1 else target 19 pc (w/32) == some to
  else true

def routeOK (s : Scan) (code : List Nat) (goal : Nat) (pc : Nat) : List Nat → Bool
  | [] => pc == goal
  | to :: rest =>
    let w := code[pc]?.getD 0
    match successors pc w with
    | none => false
    | some edges =>
      pc < code.length && edges.contains to && !emptySkip s pc w to && lenEdge s pc w to &&
        routeOK s code goal to rest

theorem followRoute {s : Scan} {code : List Nat} {xs : Nat → Nat}
    {extent cap pc goal : Nat} {route : List Nat}
    (scan : Complete s (body s code) xs cap 0 extent) (path : Path s code xs cap extent pc)
    (ok : routeOK s code goal pc route) : Path s code xs cap extent goal := by
  induction route generalizing pc with
  | nil =>
    simp [routeOK] at ok
    exact ok ▸ path
  | cons to rest ih =>
    simp only [routeOK] at ok
    split at ok
    · contradiction
    · rename_i es succ
      simp at ok
      exact ih (.step path ok.1.1.1.1 succ ok.1.1.1.2 (fun _ => scan)
        (by simp [ok.1.1.2])) ok.2

def endpoint (q : Claim) (code : List Nat) (mem : Memory) (pos : Nat) : Option Nat :=
  (consumer q code).map fun a => load mem q.source (pos+a.lane)*a.scale + a.bytes

theorem decodedBound {s : Scan} {code : List Nat} {q : Claim} {cold : Nat}
    (cut : cutOK s q cold code) (meaning : Meaning s.stride s.group (body s code))
    (decoded : consumer q code = some (expected q))
    (apart : q.source ≠ q.target) (lane : q.lane < 2)
    (fits : q.bytes ≤ s.group*q.width)
    {start now : Memory} {extent cap pos : Nat}
    (h : Assumptions s q code start now extent cap pos) :
    ∃ n, endpoint q code now pos = some n ∧ n ≤ cap*q.width := by
  refine ⟨_, ?_, extentBound cut meaning apart lane fits h⟩
  rw [endpoint, decoded]
  rfl

-- This statement and its proof script are fixed. Only numbers, the
-- proposed operation list and a Boolean in the instance are supplied.
structure Checked (s : Scan) (q : Claim) (cold : Nat) (code : List Nat) : Prop where
  slice : code.length ≤ 4096 ∧ s.last < q.reload
  scan : scanOK s code
  edges : cutOK s q cold code
  access : consumer q code = some (expected q)
  semantics : Meaning s.stride s.group (body s code)
  projectedExample : ∃ start now extent cap pos, Assumptions s q code start now extent cap pos
  bound : ∀ {start now extent cap pos},
    Assumptions s q code start now extent cap pos →
    ∃ n, endpoint q code now pos = some n ∧ n ≤ cap*q.width

theorem possibleScan {s : Scan} {ops : List Op} (h : Meaning s.stride s.group ops)
    (step : 0 < s.stride) (group : 0 < s.group) :
    Complete s ops (fun _ => 0) s.group 0 (s.stride+s.stride) := by
  apply Complete.next (c := false) (z := false) (left := s.stride) (by omega)
  · rw [h _ _ _ _ _ (by omega)]
    simp [group, show s.stride ≠ 0 by omega]
  apply Complete.last (c := false) (z := false) (left := 0) step
  rw [h _ _ _ _ _ (by omega)]
  simp [group]

-- Pick a position from which the chosen lane is a record start.
def samplePosition (s : Scan) (q : Claim) := (s.stride - q.lane % s.stride) % s.stride

theorem projectedExample {s : Scan} {q : Claim} {code route : List Nat}
    (h : Meaning s.stride s.group (body s code))
    (step : 0 < s.stride) (group : 0 < s.group)
    (slot : s.stride ∣ samplePosition s q + q.lane)
    (room : samplePosition s q + 2 ≤ s.stride+s.stride)
    (ok : routeOK s code q.reload 0 route) :
    ∃ start now extent cap pos, Assumptions s q code start now extent cap pos := by
  have accept := possibleScan h step group
  let mem : Memory := fun _ _ => 0
  have zero : load mem q.source = fun _ => 0 := by funext i; simp [mem, load]
  rw [← zero] at accept
  exact ⟨mem,mem,_,s.group,samplePosition s q,followRoute accept .entry ok,
    Nat.dvd_add (Nat.dvd_refl _) (Nat.dvd_refl _), Nat.dvd_refl _,.refl,room,slot⟩

end Laser.RegionLoan
