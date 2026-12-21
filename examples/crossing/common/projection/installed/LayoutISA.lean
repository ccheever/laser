-- @ref LLP 0049.017.014#chunk-contracts
import Acquired

-- Construct actual fetchable text at each linked address, with only the
-- result writable and the payload optionally absent. No operating system.
namespace ReaderISA.Sample
open O2.ISA LaserP.Settlement
set_option maxHeartbeats 1700000

abbrev dataBase := 2^40
abbrev replyBase := 8192
abbrev seed := 2^32
def site (a : IndexRead.Code) :=
  replyBase+8 ≤ a.base ∧ a.base % 4 = 0 ∧ a.base+4*(words a).length ≤ dataBase
instance (a) : Decidable (site a) := by unfold site; infer_instance

def memory (a : IndexRead.Code) (data : ByteArray) (present : Bool) : O2.ISA.Mem :=
  ⟨fun p =>
    let n := p.toNat
    let d := n-a.base
    if a.base ≤ n ∧ d < 4*(words a).length then
      some (some (.rx,()),((words a)[d/4]?.getD 0).extractLsb' (8*(d%4)) 8)
    else if replyBase ≤ n ∧ n < replyBase+8 then
      some (some (.rw,()),0)
    else if present ∧ dataBase ≤ n ∧ n-dataBase < data.size then
      some (some (.ro,()),(data[n-dataBase]?.getD 0).toBitVec)
    else none⟩

theorem shifted {n i : Nat} (h : n+i < 2^64) : (uv n + uv i).toNat = n+i := by
  rw [uv,uv,← BitVec.ofNat_add,BitVec.toNat_ofNat,Nat.mod_eq_of_lt h]

theorem permitted {m : O2.ISA.Mem} {test : Option AsmCore.Perm → Bool} {a : U} {n : Nat}
    (f : ∀ i, i < n → test (m.perm (a+uv i))) : m.allPerm test a n := by
  induction n generalizing a with
  | zero => rfl
  | succ n ih =>
    rw [AsmCore.Mem.allPerm,Bool.and_eq_true]
    have z := f 0 (by omega)
    rw [show a+uv 0 = a from BitVec.add_zero _] at z
    refine ⟨z,ih ?_⟩
    intro i lt
    have sum : 1#64 + uv i = uv (1+i) := (BitVec.ofNat_add 1 i).symm
    rw [BitVec.add_assoc,sum]
    exact f _ (by omega)

variable {a : IndexRead.Code} {data : ByteArray} {present : Bool}

theorem fetchByte (fit : site a) (i : Nat) (h : i < (words a).length)
    (j : Nat) (ok : j < 4) :
    (memory a data present).cells (loc (uv a.base) i + uv j) =
      some (some (.rx,()),(words a)[i].extractLsb' (8*j) 8) := by
  unfold site dataBase at fit
  have next : uv (i*4) + uv j = uv (i*4+j) := (BitVec.ofNat_add _ _).symm
  rw [memory,loc,BitVec.add_assoc,next]
  dsimp only
  rw [shifted (by omega),Nat.add_sub_cancel_left,ite_eq_left (by omega),
      show (i*4+j)/4 = i by omega,show (i*4+j)%4 = j by omega,List.getElem?_eq_getElem h]
  rfl

theorem loaded (fit : site a) :
    Loaded (words a) (memory a data present) (uv a.base) := by
  intro i h
  have atByte := fetchByte (data := data) (present := present) fit i h
  refine ⟨?_,?_,?_⟩
  · unfold site dataBase at fit
    rw [loc,shifted (by omega)]
    omega
  · apply permitted
    intro j ok
    rw [AsmCore.Mem.perm,atByte j ok]
    rfl
  · have byte (j) (ok : j < 4) :
        (memory a data present).read8 (loc (uv a.base) i + uv j) =
          (words a)[i].extractLsb' (8*j) 8 := by
      rw [AsmCore.Mem.read8,atByte j ok]
    unfold AsmCore.Mem.read32
    rw [byte 0 (by decide),byte 1 (by decide),byte 2 (by decide),byte 3 (by decide)]
    simp only [Nat.reduceMul]
    repeat rw [BitVec.extractLsb'_append_extractLsb'_eq_extractLsb' (by rfl)]
    simp

theorem writable (fit : site a) (i : Nat) (ok : i < 8) :
    (memory a data present).perm (uv replyBase+uv i) = some .rw := by
  unfold site replyBase at fit
  rw [AsmCore.Mem.perm,memory]
  dsimp only
  unfold replyBase
  rw [shifted (by omega),ite_eq_right (by omega),ite_eq_left (by omega)]

theorem mapped (fit : site a) (hi : dataBase+data.size < 2^64) (i : Nat) (h : i < data.size) :
    (memory a data present).cells (uv (dataBase+i)) =
      if present then some (some (.ro,()),data[i].toBitVec) else none := by
  unfold site replyBase dataBase at *
  rw [memory]
  dsimp only
  unfold replyBase dataBase uv
  rw [BitVec.toNat_ofNat,Nat.mod_eq_of_lt (by omega),ite_eq_right (by omega),
    ite_eq_right (by omega),Nat.add_sub_cancel_left]
  simp [h]

def call (a : IndexRead.Code) (data : ByteArray) (present : Bool) (want : U) (index : I) : K :=
  ⟨⟨fun r => match r.toNat with
    | 0 => uv dataBase
    | 1 => uv (data.size/4)
    | 2 => uv (seed+1)
    | 3 => want
    | 4 => widen index
    | 5 => uv replyBase
    | 30 => 65536
    | _ => 91⟩,4096,Arm64.PState.zero,memory a data present⟩

def Shape (data : ByteArray) := data.size % 4 = 0 ∧ data.size / 4 < 2^32

theorem grant (fit : site a) (admit : Shape data) (want : U) (index : I) :
    Grant (call a data true want index) dataBase data := by
  have out := writable (data := data) (present := true) fit
  refine ⟨?_,?_,?_⟩
  · change (memory a data true).canRead (uv replyBase) 8
    rw [AsmCore.Mem.canRead,Stable.allMeta,Bool.and_true]
    apply permitted
    intro i h
    rw [out i h]
    rfl
  · change (memory a data true).canWrite (uv replyBase) 8
    apply permitted
    intro i h
    rw [out i h]
    rfl
  intro _ inside
  unfold Shape at admit
  have size : dataBase+data.size < 2^64 := by unfold dataBase; omega
  rw [AsmCore.Mem.canRead,Stable.allMeta,Bool.and_true]
  apply permitted
  intro i h
  change ((memory a data true).perm (uv (dataBase+AccessAt.offset (regs (call a data true want index))) + uv i)).r = true
  have byte := mapped (present := true) fit size
    (AccessAt.offset (regs (call a data true want index))+i) (by omega)
  rw [AsmCore.Mem.perm,uv,uv,← BitVec.ofNat_add,Nat.add_assoc,← uv,byte]
  rfl

def table (snap : Snapshot) := Pins.start (Owners.install Owners.empty snap) seed 0

theorem single (snap : Snapshot) (i : Nat) :
    (table snap).heap.data i = if 0 = i then some snap else none := by rfl

theorem resident {snap : Snapshot} (fit : site a) (admit : Shape (Receipt.joined snap.pair))
    (want : U) (index : I) :
    let s := call a (Receipt.joined snap.pair) true want index
    AccessAt.Resident (table snap) (fun _ => dataBase) (regs s) (view s) := by
  let d := Receipt.joined snap.pair
  have size : dataBase+d.size < 2^64 := by
    change Shape d at admit
    unfold Shape at admit
    unfold dataBase
    omega
  intro s
  constructor
  · change replyBase+8 < 2^64 ∧ replyBase % 8 = 0
    decide
  · intro i j x y ne left right
    rw [single] at left right
    split at left <;> split at right <;> simp_all only [reduceCtorEq] <;> omega
  intro i other eq
  rw [single] at eq
  split at eq
  · have same := Option.some.inj eq
    subst other
    refine ⟨by decide,size,Or.inr (by change replyBase+8 ≤ dataBase; decide),?_⟩
    intro k hi
    change UInt8.ofBitVec ((memory a d true).read8 (uv (dataBase+k))) = _
    rw [AsmCore.Mem.read8,mapped fit size k hi]
    rfl
  contradiction

theorem exampleRead {snap : Snapshot} (proof : Checked a)
    (fit : site a) (admit : Shape (Receipt.joined snap.pair)) (want : U) (index : I) :
    let d := Receipt.joined snap.pair
    let s := call a d true want index
    Loaded (words a) s.mem (uv a.base) ∧ Joint a s dataBase d := by
  intro d s
  have root : (Owners.install Owners.empty snap).root = some 0 := rfl
  have live : seed+1 ∈ (table snap).names 0 := by
    simp [table,Pins.start,Pins.pin,Pins.beginAt]
  refine ⟨loaded fit,joint (t := table snap) (i := 0) proof
    (resident fit admit want index) ?_ rfl (Pins.validStart root (by decide))
    (grant fit admit want index)⟩
  refine ⟨live,rfl,?_⟩
  intro other h
  change some snap = some other at h
  have same := Option.some.inj h
  subst other
  change d.size = 4 * Staging.count (uv (d.size/4))
  change Shape d at admit
  unfold Shape at admit
  rw [Staging.width,uv,BitVec.toNat_ofNat]
  omega

-- An absent payload is stronger than supplying a stale but readable one.
theorem absent (proof : Checked a) (fit : site a) (index : I) :
    let s := call a data false (uv seed) index
    Loaded (words a) s.mem (uv a.base) ∧ (∀ p : U, dataBase ≤ p.toNat → s.mem.cells p = none) ∧
      Installed a s miss := by
  intro s
  have wr : s.mem.canWrite (s.x 5) 8 := by
    apply permitted
    intro i hi
    change ((memory a data false).perm (uv replyBase+uv i)).w &&
      !((memory a data false).perm (uv replyBase+uv i)).x
    rw [writable fit i hi]
    rfl
  have no : ¬pass s := fun ok => (by decide : uv (seed+1) ≠ uv seed) ok.2.1
  refine ⟨loaded fit,?_,?_⟩
  · intro p h
    change (memory a data false).cells p = none
    unfold site at fit
    rw [memory]
    dsimp only
    rw [ite_eq_right (by omega),ite_eq_right (by omega)]
    rfl
  have actual := installed (a := a) proof.arm (s := s) ⟨wr,fun h => (no h).elim⟩
  rwa [value,ite_eq_right no] at actual

end ReaderISA.Sample
