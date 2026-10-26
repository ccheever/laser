import S4Shape.V2.ScanJoint.SitesEndpointAdmissions

-- @ref LLP 0002.003#118-s4-the-route — isolate the exact suspended-cell value injection required by scalar helper EntryPair, without relating discarded private names.
namespace S4Shape.V2.ScanJoint.Sites
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape.Callee
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 4000000
set_option maxRecDepth 16384

structure CallerMap (c d : Config) where
  owns : Nat → Prop
  rename : Nat → Nat
  injective : ∀ x y, owns x → owns y → rename x = rename y → x = y
  current : ∀ b ∈ c.frame.bindings, owns b.cell
  callers : ∀ saved ∈ c.callers, ∀ b ∈ saved.frame.bindings, owns b.cell
  bounds : ∀ cell, owns cell → cell < c.state.nextCell ∧ rename cell < d.state.nextCell
  values : ∀ cell, owns cell → c.state.cells cell = d.state.cells (rename cell)
  publicOnly : ∀ cell, owns cell →
    (∃ b ∈ c.frame.bindings, b.cell = cell) ∨
    (∃ saved ∈ c.callers, ∃ b ∈ saved.frame.bindings, b.cell = cell)

def CallerMap.of_suspended (map : SuspendedCellMap c d) : CallerMap c d :=
  ⟨map.owns,map.rename,map.injective,map.current,map.callers,map.bounds,map.values,map.publicOnly⟩

theorem scalar_prepared_of_map (sync : ScanProgress.Sync o c d current cursor)
    (frozen : CallSetup lexerS3 fn c baseF) (variant : CallSetup shapeProgram vn d baseV)
    (lookupF : lexerS3.function frozen.name = .ok fn) (lookupV : shapeProgram.function variant.name = .ok vn)
    (pre : P o.af baseF) (readyF : FrameReady fn baseF) (readyV : FrameReady vn baseV)
    (modes : vn.params = fn.params) (noInouts : inoutNames fn = []) (map : CallerMap c d)
    (formals : ∀ name ∈ fn.params.flatMap paramNames, baseF.frame.read baseF.state name = baseV.frame.read baseV.state name)
    (buffers : ∀ spec, Param.buffer spec ∈ fn.params → baseF.frame.buffer spec.name = baseV.frame.buffer spec.name) :
    ∃ setup : PreparedPair shapeProgram fn vn P c d, setup.entry.af = o.af ∧ setup.entry.av = o.av := by
  have namesV : distinct (d.frame.buffers.map (·.name)) = true := by
    rw [sync.variantFrame]; exact o.entries.variantBufferDistinct
  have constants : ∀ pool ∈ lexerS3.constants, baseF.frame.buffer pool.name = baseV.frame.buffer pool.name := by
    intro pool member
    obtain ⟨placement,_,buffer,_⟩ := sync.pools pool (by rwa [constants_eq])
    have source : c.frame.buffer pool.name = .ok ⟨pool.name,pool.name,.constant,placement.base,pool.bytes.length,"u8",false⟩ := by
      rw [sync.frozenFrame,o.entries.constants pool member,←sync.variantFrame]
      exact buffer
    exact (frozen.constant_buffer (buffer := ⟨pool.name,pool.name,.constant,placement.base,pool.bytes.length,"u8",false⟩)
      source rfl).trans (variant.constant_buffer buffer rfl).symm
  have memory : PublicEqual (Public o.af) baseF baseV := by
    intro addr visible
    simpa only [frozen.memory.1,frozen.memory.2,variant.memory.1,variant.memory.2] using sync.memory addr visible
  let detachedEntries := detached_scalar_entry readyF readyV modes noInouts frozen.bindings variant.bindings
    (variant.buffer_distinct namesV) formals buffers constants memory
  have storageF := storage_of_live frozen sync.frozenLive (by rw [sync.frozenFrame]; exact o.entries.frozenBindings)
  have storageV := storage_of_live variant sync.variantLive (by rw [sync.variantFrame]; exact o.entries.variantBindings)
  have oldBounds : ∀ saved ∈ baseV.callers, ∀ b ∈ saved.frame.bindings, b.cell < d.state.nextCell := by
    intro saved member b owned
    rw [variant.callers] at member
    rcases List.mem_cons.mp member with rfl | member
    · exact (sync.variantLive.bounds b owned).1
    · rw [sync.variantCallers] at member
      exact Nat.lt_of_lt_of_le (o.entries.variantCallerBounds saved member b owned) sync.variantEffect.2.2.1
  have freshF := frozen.no_inout_fresh lookupF noInouts
  have freshV := variant.no_inout_fresh lookupV (by simpa only [inoutNames,modes] using noInouts)
  let entries : EntryPair fn vn (Public o.af) baseF baseV := {
    frozenReady := readyF
    variantReady := readyV
    parameterModes := modes
    frozenBindings := frozen.bindings
    variantBindings := variant.bindings
    variantBufferDistinct := variant.buffer_distinct namesV
    variantPrivateFresh := by
      intro saved member b owned e memberE _
      have lower := oldBounds saved member b owned
      have upper := freshV e memberE
      omega
    variantCallerBounds := fun saved member b owned => Nat.lt_of_lt_of_le (oldBounds saved member b owned) variant.nextCell_mono
    formals := formals
    buffers := buffers
    constants := constants
    aliases := detachedEntries.aliases
    memory := memory
    cells := {
      owns := map.owns
      rename := map.rename
      injective := map.injective
      callers := by
        intro saved member b owned
        rw [frozen.callers] at member
        rcases List.mem_cons.mp member with rfl | member
        · exact map.current b owned
        · exact map.callers saved member b owned
      inouts := by
        intro ns formal name member
        have impossible : name ∈ inoutNames fn := List.mem_flatMap.mpr ⟨.inout ns,formal,member⟩
        simp only [noInouts,List.not_mem_nil] at impossible
      bounds := fun cell owned => ⟨Nat.lt_of_lt_of_le (map.bounds cell owned).1 frozen.nextCell_mono,
        Nat.lt_of_lt_of_le (map.bounds cell owned).2 variant.nextCell_mono⟩
      values := fun cell owned => (storageF.oldCells cell (map.bounds cell owned).1).trans
        ((map.values cell owned).trans (storageV.oldCells _ (map.bounds cell owned).2).symm)
      publicOnly := by
        intro cell owned
        left
        rcases map.publicOnly cell owned with ⟨b,member,same⟩ | ⟨saved,member,b,binding,same⟩
        · exact ⟨⟨c.frame,frozen.rest,frozen.destinations⟩,by rw [frozen.callers]; simp,b,member,same⟩
        · exact ⟨saved,by rw [frozen.callers]; exact List.mem_cons_of_mem _ member,b,binding,same⟩
      frozenSeparation := by
        intro b member owned
        have lower := (map.bounds b.cell owned).1
        have upper := freshF b member
        omega
      variantSeparation := by
        intro b member cell owned same
        have lower := (map.bounds cell owned).2
        have upper := freshV b member
        omega } }
  let setup : PreparedPair shapeProgram fn vn P c d :=
    ⟨⟨o.af,o.av,baseF,baseV,pre,entries,
      by rw [frozen.memory.1,variant.memory.1]; exact sameCaller_of_public o sync.memory,
      by rw [variant.memory.1]; exact sync.contract,variant.pools sync.pools⟩,frozen,variant⟩
  exact ⟨setup,rfl,rfl⟩

#print axioms scalar_prepared_of_map
end S4Shape.V2.ScanJoint.Sites
