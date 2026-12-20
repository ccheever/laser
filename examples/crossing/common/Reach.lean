-- @ref LLP 0049.017.014#chunk-contracts
import Limits

-- Extend the read-only dialect outside the shared control interpreter.
-- No branch here recognizes a loop. Each paired load requests two
-- disjoint 16-byte permissions before recording either vector.
namespace Reach
open Route Return Wide ByteLeaf

inductive Extra
  | pair (d e a off : Nat)
  | byte (d a : Nat)
  | half (d a : Nat)
  | move32 (d a : Nat)
  | reverse (d a : Nat)
  | count (d a : Nat)
  | plusRight (d a b shift : Nat)
  deriving DecidableEq

def parse (w : Nat) : Option Extra := do
  guard (w < 2^32)
  let d := dst w
  let e := w/1024%32
  let a := base w
  let b := src w
  if w &&& 0xffe00000 == 0xad400000 && d != e && a != 31 then
    return .pair d e a (w/32768%64*16)
  if w &&& 0xfffffc00 == 0xfd400000 && a != 31 then return .half d a
  if w &&& 0xfffffc00 == 0x1e260000 && d != 31 then return .move32 d a
  guard (d != 31 && a != 31)
  if w &&& 0xfffffc00 == 0x39c00000 then return .byte d a
  if w &&& 0xfffffc00 == 0xdac00000 then return .reverse d a
  if w &&& 0xfffffc00 == 0xdac01000 then return .count d a
  if w &&& 0xffe00000 == 0x8b400000 && b != 31 then return .plusRight d a b (w/1024%64)
  none

def twice (m : Journal.Memory) (s : State) (b : Bank) (d e : Nat) (ptr : Word) :=
  if b.permits ptr 16 && b.permits (ptr+16) 16 then
    some (s,fetchQ m (fetchQ m b d ptr) e (ptr+16))
  else none

def half (m : Journal.Memory) (p : Word) : Q :=
  fun i => if i.val < 8 then load m p i else 0

def readD (m : Journal.Memory) (b : Bank) (d : Nat) (p : Word) :=
  let v := half m p
  {b.put d v with log := visits p ((List.ofFn v).take 8) b.log}

def readByte (m : Journal.Memory) (s : State) (b : Bank) (d a : Nat) :=
  let v := ByteView.read m (s.r a)
  (s.set d (Route.signedByte (ScanLaw.idx v.toNat)),{b with log := .read (s.r a) v :: b.log})

def eval (m : Journal.Memory) (s : State) (b : Bank) : Extra → Option (State × Bank)
  | .pair d e a off => twice m s b d e (s.r a + BitVec.ofNat 64 off)
  | .byte d a => if b.permits (s.r a) 1 then some (readByte m s b d a) else none
  | .half d a => if b.permits (s.r a) 8 then some (s,readD m b d (s.r a)) else none
  | .move32 d a => some (s.set d (low (moveD (b.q a))),b)
  | .reverse d a => some (s.set d (s.r a).reverse,b)
  | .count d a => some (s.set d (s.r a).clz,b)
  | .plusRight d a c n => some (s.set d (s.r a + (s.r c >>> n)),b)

def decode (pc w : Nat) : Option Op := do
  guard (w < 2^32 && pc % 4 == 0)
  if w &&& 0xff00001f == 0x5400000b then return .lt (condTarget pc w)
  if (parse w).isSome then return .plugin w
  if let some op := Wide.decode pc w then return op
  let op ← extended pc w
  match op with
  | .eq .. | .ne .. | .cmpImmW .. | .subFlag .. | .jump .. | .ret .. | .add .. | .sub .. => return op
  | _ => none

def policy (m : Journal.Memory) : Policy Bank Cut where
  fetch := decode
  step w s b := match parse w with
    | some op => eval m s b op
    | none => (Wide.parse w).bind (Wide.apply m s b)
  call _ _ _ _ := none
  done s b link := some ⟨link.toNat,s,b⟩

def run (p : Text) (m : Journal.Memory) (i n : Nat) (s : State) (b : Bank) :=
  execute p.code (policy m) n (Chunks.loc p i : Nat) s b

theorem separate {pc w op} (d : decode pc w = some op) : Limits.legacy op = false := by
  unfold decode at d
  by_cases aligned : (w < 2^32 && pc % 4 == 0) = true
  · simp only [aligned,guard,ite_true,pure,bind,Option.bind] at d
    split at d
    · cases d;rfl
    split at d
    · cases d;rfl
    cases h : Wide.decode pc w with
    | some scalar => rw [h] at d;cases d;exact Limits.separate h
    | none =>
      rw [h] at d
      cases e : extended pc w with
      | none => simp [e] at d
      | some scalar =>
        rw [e] at d
        cases scalar <;> cases d <;> rfl
  · simp [aligned,guard,failure,Option.bind] at d

end Reach
