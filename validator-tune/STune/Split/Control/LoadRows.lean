import STune.Split.Control.RowFrame
import STune.Split.Control.ScalarOps
import STune.Split.Control.History
import STune.Split.Control.MemoryForms

/-!
[inferred] A retained load shares its fresh name only after its actual bytes
are shown equal. Erased loads constrain only the source interpretation.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — interpret real source and target reads independently of SafetyRow.
-/
namespace STune.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Certificate SClean.Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] proposal controlLive bundle SClean.bundle SPromote.Context.proposal

theorem ordinary_load_heap (run : Run) (index : Nat) (bound : index < 6027)
    (source target : FragmentV1Machine.State) (heap : Heap run source target)
    (size : Arm64.Size) (rt rn dst base : Fin 31) (off : Addr) (addr : Address)
    (plain : plainMode addr) (scalar : size ≠ .q) (leftOrdinary : rt.val ≠ 30) (rightOrdinary : dst.val ≠ 30)
    (actual : Certificate.source index = .memory true size (Recipe.reg rt) (Recipe.reg rn) (.offset off))
    (chosen : selected index = some (.memory true size (Recipe.reg dst) (Recipe.reg base) addr)) :
    Heap run (Word.exec (Certificate.source index) source) (optional (selected index) target) := by
  apply no_stores_heap run index bound source target heap
  · rw [actual]
    rfl
  · intro instruction found
    have equal := Option.some.inj (chosen.symm.trans found)
    cases equal
    rfl
  · rw [actual,chosen]
    change ReturnOrigin run
      ((Arm64.exec (.memory true size (Recipe.reg rt) (Recipe.reg rn) (.offset off)) source.machine).x 30)
      ((Arm64.exec (.memory true size (Recipe.reg dst) (Recipe.reg base) addr) target.machine).x 30)
    rw [memory_link source.machine true size rt rn (.offset off) trivial scalar (fun _ => leftOrdinary),
      memory_link target.machine true size dst base addr plain scalar (fun _ => rightOrdinary)]
    exact heap.link

theorem row_load (run : Run) (cursor : Cursor) (source target : FragmentV1Machine.State)
    (invariant : RowInvariant run cursor source target) (rest : List Instr)
    (history : History run (Certificate.source cursor.index::rest) source)
    (size : Arm64.Size) (rt rn dst base : Fin 31) (off : Addr) (addr : Address)
    (plain : plainMode addr) (scalar : size ≠ .q) (leftOrdinary : rt.val ≠ 30) (rightOrdinary : dst.val ≠ 30)
    (actual : Certificate.source cursor.index = .memory true size (Recipe.reg rt) (Recipe.reg rn) (.offset off))
    (chosen : selected cursor.index = some (.memory true size (Recipe.reg dst) (Recipe.reg base) addr))
    (addresses : (Arm64.address source.machine (Recipe.reg rn) (.offset off)).1 =
      (Arm64.address target.machine (Recipe.reg base) addr).1)
    (after : Symbolic.Pair)
    (result : after = ⟨update cursor.before.source rt.val (atom 2 cursor.index 0),
      update cursor.before.target dst.val (atom 2 cursor.index 0)⟩) :
    CoreResult run cursor.index source target invariant.meaning.environment after := by
  cases result
  have domain := history_read_domain run cursor.index cursor.bounds.2.2 rest source history size rt rn off scalar leftOrdinary actual invariant.heap.sourceBase
  have bytes := read_bytes (readByte run.a) source target invariant.heap.bytes (source.machine.x rn+off) size.bytes domain
  have leftAddress : (Arm64.address source.machine (Recipe.reg rn) (.offset off)).1 = source.machine.x rn+off := by
    simp only [Arm64.address,Recipe.read_reg]
  have rightAddress := addresses.symm.trans leftAddress
  have value := invariant.meaning.load_value size (Recipe.reg rt) (Recipe.reg rn) (.offset off) actual
  have other : (atom 2 cursor.index 0).eval invariant.meaning.environment =
      (target.machine.mem.readLE (Arm64.address target.machine (Recipe.reg base) addr).1 size.bytes).setWidth 64 := by
    rw [leftAddress] at value
    rw [rightAddress]
    exact value.trans (congrArg (fun bits => bits.setWidth 64) bytes)
  refine ⟨ordinary_load_heap run cursor.index cursor.bounds.2.2 source target invariant.heap size rt rn dst base off addr plain scalar leftOrdinary rightOrdinary actual chosen,?_,?_⟩
  · rw [actual]
    exact load_fixed_data cursor.before.source invariant.meaning.environment source.machine invariant.meaning.sourceData cursor.index size rt rn (.offset off) trivial scalar (fun _ => invariant.meaning.load_value size _ _ _ actual)
  · rw [chosen]
    exact load_fixed_data cursor.before.target invariant.meaning.environment target.machine invariant.meaning.targetData cursor.index size dst base addr plain scalar (fun _ => other)

theorem row_erased_load (run : Run) (cursor : Cursor) (source target : FragmentV1Machine.State)
    (invariant : RowInvariant run cursor source target)
    (size : Arm64.Size) (rt rn : Fin 31) (off : Addr) (scalar : size ≠ .q) (ordinary : rt.val ≠ 30)
    (actual : Certificate.source cursor.index = .memory true size (Recipe.reg rt) (Recipe.reg rn) (.offset off))
    (removed : selected cursor.index = none) (after : Symbolic.Pair)
    (result : after = ⟨update cursor.before.source rt.val (atom 2 cursor.index 0),cursor.before.target⟩) :
    CoreResult run cursor.index source target invariant.meaning.environment after := by
  cases result
  refine ⟨?_,?_,?_⟩
  · apply no_stores_heap run cursor.index cursor.bounds.2.2 source target invariant.heap
    · rw [actual]; rfl
    · intro instruction chosen; rw [removed] at chosen; contradiction
    · rw [actual,removed]
      change ReturnOrigin run ((Arm64.exec (.memory true size (Recipe.reg rt) (Recipe.reg rn) (.offset off)) source.machine).x 30) (target.machine.x 30)
      rw [memory_link source.machine true size rt rn (.offset off) trivial scalar (fun _ => ordinary)]
      exact invariant.heap.link
  · rw [actual]
    exact load_fixed_data cursor.before.source invariant.meaning.environment source.machine invariant.meaning.sourceData cursor.index size rt rn (.offset off) trivial scalar (fun _ => invariant.meaning.load_value size _ _ _ actual)
  · rw [removed]
    exact invariant.meaning.targetData

end STune.Split.Control
