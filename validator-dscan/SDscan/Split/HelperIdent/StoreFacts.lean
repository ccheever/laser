import SDscan.Split.HelperIdent.MemoryViews

/-! [inferred] Physical stores preserve scalar values and shared bytes; their
possible frame definitions have only private-home names.
-- @ref LLP 0002.003#34-producers — retain actual store payloads and dead-cell separation.
-/
namespace SDscan.Split.HelperIdent.Contextual
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

theorem store_definitions_large (size : Size) (rt rn : Reg) (mode : Address) (summary : SPromote.Static.Effects)
    (shape : SPromote.Static.effects (.memory false size rt rn mode) = some summary) :
    ∀ q ∈ summary.definitions, 100000 ≤ q := by
  let slot := match size,rn.toNat,mode with
    | .x,6,.offset off => if SPromote.Static.plan (100000+off.toNat) ≠ 100000+off.toNat then [100000+off.toNat] else []
    | _,_,_ => []
  change some (SPromote.Static.normalize ⟨SPromote.Static.register rn++SPromote.Static.addressInputs mode++SPromote.Static.register rt++[],slot⟩) = some summary at shape
  intro q member
  rw [←Option.some.inj shape,SPromote.SummarySound.mem_normalize_definitions] at member
  dsimp only [slot] at member
  split at member
  · split at member <;> simp only [List.mem_singleton,List.not_mem_nil] at member <;> omega
  · contradiction

theorem store_view (frame : Addr) (s : Arm64.State) (size : Size) (rt rn : Reg) (mode : Address)
    (scalar : size ≠ .q) (noWB : SClean.RegisterPath.noWriteback (.memory false size rt rn mode) = true)
    (q : Nat) (valid : q < 31 ∨ q = 32) :
    SPromote.WordView.view 3238 frame (Arm64.exec (.memory false size rt rn mode) s) q = SPromote.WordView.view 3238 frame s q := by
  rw [memory_store_state s size rt rn mode scalar noWB]
  rcases valid with physical | rfl
  · simp only [SPromote.WordView.view,physical,↓reduceDIte]
  · rfl

theorem common_memory_store (a : EntryInput) (source target : FragmentV1Machine.State)
    (size : Size) (rt rn : Reg) (mode : Address) (scalar : size ≠ .q)
    (noWB : SClean.RegisterPath.noWriteback (.memory false size rt rn mode) = true)
    (address : (Arm64.address source.machine rn mode).1 = (Arm64.address target.machine rn mode).1)
    (payload : source.machine.readX rt = target.machine.readX rt)
    (related : SPromote.MemoryFrame.EqualOn (Common a) source target) :
    SPromote.MemoryFrame.EqualOn (Common a) (Word.exec (.memory false size rt rn mode) source) (Word.exec (.memory false size rt rn mode) target) := by
  intro byte member
  constructor
  · change (Arm64.exec (.memory false size rt rn mode) source.machine).mem byte = (Arm64.exec (.memory false size rt rn mode) target.machine).mem byte
    rw [memory_store_state source.machine size rt rn mode scalar noWB,memory_store_state target.machine size rt rn mode scalar noWB]
    simp only [←address,←payload]
    exact SPromote.PrivateMemory.common_store (Common a) source.machine.mem target.machine.mem
      (fun address inside => (related address inside).1) _ _ _ byte member
  · have stores : Arm64.Conformance.stores (.memory false size rt rn mode) source.machine =
        Arm64.Conformance.stores (.memory false size rt rn mode) target.machine := by
      simp only [Arm64.Conformance.stores,address]
    simp only [Word.exec,(related byte member).2,SPromote.MemoryFrame.written_equal _ _ _ _ stores byte]

theorem store_same_cell (a : EntryInput) (source target : FragmentV1Machine.State) (rt : Reg) (offset : Addr)
    (sourceBase : source.machine.x 6 = a.frames) (targetBase : target.machine.x 6 = a.frames)
    (payload : source.machine.readX rt = target.machine.readX rt) :
    CellPair a offset.toNat (Word.exec (.memory false .x rt 6 (.offset offset)) source) (Word.exec (.memory false .x rt 6 (.offset offset)) target) := by
  have word (s : FragmentV1Machine.State) (base : s.machine.x 6 = a.frames) :
      (Word.exec (.memory false .x rt 6 (.offset offset)) s).machine.mem.readLE (a.frames+BitVec.ofNat 64 offset.toNat) 8 = s.machine.readX rt := by
    change (Arm64.exec (.memory false .x rt 6 (.offset offset)) s.machine).mem.readLE _ 8 = _
    rw [memory_store_state s.machine .x rt 6 (.offset offset) (by decide) rfl]
    simp only [Size.bytes,BitVec.setWidth_eq]
    change (s.machine.mem.writeLE (s.machine.x 6+offset) 8 (s.machine.readX rt)).readLE (a.frames+BitVec.ofNat 64 offset.toNat) 8 = _
    rw [base,BitVec.ofNat_toNat,BitVec.setWidth_eq,readLE_writeLE _ _ 8 _ (by decide)]

  have init (s : FragmentV1Machine.State) (base : s.machine.x 6 = a.frames) :
      SlotInitialized (Word.exec (.memory false .x rt 6 (.offset offset)) s) (a.frames+BitVec.ofNat 64 offset.toNat) := by
    have saved := store_slotInitialized s rt 6 offset
    change SlotInitialized _ (s.machine.x 6+offset) at saved
    simpa only [base,BitVec.ofNat_toNat,BitVec.setWidth_eq] using saved
  refine ⟨(word source sourceBase).trans (payload.trans (word target targetBase).symm),?_⟩
  intro byte bound
  rw [init source sourceBase byte bound,init target targetBase byte bound]

#print axioms common_memory_store
end SDscan.Split.HelperIdent.Contextual
