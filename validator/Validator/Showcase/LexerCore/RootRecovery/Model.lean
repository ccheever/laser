import Validator.Showcase.LexerCore.RootRecovery.Descriptors
import Validator.Showcase.LexerCore.Rules.Immutable
import Validator.Showcase.LexerCore.Rules.FreshReads

/-!
[inferred] The copy model retains the interpreter's two reads and two writes;
its only byte footprint is the nine field bytes of one live Level.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — initialized snapshot restoration.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Recovery
open Hoare Hoare.Symbolic Validator.Lower
set_option maxRecDepth 16384
set_option maxHeartbeats 2000000
set_option linter.unusedSimpArgs false

def address (a : EntryInput) (area : Area) (i off : Nat) : Addr :=
  BitVec.ofNat 64 ((areaBuffer a area).base.toNat+i*(areaLayout area).stride+off)
def indentField : Field := ⟨"indent",0,.int .w64 .unsigned .size⟩
def attributeField : Field := ⟨"attributes",8,.bool⟩
def copyReadIndent (a : EntryInput) (s : State) (i : Nat) : State :=
  recordAccess s (areaBuffer a .saved) indentField (address a .saved i 0) false ⟨"lexer.lsr",292,28,[]⟩
def copyWriteIndent (a : EntryInput) (s : State) (i : Nat) : State :=
  storedState (copyReadIndent a s i) (areaBuffer a .levels) indentField (address a .levels i 0)
    (indentField.ty.read s.mem (address a .saved i 0)) ⟨"lexer.lsr",292,9,[]⟩
def copyReadAttribute (a : EntryInput) (s : State) (i : Nat) : State :=
  recordAccess (copyWriteIndent a s i) (areaBuffer a .saved) attributeField (address a .saved i 8)
    false ⟨"lexer.lsr",293,32,[]⟩
def copyModel (a : EntryInput) (s : State) (i : Nat) : State :=
  storedState (copyReadAttribute a s i) (areaBuffer a .levels) attributeField (address a .levels i 8)
    (attributeField.ty.read (copyWriteIndent a s i).mem (address a .saved i 8)) ⟨"lexer.lsr",293,9,[]⟩

def slotWrites (a : EntryInput) (i : Nat) : Addr → Prop := ByteRange a.scratch (16*i) 9

theorem address_eq (a : EntryInput) (area : Area) (i off : Nat) :
    address a area i off = (areaBuffer a area).base + BitVec.ofNat 64 (i*(areaLayout area).stride+off) := by
  simp only [address,←Nat.add_assoc,BitVec.ofNat_add,BitVec.ofNat_toNat,BitVec.setWidth_eq,BitVec.add_assoc]

theorem address_nat (facts : RecordFacts a c (areaBuffer a area) (areaLayout area) (areaRegion a area))
    (index : i < (areaBuffer a area).length) (offset : off < (areaLayout area).stride) :
    (address a area i off).toNat = (areaBuffer a area).base.toNat+i*(areaLayout area).stride+off := by
  have nowrap := facts.nowrap
  rw [Region.NoWrap,facts.base,facts.bytes] at nowrap
  have mul := Nat.mul_le_mul_right (areaLayout area).stride (show i+1 ≤ (areaBuffer a area).length by omega)
  simp only [Nat.add_mul,Nat.one_mul] at mul
  exact Nat.mod_eq_of_lt (by omega)

theorem ByteEffect.recordRead (effect : ByteEffect writes s t) :
    ByteEffect writes s (recordAccess t b fld addr false site) := by
  rcases effect with ⟨bytes,init,delta,trace,stores⟩
  exact ⟨bytes,init,⟨b.region,b.role,false,addr,fld.ty.bytes,site⟩::delta,
    by simp [recordAccess,trace],by
      intro e member write j hj
      rcases List.mem_cons.mp member with rfl | member
      · contradiction
      · exact stores e member write j hj⟩

theorem copy_indent_bytes (buffers : RootBuffers a c) (index : i < 5793) (s : State) :
    ByteEffect (slotWrites a i) s (copyWriteIndent a s i) := by
  have facts := area_facts buffers .levels
  have addr := address_nat facts index (off := 0) (by decide)
  simp only [areaBuffer,areaLayout,levelLayout] at addr
  have nowrap := facts.nowrap
  change a.scratch.toNat+5793*16 ≤ 2^64 at nowrap
  have store := ByteEffect.store (writes := slotWrites a i) (copyReadIndent a s i)
    (areaBuffer a .levels) indentField (address a .levels i 0)
    (indentField.ty.read s.mem (address a .saved i 0)) ⟨"lexer.lsr",292,9,[]⟩
    (by rfl) (by simp only [indentField,Ty.bytes,Width.bits] at *; change _+8 ≤ _; rw [addr]; omega)
    (by intro x lower upper; change a.scratch.toNat+16*i ≤ x.toNat ∧ x.toNat < a.scratch.toNat+16*i+9
        simp only [addr,areaBuffer,areaLayout,levelLayout,indentField,Ty.bytes,Width.bits] at lower upper
        constructor <;> omega)
  exact (ByteEffect.recordRead (ByteEffect.refl _ s)).trans store

theorem copy_bytes (buffers : RootBuffers a c) (index : i < 5793) (s : State) :
    ByteEffect (slotWrites a i) s (copyModel a s i) := by
  have facts := area_facts buffers .levels
  have addr := address_nat facts index (off := 8) (by decide)
  simp only [areaBuffer,areaLayout,levelLayout] at addr
  have nowrap := facts.nowrap
  change a.scratch.toNat+5793*16 ≤ 2^64 at nowrap
  have store := ByteEffect.store (writes := slotWrites a i) (copyReadAttribute a s i)
    (areaBuffer a .levels) attributeField (address a .levels i 8)
    (attributeField.ty.read (copyWriteIndent a s i).mem (address a .saved i 8)) ⟨"lexer.lsr",293,9,[]⟩
    (by rfl)
    (by change _+1 ≤ _; rw [addr]; omega)
    (by intro x lower upper; change a.scratch.toNat+16*i ≤ x.toNat ∧ x.toNat < a.scratch.toNat+16*i+9
        simp only [addr,areaBuffer,areaLayout,levelLayout,attributeField,Ty.bytes] at lower upper
        constructor <;> omega)
  exact (ByteEffect.recordRead (copy_indent_bytes buffers index s)).trans store

end Validator.Showcase.FragmentV1.Lexer.RootSplit.Recovery
