import Derive.Cert
import Derive.Json.Block

/-!
[inferred] The certificate instance for JSON stage 1 (data only) and its
per-kernel obligations as `Prop`s. The reference's five-bit step factors into
the stages the block algorithm computes:

| Stage | State | Rung | Block form |
|---|---|---|---|
| A escape | `escaped` | 3 on Bool → Bool maps (transition composition of one bit) | subtract/XOR trick |
| B string | `inside` | 3, parity under XOR | six-shift prefix XOR |
| C predecessor | `boundary` | 2, window of one | `(N <<< 1) ||| carry` |
| D index, refusal | `failed`, `any` | pointwise, then OR reductions | mask algebra, `!= 0` |

Obligations O1–O3 tie the certificates to the reference. O4–O8 are the
block algorithm's word-level facts; each is a loop-free statement about
fixed-width values (a 64-bit word, a byte, a few Bools). O9 instantiates
library lemma (h)'s hypotheses; it is the only obligation with a bounded loop
(64 steps), and it should follow from O1 and O4–O7 with library lemmas (c),
(e), (f), (i) and (j), without induction over input. O2 and O3 are not used by
this serial-across-blocks schedule; they are what a block-parallel schedule
needs (lemmas (a), (b), (d)). NOTES.md classifies each.
-/
namespace Derive.Json.Cert
open Derive Derive.Json Derive.Json.Block Derive.Bulk

/-! ## Stages -/

/-- A: escape state; each byte goes on with whether it is an unescaped quote. -/
def stageA : Stage Bool Byte (Byte × Bool) where
  step e b := b == backslash && !e
  out e b := (b, b == quote && !e)

/-- B: string state; each byte goes on with the state before it. -/
def stageB : Stage Bool (Byte × Bool) (Byte × Bool × Bool) where
  step n bq := n != bq.2
  out n bq := (bq.1, bq.2, n)

/-- C: predecessor boundary; each byte goes on with its outputs: emitted,
and a raw control inside a string. -/
def stageC : Stage Bool (Byte × Bool × Bool) (Bool × Bool) where
  step _ x := isWs x.1 || isOp x.1 || x.2.1
  out bd x := (!x.2.2 && (isOp x.1 || (!isWs x.1 && bd)), x.2.2 && isCtrl x.1)

/-- D: the two sticky reductions. -/
def stageD : Stage (Bool × Bool) (Bool × Bool) Unit where
  step fa o := (fa.1 || o.2, fa.2 || o.1)
  out _ _ := ()

def staged : Stage (((Bool × Bool) × Bool) × Bool × Bool) Byte Unit :=
  ((stageA.compose stageB).compose stageC).compose stageD

def toStaged (s : State) : ((Bool × Bool) × Bool) × Bool × Bool :=
  (((s.escaped, s.inside), s.boundary), s.failed, s.any)

/-! ## Certificates (data) -/

/-- A Bool → Bool map as its values at `false` and `true`. -/
abbrev BoolMap := Bool × Bool

def BoolMap.apply (m : BoolMap) (e : Bool) : Bool := if e then m.2 else m.1

/-- A: summaries are the four maps of one bit; `op m n` is "m, then n". A
segment of `k` backslashes maps `e` to `e` xor odd `k`; any other byte
resets, so every summary is constant, the identity, or negation. -/
def certA : MonoidCert Bool Byte BoolMap where
  op m n := (n.apply m.1, n.apply m.2)
  e := (false, true)
  h b := if b == backslash then (true, false) else (false, false)
  valid _ _ := true
  act e m := m.apply e
  N := maxLength

/-- B: parity of unescaped quotes. -/
def certB : MonoidCert Bool (Byte × Bool) Bool where
  op := xor
  e := false
  h bq := bq.2
  valid _ _ := true
  act := xor
  N := maxLength

/-- C: the predecessor's class, window one; before the input the padding
element is a space, which is a boundary. -/
def certC : WindowCert Bool (Byte × Bool × Bool) where
  k := 1
  pad := (space, false, false)
  stateOf w := match w with
    | [x] => isWs x.1 || isOp x.1 || x.2.1
    | _ => true

/-- D: componentwise OR. -/
def certD : MonoidCert (Bool × Bool) (Bool × Bool) (Bool × Bool) where
  op m n := (m.1 || n.1, m.2 || n.2)
  e := (false, false)
  h o := (o.2, o.1)
  valid _ _ := true
  act s m := (s.1 || m.1, s.2 || m.2)
  N := maxLength

/-- The block carry's meaning. The scalar carry is constrained only outside a
string, which admits the fast path's stale value. -/
def rel (c : Carry) (s : State) : Prop :=
  c.escape = s.escaped ∧ c.inside = s.inside ∧ (s.inside = false → c.scalar = !s.boundary)

def π (s : State) : Bool × Bool × Bool := (s.inside, s.failed, s.any)

/-! ## Per-kernel obligations -/

/-- O1. The reference's step is the staged composition. Byte × 5 bits. -/
def O1_staging : Prop := ∀ s b, toStaged (step s b) = staged.step (toStaged s) b

/-- O1'. The reference's emission is stage C's first output in that composition. -/
def O1_emit : Prop := ∀ s b,
  emit s b = (stageC.out s.boundary ((stageA.compose stageB).out (s.escaped, s.inside) b)).1

/-- O2. The three monoid certificates meet §3.3 for their stage steps. -/
def O2_monoids : Prop :=
  certA.Obligations stageA.step ∧ certB.Obligations stageB.step ∧ certD.Obligations stageD.step

/-- O3. The window certificate meets rung 2 for stage C, from the reference's
initial boundary. -/
def O3_window : Prop := certC.Obligations true stageC.step

/-- O4. The escape trick is a packed scan of stage A over backslash lanes,
and its carry out is stage A's step at lane 63. 64-bit words and a Bool. -/
def O4_escape : Prop := ∀ (bs : Mask) (c : Bool),
  PackedScan 64 (fun e x => x && !e) (bs.getLsbD ·) c (escapes bs c).1 ∧
  (escapes bs c).2 = (bs.getLsbD 63 && !(escapes bs c).1.getLsbD 63)

/-- O5. Prefix XOR, corrected by the carry and by `Q`, is a packed scan of
stage B over quote lanes; its lane 63 is the carry out. -/
def O5_prefixXor : Prop := ∀ (q : Mask) (c : Bool),
  PackedScan 64 (fun n x => n != x) (q.getLsbD ·) c (prefixXor q ^^^ fill c ^^^ q) ∧
  (prefixXor q ^^^ fill c).getLsbD 63 = ((prefixXor q ^^^ fill c ^^^ q).getLsbD 63 != q.getLsbD 63)

/-- O6. The shifted scalar mask is a packed scan of stage C's complement. -/
def O6_predecessor : Prop := ∀ (n : Mask) (c : Bool),
  PackedScan 64 (fun _ x => x) (n.getLsbD ·) c ((n <<< 1) ||| (if c then 1 else 0))

/-- A lane's unescaped-quote bit, from its byte and escape state. -/
def unq (b : Byte) (e : Bool) : Bool := b == quote && !e

/-- O7. Lane algebra: one lane of the block's index and refusal formulas, with
`x` the lane's inside-before state, `e` its escape state and `p` its
scalar-predecessor bit, is the reference's emission and interior-control test.
A byte and four Bools. -/
def O7_lane : Prop := ∀ (b : Byte) (e x p v : Bool),
  ((isOp b || (!(isOp b || isWs b) && !p)) && !((x != unq b e) != unq b e) && v) =
    (v && emit { escaped := e, inside := x, boundary := !p, failed := false, any := false } b) ∧
  (isCtrl b && (x != unq b e)) = (x && isCtrl b) ∧
  (!(isOp b || isWs b) && !unq b e) = !(isWs b || isOp b || unq b e)

/-- O8. Padding with spaces is neutral: no emission, and the projection read
by `accept` and the sticky flags is unchanged. Five Bools. -/
def O8_padding : Prop := PadNeutral serial space π

/-- O9. Lemma (h)'s per-block hypothesis, for the general block step and for
the fast-path step. Bounded (64 steps); expected to follow from O1, O4–O7. -/
def O9_block : Prop :=
  BlockRefines serial State.failed rel space blockStep ∧
  BlockRefines serial State.failed rel space blockStepFast

/-- O10. The remaining hypotheses of lemma (h): stickiness, refusal, the
projection, `any` as the emission record, and the finish rule. Five Bools. -/
def O10_finish : Prop :=
  (∀ s a, s.failed = true → (step s a).failed = true) ∧
  (∀ s, s.failed = true → accept s = false) ∧
  (∀ s t, π s = π t → s.failed = t.failed ∧ s.any = t.any ∧ accept s = accept t) ∧
  init.any = false ∧ (∀ s a, (step s a).any = (s.any || emit s a)) ∧
  (∀ c s, rel c s → s.failed = false → finish c s.any = accept s) ∧
  rel Carry.init init ∧ init.failed = false

/-! ## Executable checks of the obligations on given values -/

def allBytes : List Byte := (List.range 256).map (BitVec.ofNat 8)
def bools : List Bool := [false, true]
def allStates : List State :=
  (List.range 32).map fun k =>
    { escaped := k.testBit 0, inside := k.testBit 1, boundary := k.testBit 2,
      failed := k.testBit 3, any := k.testBit 4 }

/-- O1, O1', O8 and the five-Bool part of O10, exhaustively. -/
def checkFinite : Bool :=
  allStates.all (fun s => allBytes.all fun b =>
    toStaged (step s b) == staged.step (toStaged s) b &&
    emit s b == (stageC.out s.boundary ((stageA.compose stageB).out (s.escaped, s.inside) b)).1) &&
  allStates.all (fun s => !emit s space && π (step s space) == π s) &&
  allStates.all (fun s => allBytes.all fun b =>
    (!s.failed || ((step s b).failed && !accept s)) && (step s b).any == (s.any || emit s b))

def packedOk (W : Nat) (step : Bool → Bool → Bool) (xs : Nat → Bool) (c : Bool)
    (S : BitVec W) : Bool :=
  (W == 0 || S.getLsbD 0 == c) &&
    (List.range (W - 1)).all fun i => S.getLsbD (i + 1) == step (S.getLsbD i) (xs i)

/-- O4–O6 at one word and carry. -/
def checkWords (w : Mask) (c : Bool) : Bool :=
  let (E, cout) := escapes w c
  let X := prefixXor w ^^^ fill c ^^^ w
  packedOk 64 (fun e x => x && !e) (w.getLsbD ·) c E &&
  cout == (w.getLsbD 63 && !E.getLsbD 63) &&
  packedOk 64 (fun n x => n != x) (w.getLsbD ·) c X &&
  (prefixXor w ^^^ fill c).getLsbD 63 == (X.getLsbD 63 != w.getLsbD 63) &&
  packedOk 64 (fun _ x => x) (w.getLsbD ·) c ((w <<< 1) ||| (if c then 1 else 0))

/-- O7, exhaustively. -/
def checkLanes : Bool :=
  allBytes.all fun b => bools.all fun e => bools.all fun x => bools.all fun p =>
    bools.all fun v =>
      ((isOp b || (!(isOp b || isWs b) && !p)) && !((x != unq b e) != unq b e) && v) ==
        (v && emit { escaped := e, inside := x, boundary := !p, failed := false, any := false } b) &&
      (isCtrl b && (x != unq b e)) == (x && isCtrl b) &&
      (!(isOp b || isWs b) && !unq b e) == !(isWs b || isOp b || unq b e)

def allMaps : List BoolMap := [(false, false), (false, true), (true, false), (true, true)]

/-- O2 and O3 over their whole domains (`valid` is constant, so lengths drop out). -/
def checkCerts : Bool :=
  let mon {σ α M : Type} [BEq σ] [BEq M] (C : MonoidCert σ α M) (step : σ → α → σ)
      (ms : List M) (ss : List σ) (as : List α) : Bool :=
    ms.all (fun m => ms.all fun n => ms.all fun o => C.op (C.op m n) o == C.op m (C.op n o)) &&
    ms.all (fun m => C.op C.e m == m && C.op m C.e == m) &&
    ss.all (fun s => C.act s C.e == s && as.all (fun a => C.act s (C.h a) == step s a) &&
      ms.all fun m => ms.all fun n => C.act s (C.op m n) == C.act (C.act s m) n)
  let triples := allBytes.flatMap fun b => bools.flatMap fun q => bools.map fun n => (b, q, n)
  mon certA stageA.step allMaps bools allBytes &&
  mon certB stageB.step bools bools (allBytes.flatMap fun b => bools.map fun q => (b, q)) &&
  mon certD stageD.step (allMaps) (allMaps) (allMaps) &&
  certC.stateOf (List.replicate certC.k certC.pad) == true &&
  triples.all fun y => triples.all fun a =>
    certC.stateOf (([y] ++ [a]).drop 1) == stageC.step (certC.stateOf [y]) a

def relB (c : Carry) (s : State) : Bool :=
  c.escape == s.escaped && c.inside == s.inside && (s.inside || c.scalar == !s.boundary)

def allCarries : List Carry :=
  (List.range 8).map fun k => { escape := k.testBit 0, inside := k.testBit 1, scalar := k.testBit 2 }

/-- O10's carry-dependent part, exhaustively. -/
def checkFinish : Bool :=
  relB Carry.init init && !init.any && !init.failed &&
  allCarries.all fun c => allStates.all fun s =>
    !relB c s || s.failed || finish c s.any == accept s

/-- O9's `BlockRefines` at one carry, state, block and valid count. -/
def checkBlock (f : BlockStep Carry Byte) (c : Carry) (s : State) (blk : Vector Byte 64)
    (r : Nat) : Bool :=
  let xs := blk.toList
  let after := xs.foldl step s
  let (c', m, fl) := f c blk (validMask r)
  fl == after.failed && (after.failed || relB c' after) &&
  (List.range 64).all fun i =>
    m.getLsbD i == (decide (i < r) && emit ((xs.take i).foldl step s) (xs.getD i space))

end Derive.Json.Cert
