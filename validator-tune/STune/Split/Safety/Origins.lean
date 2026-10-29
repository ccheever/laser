import STune.Split.Safety.StoreProvenance
import STune.Split.Safety.HeapStores
import STune.Split.Safety.MemoryFacts

/-! [inferred] A return tag is interpreted through both shrinking maps.
Actual saved-link words therefore carry mapped code origins rather than
ordinary equal scalar payloads.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — preserve mapped return addresses needed by later ADR execution.
-/
namespace STune.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 SClean.Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Local.proposal SClean.Demand.proposal SClean.BlockData.blocks SClean.Links.proposal
  SClean.Position.source SClean.Position.target SClean.Position.kept SClean.Position.point
  Certificate.point Certificate.kept Certificate.target Certificate.source

def codeOrigin (run : Run) (tag : Nat) : Addr :=
  if tag = 0 then run.target.machine.x 30 else
    run.a.imageBase+BitVec.ofNat 64 (4*Certificate.point (SClean.Position.point tag))

def Origins (run : Run) (cursor : Cursor) (state : FragmentV1Machine.State) : Prop :=
  SClean.LinksSound.Holds (codeOrigin run) run.a.frames (SClean.Links.atRow cursor.block.context cursor.index) state.machine

def AfterOrigins (run : Run) (cursor : Cursor) (state : FragmentV1Machine.State) : Prop :=
  ∀ q tag, SClean.Links.after (SClean.Links.atRow cursor.block.context cursor.index) cursor.row
    (SClean.Position.source cursor.index) q = some tag →
    SPromote.WordView.view 3238 run.a.frames state.machine q = codeOrigin run tag

theorem composed_link (run : Run) (index : Nat) (bound : index < 8985) (state : Arm64.State)
    (cleanKept : SClean.Position.kept index = true) (tuneKept : Certificate.kept (SClean.Position.point index) = true)
    (pc : state.pc = run.a.imageBase+BitVec.ofNat 64 (4*Certificate.point (SClean.Position.point index))) :
    state.pc+4 = codeOrigin run (index+1) := by
  have first := SClean.PositionSound.step index bound
  rw [cleanKept] at first
  have second := Sound.step (SClean.Position.point index) (clean_index_bound index bound)
  rw [tuneKept] at second
  simp only [↓reduceIte] at first second
  simp only [codeOrigin,show index+1 ≠ 0 by omega,↓reduceIte,first,second,pc,Nat.mul_add,
    BitVec.ofNat_add,BitVec.add_assoc]
  rfl

theorem origin_write (values : Nat → Addr) (frame : Addr) (facts : SClean.Links.Facts) (state : Arm64.State)
    (destination : Reg) (value : Addr) (physical : destination.toNat < 31) (ordinary : destination.toNat ≠ 30)
    (names : facts.known.all (fun pair => SPromote.OriginShape.allowed pair.1) = true)
    (holds : SClean.LinksSound.Holds values frame facts state) :
    SClean.LinksSound.Holds values frame facts (state.writeX destination value) := by
  let register : Fin 31 := ⟨destination.toNat,physical⟩
  have same : Recipe.reg register = destination := (SPromote.PrivateForm.register destination physical).symm
  unfold SClean.LinksSound.Holds SPromote.Links.Holds SPromote.Links.view at holds ⊢
  rw [←same,SPromote.WordView.write_register]
  exact SPromote.OriginMachine.write_preserves values (fun q => SPromote.Abstract.lookup q facts.known) _ register.val value
    (SPromote.OriginMachine.unprotected_absent facts names _ (SPromote.PrivateOrigins.physical_unprotected register ordinary)) holds

theorem origins_load (values : Nat → Addr) (frame : Addr) (facts : SClean.Links.Facts) (state : Arm64.State)
    (size : Size) (destination base : Reg) (mode : Address)
    (scalar : size ≠ .q) (physical : destination.toNat < 31) (ordinary : destination.toNat ≠ 30)
    (noWriteback : (Arm64.address state base mode).2 = none)
    (names : facts.known.all (fun pair => SPromote.OriginShape.allowed pair.1) = true)
    (holds : SClean.LinksSound.Holds values frame facts state) :
    SClean.LinksSound.Holds values frame facts (Arm64.exec (.memory true size destination base mode) state) := by
  rw [memory_load state size destination base mode scalar noWriteback]
  exact origin_write values frame facts state destination _ physical ordinary names holds

theorem origins_store (values : Nat → Addr) (frame : Addr) (facts : SClean.Links.Facts) (state : Arm64.State)
    (size : Size) (input base : Reg) (mode : Address) (scalar : size ≠ .q)
    (noWriteback : (Arm64.address state base mode).2 = none)
    (outside : SPromote.Scope.Outside frame SPromote.Context.links (Arm64.address state base mode).1 size.bytes)
    (names : facts.known.all (fun pair => SPromote.OriginShape.allowed pair.1) = true)
    (holds : SClean.LinksSound.Holds values frame facts state) :
    SClean.LinksSound.Holds values frame facts (Arm64.exec (.memory false size input base mode) state) := by
  rw [memory_store state size input base mode scalar noWriteback]
  exact SPromote.OriginMemory.write_memory values frame facts state _ _ _ names outside holds

theorem private_outside (frame : Addr) (nowrap : frame.toNat+25904 ≤ 2^64) (offset : Addr)
    (aligned : offset.toNat%8 = 0) (within : offset.toNat+8 ≤ 25904)
    (notLink : offset.toNat ∉ SClean.Links.proposal.links) :
    SPromote.Scope.Outside frame SPromote.Context.links (frame+offset) 8 := by
  let slot : Fin 3238 := ⟨offset.toNat/8,by omega⟩
  have numeric : 8*slot.val = offset.toNat := by dsimp [slot]; omega
  have same : BitVec.ofNat 64 (8*slot.val) = offset := by rw [numeric,BitVec.ofNat_toNat,BitVec.setWidth_eq]
  rw [←same]
  apply SPromote.Scope.direct_slot frame 3238 SPromote.Context.links nowrap
    (fun offset member => (SPromote.ProtectedMemory.link_bounds offset member).1)
    (fun offset member => (SPromote.ProtectedMemory.link_bounds offset member).2) slot
  rw [numeric,←SClean.ClassifiedOrigins.link_offsets]
  exact notLink

theorem after_ordinary (cursor : Cursor)
    (notCall : ∀ offset, Local.sourceOption cursor.index ≠ some (.branch true offset))
    (notLink : ∀ load offset, Local.sourceOption cursor.index ≠ some (.memory load .x 30 6 (.offset offset))) :
    ∀ q, SClean.Links.after (SClean.Links.atRow cursor.block.context cursor.index) cursor.row
      (SClean.Position.source cursor.index) q = SPromote.Abstract.lookup q (SClean.Links.atRow cursor.block.context cursor.index).known := by
  intro q
  unfold SClean.Links.after
  split
  · rename_i sourceInstruction offset actual
    have selected := (SClean.Split.Control.selected_branch cursor.index cursor.bounds.2.2 true offset actual).2
    exact False.elim (notCall (SClean.Position.displacement cursor.index offset) selected)
  · rename_i sourceInstruction load offset actual
    have kept := SClean.LinkForms.source cursor.index load offset actual cursor.link_forms
    have selected : Local.sourceOption cursor.index = some (.memory load .x 30 6 (.offset offset)) := by
      change (if SClean.Position.kept cursor.index then some (SClean.Position.target (SClean.Position.point cursor.index)) else none) = _
      rw [kept.1,if_pos rfl,kept.2.1,actual]
      rfl
    exact False.elim (notLink load offset selected)
  · rfl

theorem origins_edge (run : Run) (old : SClean.Split.Run) (cursor : Cursor)
    (sources : SClean.Split.Control.Placement old → FragmentV1Machine.State) (source target : FragmentV1Machine.State)
    (invariant : SClean.Split.Control.RowInvariant old cursor sources source)
    (after : AfterOrigins run cursor target) (next : Nat × Nat) (member : next ∈ cursor.row.successors) :
    SClean.LinksSound.Holds (codeOrigin run) run.a.frames (SClean.Links.atRow next.1 next.2) target.machine := by
  have checked : SClean.Links.edgeCheck (SClean.Links.atRow cursor.block.context cursor.index) cursor.row
      (SClean.Position.source cursor.index) = true := by
    have links := cursor.links
    simp only [SClean.Links.rowCheck,Bool.and_eq_true] at links
    have control := links.2
    rw [invariant.origins.reachable] at control
    simp only [Bool.not_true,Bool.false_or,Bool.and_eq_true] at control
    simpa only [cursor.coordinates.2] using control.1
  exact (SClean.LinksSound.edge _ cursor.row _ (codeOrigin run) run.a.frames target.machine checked after next member).2

end STune.Split.Safety
