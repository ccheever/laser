import LaserCheck.RegionBlocks

namespace Laser.RegionCredits

-- @ref LLP 0047.010.003#revision — the checked source supplies a
-- register assignment and the names of occurrences in that image.
-- Reconstruct the physical effects separately, including unnamed
-- operands. Each tag is slot * 64 + register. Slot zero is raw.
-- A read mask loses order, e.g. bic d,a,b vs bic d,b,a.
-- The typed IR supplies ordered roles. Vector roles are already
-- checked separately by vectorImage. Branch destinations and
-- immediates are outside this register-only comparison.
inductive ScalarOperands where
  | ret
  | jump
  | test (r bits : Nat)
  | move (d : Nat)
  | unary (d a bytes : Nat)
  | binary (d a b : Nat)
  | compare (a : Nat) (b : Option Nat)
  | access (load : Bool) (bytes d : Nat) (second : Option Nat) (base mode : Nat)
  deriving DecidableEq

structure Placement where
  locations : List Nat
  initial : List Nat
  results : List Nat
  operands : List (Option ScalarOperands)
  named : List (List Nat)

namespace Placement
def bit (r : Nat) : Nat := 2^r
def regs (tags : List Nat) := tags.foldl (fun m t => m ||| bit (t%64)) 0
def namedAt (p : Placement) (pc r : Nat) :=
  ((p.named.getD pc []).find? (fun t => t%64 == r)).getD r

def scalarOperands (w : Nat) : Option ScalarOperands := Id.run do
  let d := dst w
  let a := src w
  let b := rhs w
  if w == 0xd65f03c0 then return some .ret
  if w &&& 0xff00001c == 0x54000000 || w &&& 0xfc000000 == 0x14000000 then return some .jump
  if compareW w && a < 16 && b < 16 then return some (.compare a (some b))
  if w &&& 0xffc0001f == 0x3100001f && a < 16 then return some (.compare a none)
  if d ≥ 16 then return none
  if [0x34000000,0x36000000].contains (w &&& 0x7e000000) then
    return some (.test d (if bits w 31 1 == 0 then 32 else 64))
  if w &&& 0xffe00000 == 0xd2800000 then return some (.move d)
  if a ≥ 16 then return none
  if [0x91000000,0xd1000000,0xf1000000].contains (w &&& 0xffc00000) then
    return some (.unary d a 8)
  if w &&& 0xffe0fc00 == 0x53007c00 then return some (.unary d a 4)
  if b < 16 && (w &&& 0xffe00000 == 0x8b000000 ||
    [0x9ac02000,0xaa000000,0x8a000000,0x8a200000,0xca000000].contains (w &&& 0xffe0fc00))
    then return some (.binary d a b)
  if pairWord w && !vectorPair w && bits w 23 2 != 0 && bits w 10 5 < 16 then
    return some (.access (reads w) (if bits w 31 1 == 0 then 4 else 8)
      d (some (bits w 10 5)) a (bits w 23 2))
  let unit := match w &&& 0xfe800000 with
    | 0x38000000 => 1
    | 0xb8000000 => 4
    | 0xf8000000 => 8
    | _ => 0
  if unit == 0 then return none
  if bits w 24 1 == 1 then return some (.access (reads w) unit d none a 2)
  if bits w 21 1 == 0 && bits w 10 1 == 1 then
    return some (.access (reads w) unit d none a (bits w 10 2))
  return none

-- Mask pair (read, written). W defines the whole X. Vector dependencies
-- include preserved lanes. Exclude unsupported bases and non-temporal pairs.
def effects (w outputs : Nat) : Option (Nat × Nat) := Id.run do
  if let some op := decodeVector w then
    let (x,y) := match op with
      | .extract x .. => (0,bit x)
      | .insert _ x _ => (bit x,0)
      | .pairQ _ _ base _ mode _ | .single _ base _ _ mode _ =>
        (bit base, if mode == 2 then 0 else bit base)
      | .tuple _ base _ _ _ _ _ post => (bit base, if post then bit base else 0)
      | _ => (0,0)
    if (x ||| y) ≥ 65536 || (pairWord w && bits w 23 2 == 0) then return none
    return some (x ||| (vectorReads w 0 <<< 16),y ||| (vectorWrites w <<< 16))
  let some op := scalarOperands w | return none
  return some (match op with
    | .ret => (outputs,0)
    | .jump => (0,0)
    | .test r _ => (bit r,0)
    | .move d => (0,bit d)
    | .unary d a _ => (bit a,bit d)
    | .binary d a b => (bit a ||| bit b,bit d)
    | .compare a b => (bit a ||| (b.map bit).getD 0,0)
    | .access load _ d second base mode =>
      let data := bit d ||| (second.map bit).getD 0
      let wb := if mode == 2 then 0 else bit base
      if load then (bit base,wb ||| data) else (bit base ||| data,wb))

def convention (p : Placement) (inputs outputs : List Nat) :=
  p.initial.map (·%64) == inputs && p.results.map (·%64) == outputs

def physical (p : Placement) (w : Nat) :=
  (effects w (regs p.results)).getD (0,0)

def placed (p : Placement) (t : Nat) :=
  let r := t%64
  let n := t/64
  r < 48 && (r < 24 || 32 ≤ r) && (n == 0 || p.locations[n-1]? == some r)

def unique (p : Placement) (tags : List Nat) :=
  (tags.map (·%64)).Nodup && tags.all p.placed

-- The parser states which logical handles the author used. Demand
-- the declared physical bank, an actual use or definition, and
-- agreement with the complete ordered image. Return tags are
-- supplied by the header, even on a cold exit.
def shape (p : Placement) (ws : Words) : Bool :=
  (p.locations.all (· < 48)) && !p.locations.isEmpty && p.operands == ws.map scalarOperands && p.named.length == ws.length &&
  p.unique p.initial && p.unique p.results &&
  (p.locations.zipIdx.all fun ⟨r,i⟩ =>
    let t := (i+1)*64+r
    r < 48 && (p.initial.contains t || p.named.any (·.contains t))) &&
  ws.zipIdx.all fun ⟨w,pc⟩ =>
    let tags := p.named.getD pc []
    (effects w (regs p.results)).any fun ⟨use,write⟩ =>
      p.unique tags && tags.all (fun t => t ≥ 64 && (use ||| write).testBit (t%64)) &&
      (w != 0xd65f03c0 || tags == p.results.filter (· ≥ 64))

def last (p : Placement) (r : Nat) : List Arc → Option Nat
  | [] => p.initial.find? (fun t => t%64 == r)
  | e::rest =>
    if (p.physical e.w).2.testBit r then some (p.namedAt e.pc r) else p.last r rest

def OnPaths (p : Placement) (ws : Words) (code : List Site) :=
  ∀ pc path, Walk ws code pc path → pc < code.length →
    ∀ r ∈ p.locations, (p.physical (ws.getD pc 0)).1.testBit r →
      p.last r path = some (p.namedAt pc r)

def supplied (p : Placement) (ws : Words) (before : List (List Nat)) (pc t : Nat) :=
  let r := t%64
  if (p.physical (ws.getD pc 0)).2.testBit r then p.namedAt pc r == t
  else (before.getD pc []).contains t

def valid (p : Placement) (ws : Words) (code : List Site) (before : List (List Nat)) :=
  ws.length == code.length && before.length == code.length && p.shape ws &&
  ((before.getD 0 []).all fun t => p.initial.find? (fun x => x%64 == t%64) == some t) &&
  (List.range code.length).all fun pc =>
    let need := before.getD pc []
    let used := (p.physical (ws.getD pc 0)).1
    p.unique need &&
    (p.locations.all fun r => !used.testBit r || need.contains (p.namedAt pc r)) &&
    (code[pc]?.any fun s => s.op.edges.all fun e =>
      (before.getD e.1 []).all (p.supplied ws before pc))

theorem follows {p : Placement} {ws code before} (ok : p.valid ws code before) :
    p.shape ws ∧ p.OnPaths ws code := by
  simp only [valid, Bool.and_eq_true] at ok
  obtain ⟨⟨⟨_,shapeOK⟩,start⟩,steps⟩ := ok
  have held : ∀ pc path, Walk ws code pc path →
      ∀ t ∈ before.getD pc [], p.last (t%64) path = some t := by
    intro pc path walk
    induction walk with
    | start =>
      intro t mem
      exact beq_iff_eq.mp (List.all_eq_true.mp start t mem)
    | @next i prev s to gain _ here edge ih =>
      intro t mem
      have h := List.all_eq_true.mp steps i
        (List.mem_range.mpr (List.getElem?_eq_some_iff.mp here).choose)
      simp only [Bool.and_eq_true,here,Option.any_some] at h
      have suppliedOK := List.all_eq_true.mp (List.all_eq_true.mp h.2 (to,gain) edge) t mem
      simp only [supplied] at suppliedOK
      rw [last]
      dsimp only
      split <;> rename_i test
      · rw [ite_eq_left test] at suppliedOK
        exact congrArg some (beq_iff_eq.mp suppliedOK)
      · rw [ite_eq_right test] at suppliedOK
        exact ih _ (List.contains_iff_mem.mp suppliedOK)
  refine ⟨shapeOK, ?_⟩
  intro pc path walk bound r member read
  have h := List.all_eq_true.mp steps pc (List.mem_range.mpr bound)
  simp only [Bool.and_eq_true] at h
  have need := List.all_eq_true.mp h.1.2 r member
  simp only [read,Bool.not_true,Bool.false_or,List.contains_iff_mem] at need
  have onPath := held _ _ walk _ need
  have rr : r < 48 := by
    have info := shapeOK
    simp only [shape, Bool.and_eq_true] at info
    exact of_decide_eq_true (List.all_eq_true.mp info.1.1.1.1.1.1.1 r member)
  have num : p.namedAt pc r % 64 = r := by
    unfold namedAt
    cases found : (p.named.getD pc []).find? (fun t => t%64 == r) with
    | none => exact Nat.mod_eq_of_lt (show r < 64 by omega)
    | some v =>
      have h := List.find?_some found
      exact beq_iff_eq.mp (show (v%64 == r) = true from h)
  rw [num] at onPath
  exact onPath

end Placement
end Laser.RegionCredits
