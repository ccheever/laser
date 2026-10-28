import SClean.CopyInterpretation
import SPromote.MemoryFrame
import Validator.Showcase.LaneLemmas

/-!
[inferred] Equal private words remain equal after a common arbitrary scalar
store, even if the store overlaps a word. This removes an unnecessary global
frame-disjointness premise from the symbolic store reset.
-- @ref LLP 0002.003#34-producers — justify joint store effects at byte granularity.
-/
namespace SClean.MemoryEquality
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def Bytes (source target : Mem) (address : Addr) (bytes : Nat) : Prop :=
  ∀ i, i < bytes → source (address+BitVec.ofNat 64 i) = target (address+BitVec.ofNat 64 i)

theorem bytes_of_word (source target : Mem) (address : Addr) (bytes : Nat)
    (equal : source.readLE address bytes = target.readLE address bytes) : Bytes source target address bytes := by
  intro i bound
  have lane := congrArg (fun word : BitVec (8*bytes) => word.extractLsb' (8*i) 8) equal
  simpa only [Showcase.readLE_byte source address bytes i bound,Showcase.readLE_byte target address bytes i bound] using lane

theorem word_of_bytes (source target : Mem) (address : Addr) (bytes : Nat)
    (equal : Bytes source target address bytes) : source.readLE address bytes = target.readLE address bytes :=
  Lower.readLE_congr source target address bytes equal

theorem store_bytes (source target : Mem) (address : Addr) (bytes : Nat)
    (equal : Bytes source target address bytes) (writeAt : Addr) (writeBytes : Nat) (value : BitVec (8*writeBytes)) :
    Bytes (source.writeLE writeAt writeBytes value) (target.writeLE writeAt writeBytes value) address bytes := by
  intro i bound
  apply SPromote.PrivateMemory.common_store
    (fun byte => ∃ j, j < bytes ∧ byte = address+BitVec.ofNat 64 j) source target
  · intro byte member
    obtain ⟨j,jBound,rfl⟩ := member
    exact equal j jBound
  · exact ⟨i,bound,rfl⟩

theorem store_word (source target : Mem) (address : Addr) (bytes : Nat)
    (equal : source.readLE address bytes = target.readLE address bytes)
    (writeAt : Addr) (writeBytes : Nat) (value : BitVec (8*writeBytes)) :
    (source.writeLE writeAt writeBytes value).readLE address bytes =
      (target.writeLE writeAt writeBytes value).readLE address bytes :=
  word_of_bytes _ _ address bytes (store_bytes source target address bytes (bytes_of_word source target address bytes equal) writeAt writeBytes value)

theorem scalar_store_word (source target : Arm64.State) (size : Arm64.Size) (input base : Fin 31) (offset : Addr)
    (scalar : size ≠ .q) (sameAddress : source.x base = target.x base) (sameValue : source.x input = target.x input)
    (address : Addr) (bytes : Nat) (equal : source.mem.readLE address bytes = target.mem.readLE address bytes) :
    (Arm64.exec (.memory false size (Recipe.reg input) (Recipe.reg base) (.offset offset)) source).mem.readLE address bytes =
      (Arm64.exec (.memory false size (Recipe.reg input) (Recipe.reg base) (.offset offset)) target).mem.readLE address bytes := by
  rw [Recipe.store_offset source size input base offset scalar,Recipe.store_offset target size input base offset scalar]
  simp only [sameAddress,sameValue]
  exact store_word source.mem target.mem address bytes equal _ _ _

#print axioms store_word
#print axioms scalar_store_word
end SClean.MemoryEquality
