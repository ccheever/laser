import S6.LexSpans.Entry
import S6.ScanLine.Prefix
import S6.Helpers.Memory
import Validator.Showcase.LexerCore.RootInit.LevelModel

/-!
[inferred] The actual Level/saved views share the declared layout and preserve
padding. Stores change precisely the value bytes and corresponding init bits.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — complete scratch-buffer effects.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer S6.Surface S6.Pilot S6.ScanLine
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

variable {ctx : Surface.Context} {s : Scope}

def levelView (name : String) (role : BufferRole) (base : Addr) : Buffer :=
  ⟨name,name,role,base,5793,"Level",true⟩

def recordAddress (base : Addr) (index off : Nat) : Addr :=
  BitVec.ofNat 64 (base.toNat+index*16+off)

theorem full_level_address
    (read : ctx.buffer name = .ok (levelView name role base))
    (lookup : levelLayout.fields.find? (·.name == field) = some fld)
    (inside : index < 5793) (nowrap : base.toNat+5793*16 ≤ 2^64)
    (alignment : base.toNat % 8 = 0)
    (source : role ≠ .source) (constant : role ≠ .constant)
    (initialized : write = false → initializedRange ctx.heap (recordAddress base index fld.offset) fld.ty.bytes = true) :
    address fullLayouts ctx name index field write =
      .ok (levelView name role base,fld,recordAddress base index fld.offset) := by
  have member := List.mem_of_find?_eq_some lookup
  have endBound : base.toNat+index*16+fld.offset+fld.ty.bytes ≤ 2^64 := by
    simp only [levelLayout,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl
    · change base.toNat+index*16+0+8 ≤ 2^64; omega
    · change base.toNat+index*16+8+1 ≤ 2^64; omega
  have indexSmall : index < 2^64 := by omega
  have layout : (memoryProgram fullLayouts).layout "Level" = .ok levelLayout := rfl
  have valid : levelLayout.valid = true := rfl
  have nat : (Value.bits .w64 (BitVec.ofNat 64 index)).asNat = .ok index := by
    simp [Value.asNat,Width.bits,Nat.mod_eq_of_lt indexSmall,Pure.pure,Except.pure]
  simp only [address,read,accessAddress,levelView,Frame.buffer,List.find?,beq_self_eq_true,
    Bool.true_eq_false,↓reduceIte,Surface.lift,Except.mapError,Bind.bind,Except.bind,Pure.pure,Except.pure,
    Option.toExcept,layout,valid,Bool.not_true,Bool.false_eq_true,lookup,
    Validator.Showcase.FragmentV1.eval,nat]
  have noSource : (role == .source) = false := by cases role <;> first | contradiction | rfl
  have noConstant : (role == .constant) = false := by cases role <;> first | contradiction | rfl
  have notSource : (role != .source) = true := by cases role <;> first | contradiction | rfl
  have notConstant : (role != .constant) = true := by cases role <;> first | contradiction | rfl
  cases write with
  | false =>
    simp [levelLayout,inside,nowrap,alignment,endBound,recordAddress,
      Bind.bind,Except.bind,Pure.pure,Except.pure]
    exact initialized rfl
  | true =>
    simp [levelLayout,inside,nowrap,alignment,endBound,recordAddress,notSource,notConstant,noSource,noConstant,
      Bind.bind,Except.bind,Pure.pure,Except.pure]

/-- Source heap update: unlike the IR, this does not append an access trace. -/
def storeField (s : Scope) (addr : Addr) (fld : Field) (value : Value) : Scope :=
  {s with context := {s.context with heap :=
    ({s.context.heap with mem := value.write s.context.heap.mem addr}).markInitialized addr fld.ty.bytes}}

@[simp] theorem storeField_read :
    machineRead (storeField s addr fld value).context (storeField s addr fld value).loans name =
      machineRead s.context s.loans name := rfl

@[simp] theorem storeField_buffer :
    (storeField s addr fld value).context.buffer name = s.context.buffer name := rfl

@[simp] theorem storeField_reservations :
    (storeField s addr fld value).context.reservations = s.context.reservations := rfl

theorem storeField_scalar (typed : fld.ty.accepts value = true) :
    (Target.memory buffer fld addr).write s.context (.scalar kind value) =
      .ok (storeField s addr fld value).context := by
  simp only [Target.write,typed,Bool.not_true,Bool.false_eq_true,↓reduceIte]
  rfl

theorem storeField_bool (typed : fld.ty.accepts (.bool value) = true) :
    (Target.memory buffer fld addr).write s.context (.bool value) =
      .ok (storeField s addr fld (.bool value)).context := by
  simp only [Target.write,typed,Bool.not_true,Bool.false_eq_true,↓reduceIte]
  rfl

#print axioms full_level_address
#print axioms storeField_scalar
#print axioms storeField_bool
end S6.LexSpans
