import Layout.Artifact
import Layout.AddressMemory

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — [inferred] connect checked suffix words and evolving placement to byte memory and actual instruction fetch.
namespace Layout
open Validator Arm64
open Showcase.FragmentV1.FragmentV1Machine

theorem checked_suffix (old new : Array (BitVec 32)) (c : Certificate)
    (checked : check old new c = true) :
    old.toList.drop c.oldCodeWords = new.toList.drop c.newCodeWords := by
  simp only [check, Bool.and_eq_true, beq_iff_eq] at checked
  exact checked.1.2

theorem checked_suffix_length (old new : Array (BitVec 32)) (c : Certificate)
    (checked : check old new c = true) : old.size-c.oldCodeWords = new.size-c.newCodeWords := by
  have lengths := congrArg List.length (checked_suffix old new c checked)
  simpa using lengths

theorem checked_suffix_word (old new : Array (BitVec 32)) (c : Certificate)
    (checked : check old new c = true) (offset : Nat) :
    old[c.oldCodeWords+offset]? = new[c.newCodeWords+offset]? := by
  have words := congrArg (fun xs : List (BitVec 32) => xs[offset]?) (checked_suffix old new c checked)
  simpa only [List.getElem?_drop, Array.getElem?_toList] using words

theorem placed_byte (words : List (BitVec 32)) (base : Addr) (m : Mem)
    (placed : Placed words base m) (word byte : Nat) (wordBound : word < words.length) (byteBound : byte < 4) :
    m (base+BitVec.ofNat 64 (4*word)+BitVec.ofNat 64 byte) =
      words[word].extractLsb' (8*byte) 8 := by
  rw [← Showcase.readLE_byte m (base+BitVec.ofNat 64 (4*word)) 4 byte byteBound,
    placed word wordBound]

theorem checked_pool_bytes (old new : Array (BitVec 32)) (c : Certificate)
    (checked : check old new c = true) (oldBase newBase : Addr) (oldMem newMem : Mem)
    (oldPlaced : Placed old.toList oldBase oldMem) (newPlaced : Placed new.toList newBase newMem)
    (offset : Nat) (inside : offset < 4*(old.size-c.oldCodeWords)) :
    oldMem ((oldBase+BitVec.ofNat 64 (4*c.oldCodeWords))+BitVec.ofNat 64 offset) =
      newMem ((newBase+BitVec.ofNat 64 (4*c.newCodeWords))+BitVec.ofNat 64 offset) := by
  have sizes := checked_suffix_length old new c checked
  have oldBound : c.oldCodeWords+offset/4 < old.size := by omega
  have newBound : c.newCodeWords+offset/4 < new.size := by omega
  have byteBound : offset % 4 < 4 := Nat.mod_lt _ (by decide)
  have coord (base : Addr) (code : Nat) :
      (base+BitVec.ofNat 64 (4*code))+BitVec.ofNat 64 offset =
      (base+BitVec.ofNat 64 (4*(code+offset/4)))+BitVec.ofNat 64 (offset%4) := by
    simp only [BitVec.add_assoc, ← BitVec.ofNat_add]
    have arith : 4*code+offset = 4*(code+offset/4)+offset%4 := by omega
    exact congrArg (fun n => base+BitVec.ofNat 64 n) arith
  rw [coord oldBase c.oldCodeWords, coord newBase c.newCodeWords,
    placed_byte _ _ _ oldPlaced _ _ oldBound byteBound,
    placed_byte _ _ _ newPlaced _ _ newBound byteBound]
  have words := checked_suffix_word old new c checked (offset/4)
  simp only [Array.getElem?_eq_getElem oldBound, Array.getElem?_eq_getElem newBound,
    Option.some.injEq] at words
  simpa using congrArg (fun w : BitVec 32 => w.extractLsb' (8*(offset%4)) 8) words

theorem placed_store (words : List (BitVec 32)) (base : Addr) (m : Mem)
    (placed : Placed words base m) (addr : Addr) (bytes : Nat) (v : BitVec (8*bytes))
    (outside : ∀ j, j < words.length → ∀ k, k < 4 →
      ¬ AddressUse.Window addr bytes (base+BitVec.ofNat 64 (4*j)+BitVec.ofNat 64 k)) :
    Placed words base (m.writeLE addr bytes v) := by
  intro j hj
  rw [← placed j hj]
  apply Lower.readLE_congr
  intro k hk
  exact AddressUse.writeLE_frame _ _ _ _ _ (outside j hj k hk)

theorem fetch_checked (words : Array (BitVec 32)) (base : Addr) (s : Arm64.State)
    (placed : Placed words.toList base s.mem) (word : Nat) (i : Instr)
    (atPC : s.pc = base+BitVec.ofNat 64 (4*word)) (decoded : words[word]?.bind decode = some i) :
    decode (s.mem.readLE s.pc 4) = some i := by
  cases hw : words[word]? with
  | none => simp [hw] at decoded
  | some w =>
    obtain ⟨bound, eq⟩ := Array.getElem?_eq_some_iff.mp hw
    rw [atPC, placed word bound]
    simpa [hw, eq] using decoded

end Layout
