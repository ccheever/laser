import Validator.Showcase.LexerCore.RootRecovery.Model

/-!
[inferred] The refusal record has three four-byte stores. Its initialized
prefix and readback are proved from those stores, including preservation of
all earlier records.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — one initialized refusal per failed line.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Recovery
open Hoare Validator.Lower
set_option maxRecDepth 16384
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 2000000
set_option linter.unusedSimpArgs false

def refField (name : Name) (off : Nat) : Field := ⟨name,off,.int .w32 .unsigned .machine⟩
def idModel (a : EntryInput) (st : State) (i refusal : Nat) : State :=
  storedState st (areaBuffer a .refs) (refField "id" 0) (address a .refs i 0) (u32 refusal) ⟨"lexer.lsr",300,7,[]⟩
def lineModel (a : EntryInput) (st : State) (i line : Nat) : State :=
  storedState st (areaBuffer a .refs) (refField "line" 4) (address a .refs i 4) (u32 line) ⟨"lexer.lsr",301,7,[]⟩
def colModel (a : EntryInput) (st : State) (i col : Nat) : State :=
  storedState st (areaBuffer a .refs) (refField "col" 8) (address a .refs i 8) (u32 col) ⟨"lexer.lsr",302,7,[]⟩
def refusalModel (a : EntryInput) (st : State) (i refusal line col : Nat) : State :=
  colModel a (lineModel a (idModel a st i refusal) i line) i col

def refWrites (a : EntryInput) (i : Nat) : Addr → Prop := ByteRange a.refusals (12*i) 12

theorem ref_field_bytes (buffers : RootBuffers a c) (index : i < 20) (st : State)
    (name : Name) (off value : Nat) (site : Site) (offset : off ≤ 8) :
    ByteEffect (refWrites a i) st
      (storedState st (areaBuffer a .refs) (refField name off) (address a .refs i off) (u32 value) site) := by
  have facts := area_facts buffers .refs
  have addr := address_nat facts index (off := off) (by change off < 12; omega)
  simp only [areaBuffer,areaLayout,refusalLayout] at addr
  have nowrap := facts.nowrap
  change a.refusals.toNat+20*12 ≤ 2^64 at nowrap
  apply ByteEffect.store _ _ _ _ _ _ rfl
  · simp only [refField,Ty.bytes,Width.bits,addr]; omega
  · intro x lower upper
    simp only [refWrites,ByteRange,refField,Ty.bytes,Width.bits,addr] at *
    constructor <;> omega

theorem refusal_bytes (buffers : RootBuffers a c) (index : i < 20) (st : State) :
    ByteEffect (refWrites a i) st (refusalModel a st i refusal line col) :=
  (ref_field_bytes buffers index st "id" 0 refusal _ (by omega)).trans
    ((ref_field_bytes buffers index _ "line" 4 line _ (by omega)).trans
      (ref_field_bytes buffers index _ "col" 8 col _ (by omega)))

theorem refusal_initialized (buffers : RootBuffers a c) (index : i < 20) (st : State)
    (j : Nat) (hj : j < 12) :
    (refusalModel a st i refusal line col).initialized (a.refusals+BitVec.ofNat 64 (12*i+j)) = true := by
  have facts := area_facts buffers .refs
  have addr0 := address_nat facts index (off := 0) (by decide)
  have addr4 := address_nat facts index (off := 4) (by decide)
  have addr8 := address_nat facts index (off := 8) (by decide)
  simp only [areaBuffer,areaLayout,refusalLayout] at addr0 addr4 addr8
  have nowrap := facts.nowrap
  change a.refusals.toNat+20*12 ≤ 2^64 at nowrap
  have hx : (a.refusals+BitVec.ofNat 64 (12*i+j)).toNat = a.refusals.toNat+12*i+j :=
    by simpa only [Nat.add_assoc] using add_toNat a.refusals (12*i+j) (by omega)
  simp only [refusalModel,idModel,lineModel,colModel,storedState,recordAccess,State.markInitialized,
    refField,Ty.bytes,Width.bits,addr0,addr4,addr8,hx,Bool.or_eq_true,Bool.and_eq_true,decide_eq_true_eq]
  omega

theorem refusal_read (a : EntryInput) (st : State) (i refusal line col : Nat) :
    readRefusal (refusalModel a st i refusal line col).mem a.refusals i =
      ⟨BitVec.ofNat 32 refusal,BitVec.ofNat 32 line,BitVec.ofNat 32 col⟩ := by
  have neq (first last : Nat) (fsmall : first ≤ 11) (lsmall : last ≤ 11) (different : first ≠ last) :
      address a .refs i first ≠ address a .refs i last := by
    intro eq
    simp only [address_eq,areaBuffer,areaLayout,refusalLayout,BitVec.ofNat_add,BitVec.add_assoc] at eq
    have inject := (BitVec.add_right_inj a.refusals).mp eq
    have inject := (BitVec.add_right_inj (BitVec.ofNat 64 (i*12))).mp inject
    have hn := congrArg BitVec.toNat inject
    simp only [BitVec.toNat_ofNat,Nat.mod_eq_of_lt (show first < 2^64 by omega),
      Nat.mod_eq_of_lt (show last < 2^64 by omega)] at hn
    exact different hn
  have field (off1 off2 : Nat) (different : off1+4 ≤ off2 ∨ off2+4 ≤ off1)
      (bound1 : off1 ≤ 8) (bound2 : off2 ≤ 8) (mem : Mem) (v : BitVec 32) :
      (mem.writeLE (address a .refs i off2) 4 v).readLE (address a .refs i off1) 4 =
        mem.readLE (address a .refs i off1) 4 := by
    apply Validator.Lower.FragmentV1.readLE_writeLE_frame
    intro j hj k hk equal
    have rewrite1 : address a .refs i off1 + BitVec.ofNat 64 j = address a .refs i (off1+j) := by
      simp only [address,BitVec.ofNat_add,BitVec.add_assoc]
    have rewrite2 : address a .refs i off2 + BitVec.ofNat 64 k = address a .refs i (off2+k) := by
      simp only [address,BitVec.ofNat_add,BitVec.add_assoc]
    rw [rewrite1,rewrite2] at equal
    exact neq _ _ (by omega) (by omega) (by omega) equal
  have zeroAddr : a.refusals+BitVec.ofNat 64 (12*i) = address a .refs i 0 := by
    simp [address_eq,areaBuffer,areaLayout,refusalLayout,Nat.mul_comm]
  have fourAddr : a.refusals+BitVec.ofNat 64 (12*i)+(4 : Addr) = address a .refs i 4 := by
    simp [address_eq,areaBuffer,areaLayout,refusalLayout,Nat.mul_comm,BitVec.ofNat_add,BitVec.add_assoc]
  have eightAddr : a.refusals+BitVec.ofNat 64 (12*i)+(8 : Addr) = address a .refs i 8 := by
    simp [address_eq,areaBuffer,areaLayout,refusalLayout,Nat.mul_comm,BitVec.ofNat_add,BitVec.add_assoc]
  dsimp only [readRefusal,refusalModel,idModel,lineModel,colModel,storedState,recordAccess,
    State.markInitialized,Value.write,u32,Width.bits]
  simp only [show (32:Nat)/8=4 from rfl,show 8*4=32 from rfl,BitVec.setWidth_eq]
  rw [fourAddr,eightAddr,zeroAddr]
  congr 1
  · rw [field 0 8 (by omega) (by omega) (by omega),field 0 4 (by omega) (by omega) (by omega)]
    exact Validator.Lower.FragmentV1.readLE_writeLE _ _ 4 _ (by decide)
  · rw [field 4 8 (by omega) (by omega) (by omega)]
    exact Validator.Lower.FragmentV1.readLE_writeLE _ _ 4 _ (by decide)
  · exact Validator.Lower.FragmentV1.readLE_writeLE _ _ 4 _ (by decide)

end Validator.Showcase.FragmentV1.Lexer.RootSplit.Recovery
