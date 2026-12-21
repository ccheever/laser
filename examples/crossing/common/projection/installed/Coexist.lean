-- @ref LLP 0049.017.014#chunk-contracts
import Visits

namespace ReaderISA.Sample
open O2.ISA LaserP.Settlement
set_option maxHeartbeats 2100000

-- Old and new lifetimes coexist at this observation. The new root
-- starts immediately after the old payload, at a different address.
def concurrent (a : IndexRead.Code) (d e : ByteArray) (index : I) :=
  {call a d true (uv (seed+1)) index with mem := memory a (d ++ e) true}

variable {a : IndexRead.Code} {snap replacement : Snapshot}

theorem sources {i : Nat} {x : Snapshot}
    (owns : (prev snap replacement).heap.data i = some x) :
    (i = 0 ∧ x = snap) ∨ (i = 1 ∧ x = replacement) := by
  change (if 1 = i then some replacement else if 0 = i then some snap else none) = some x at owns
  split at owns
  · exact Or.inr ⟨by omega,(Option.some.inj owns).symm⟩
  split at owns
  · exact Or.inl ⟨by omega,(Option.some.inj owns).symm⟩
  contradiction

theorem simultaneous (fit : site a) (index : I)
    (old : Shape (Receipt.joined snap.pair))
    (capacity : Shape (Receipt.joined snap.pair ++ Receipt.joined replacement.pair)) :
    let d := Receipt.joined snap.pair
    let e := Receipt.joined replacement.pair
    let s := concurrent a d e index
    AccessAt.Resident (prev snap replacement) (places d) (regs s) (view s) := by
  intro d e s
  change Shape d at old
  change Shape (d ++ e) at capacity
  unfold Shape at capacity old
  rw [ByteArray.size_append] at capacity
  have size : dataBase+(d ++ e).size < 2^64 := by
    rw [ByteArray.size_append]
    unfold dataBase; omega
  have image (i) (hi : i < (d ++ e).size) :
      (view s).mem (dataBase+i) = (d ++ e)[i] := by
    change UInt8.ofBitVec ((memory a (d ++ e) true).read8 (uv (dataBase+i))) = _
    rw [AsmCore.Mem.read8,mapped fit size i hi]
    rfl
  constructor
  · change replyBase+8 < 2^64 ∧ replyBase % 8 = 0
    decide
  · intro j k x y ne l r
    rcases sources l with ⟨rfl,rfl⟩|⟨rfl,rfl⟩ <;>
      rcases sources r with ⟨rfl,rfl⟩|⟨rfl,rfl⟩ <;>
      first | contradiction | exact Or.inl (Nat.le_refl _) | exact Or.inr (Nat.le_refl _)
  intro j x own
  rcases sources own with ⟨rfl,rfl⟩|⟨rfl,rfl⟩
  · refine ⟨by change dataBase % 4 = 0;decide,?_,Or.inr (by change replyBase+8 ≤ dataBase; decide),?_⟩
    · change dataBase+d.size < 2^64
      rw [ByteArray.size_append] at size
      omega
    intro k hi
    change k < d.size at hi
    change (view s).mem (dataBase+k) = d[k]
    rw [image k (by rw [ByteArray.size_append]; omega),ByteArray.getElem_append_left hi]
  refine ⟨?_,?_,Or.inr ?_,?_⟩
  · change (dataBase+d.size) % 4 = 0
    unfold dataBase; omega
  · change dataBase+d.size+e.size < 2^64
    rw [ByteArray.size_append] at size
    omega
  · change replyBase+8 ≤ dataBase+d.size
    unfold replyBase dataBase; omega
  intro k hi
  change k < e.size at hi
  change (view s).mem (dataBase+d.size+k) = e[k]
  rw [Nat.add_assoc,image (d.size+k) (by rw [ByteArray.size_append];omega),
    ByteArray.getElem_append_right (by omega)]
  simp

-- A third read uses the old pin while the replacement is current.
-- Use the Clang reader here, between the two authored implementations.
theorem during (keys : Receipt.Tickets) (saved : Delta.Saved) (offer : Receipt.Offer)
    (yes : OwnerGate.native (Owned.visible initial) (Receipt.reply saved keys offer) = 1)
    (shape : Shape (Receipt.joined (Receipt.reply saved keys offer).pair))
    (ne : 0 < (Receipt.joined (Receipt.reply saved keys offer).pair).size)
    (capacity : Shape (Receipt.joined (Receipt.reply saved keys offer).pair ++
      Receipt.joined replacement.pair)) (index : I) :
    let snap := Owned.proposed initial (Receipt.reply saved keys offer)
    let d := Receipt.joined snap.pair
    let e := Receipt.joined replacement.pair
    let s := concurrent IndexRead.portable d e index
    (prev snap replacement).heap.root = some 1 ∧ places d 0 ≠ places d 1 ∧
      Loaded (words IndexRead.portable) s.mem (uv IndexRead.portable.base) ∧
      Joint IndexRead.portable s dataBase d ∧
      SafeReturn IndexRead.portable s (expected s d) (prev snap replacement) (places d) := by
  intro snap d e s
  have fit : site IndexRead.portable := by decide
  have issue := firstPublication keys saved offer yes
  have root : (Owned.execute keys (one saved offer)).storage.root = some 0 := by rw [issue]; rfl
  have steps := trail snap replacement
  unfold startAt at steps
  rw [← show (Owned.execute keys (one saved offer)).storage = issued snap from issue] at steps
  have pin : seed+1 ∈ (prev snap replacement).names 0 := by
    simp [prev,Pins.swap,both,Across.two,Pins.pin,Pins.start,Pins.beginAt,seed]
  have client := (acquire Images.generated root (by decide) steps pin (places d)).2.2.2
  have current : (Owned.visible (Owned.execute keys (one saved offer))).current = snap := by
    rw [Owned.visible,issue]
    rfl
  rw [current] at client
  refine ⟨rfl,?_,loaded fit,client s rfl rfl ?_ (simultaneous fit index shape capacity) ?_⟩
  · change 0 < d.size at ne
    change dataBase ≠ dataBase+d.size
    omega
  · change Shape d at shape
    change d.size = 4 * (low (uv (d.size/4))).toNat
    unfold Shape at shape
    rw [low,BitVec.toNat_setWidth,uv,BitVec.toNat_ofNat]
    omega
  have all := grant fit (data := d ++ e) capacity (uv (seed+1)) index
  refine ⟨all.reply,all.write,?_⟩
  intro same inside
  apply all.read same
  rw [ByteArray.size_append]
  exact Nat.le_trans inside (Nat.le_add_right _ _)

-- Check the boundary with distinguishable adjacent data. In the
-- second call the next word is readable, but belongs to another owner.
def boundary : Bool := Id.run do
  let d : ByteArray := ⟨#[1,2,3,4]⟩
  let e : ByteArray := ⟨#[5,6,7,8]⟩
  let run := fun i =>
    let s := concurrent IndexRead.portable d e i
    Images.walk (s.place default (uv IndexRead.portable.base)) 16
  let ok := run 0
  let no := run 1
  return Images.returned ok 0x04030201 && Images.returned no miss &&
    no.mem.canRead (uv (dataBase+4)) 4 && no.mem.read32 (uv (dataBase+4)) == 0x08070605 &&
    no.mem.read32 (uv dataBase) == 0x04030201

#guard boundary
#print axioms during
end ReaderISA.Sample
