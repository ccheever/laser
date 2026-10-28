import SClean.BlockShapeSound

/-!
[inferred] A checked table run composes real source/target ISA executions
once concrete row semantics are supplied. The callback is an explicit proof
obligation; this theorem does not infer it from the Boolean checker. Optional
target instructions produce genuine zero-step stuttering.
-- @ref LLP 0002.003#34-producers — lift row soundness through the exact finite checker execution.
-/
namespace SClean.TableFold
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

abbrev Row := Arm64.Instr × Nat

def rowStep (block : BlockData.Block) (state : Tables.State) (row : Row) : Option Tables.State := do
  let next ← Symbolic.step (block.start+row.2) (block.afters[row.2]?.getD []) row.1 (block.target[row.2]?.getD none) (Tables.interpret state)
  return Tables.reify (Tables.keys block) next

def sourceExec (rows : List Row) (source : FragmentV1Machine.State) := Word.execute (rows.map Prod.fst) source

def targetWords (block : BlockData.Block) (rows : List Row) := rows.filterMap (fun row => block.target[row.2]?.getD none)

def targetExec (block : BlockData.Block) (rows : List Row) (target : FragmentV1Machine.State) := Word.execute (targetWords block rows) target

def targetStep (block : BlockData.Block) (row : Row) (target : FragmentV1Machine.State) :=
  match block.target[row.2]?.getD none with | none => target | some instruction => Word.exec instruction target

def Ordered (start : Nat) : List Row → Prop
  | [] => True
  | row::rest => row.2 = start ∧ Ordered (start+1) rest

theorem source_cons (row : Row) (rest : List Row) (source : FragmentV1Machine.State) :
    sourceExec (row::rest) source = sourceExec rest (Word.exec row.1 source) := rfl

theorem target_cons (block : BlockData.Block) (row : Row) (rest : List Row) (target : FragmentV1Machine.State) :
    targetExec block (row::rest) target = targetExec block rest (targetStep block row target) := by
  cases next : block.target[row.2]?.getD none <;> simp only [targetExec,targetWords,List.filterMap_cons,next,targetStep,Word.execute]

theorem ordered_zip (instructions : List Arm64.Instr) (start : Nat) : Ordered start (instructions.zipIdx start) := by
  induction instructions generalizing start with
  | nil => trivial
  | cons instruction rest ih =>
    simp only [List.zipIdx_cons]
    exact ⟨rfl,ih (start+1)⟩

theorem fold (block : BlockData.Block) (allowed : List Row)
    (relation : Nat → Tables.State → FragmentV1Machine.State → FragmentV1Machine.State → Prop)
    (advance : ∀ n row, row ∈ allowed → row.2 = n → ∀ before after source target,
      relation n before source target → rowStep block before row = some after →
      relation (n+1) after (Word.exec row.1 source) (targetStep block row target))
    (rows : List Row) (n : Nat) (before after : Tables.State) (source target : FragmentV1Machine.State)
    (within : ∀ row ∈ rows, row ∈ allowed) (ordered : Ordered n rows) (initial : relation n before source target)
    (checked : rows.foldlM (rowStep block) before = some after) :
    relation (n+rows.length) after (sourceExec rows source) (targetExec block rows target) := by
  induction rows generalizing n before source target with
  | nil => cases checked; exact initial
  | cons row rest ih =>
    cases first : rowStep block before row with
    | none => simp only [List.foldlM_cons,first,Bind.bind,Option.bind] at checked; contradiction
    | some middle =>
      have remaining : rest.foldlM (rowStep block) middle = some after := by
        simpa only [List.foldlM_cons,first,Bind.bind,Option.bind] using checked
      have next := advance n row (within row (List.mem_cons_self)) ordered.1 before middle source target initial first
      have result := ih (n+1) middle (Word.exec row.1 source) (targetStep block row target)
        (fun item member => within item (List.mem_cons_of_mem row member)) ordered.2 next remaining
      have count : (n+1)+rest.length = n+(row::rest).length := by simp only [List.length_cons]; omega
      rw [source_cons,target_cons]
      simpa only [count] using result

theorem checked (block : BlockData.Block)
    (relation : Nat → Tables.State → FragmentV1Machine.State → FragmentV1Machine.State → Prop)
    (advance : ∀ n row, row ∈ block.source.zipIdx.toList → row.2 = n → ∀ before after source target,
      relation n before source target → rowStep block before row = some after →
      relation (n+1) after (Word.exec row.1 source) (targetStep block row target))
    (source target : FragmentV1Machine.State)
    (initial : relation 0 (Tables.reify (Tables.keys block) (Symbolic.initial block.live)) source target)
    (accepted : Tables.check block = true) :
    ∃ final, Tables.execute block = some final ∧ Symbolic.outputCheck block (Tables.interpret final) = true ∧
      relation block.source.size final (Word.execute block.source.toList source) (targetExec block block.source.zipIdx.toList target) := by
  obtain ⟨_shape,final,ran,output⟩ := BlockShapeSound.values block accepted
  have executed : block.source.zipIdx.toList.foldlM (rowStep block) (Tables.reify (Tables.keys block) (Symbolic.initial block.live)) = some final := by
    rw [Array.foldlM_toList]
    exact ran
  have ordered : Ordered 0 block.source.zipIdx.toList := by
    simpa only [Array.toList_zipIdx] using ordered_zip block.source.toList 0
  have result := fold block block.source.zipIdx.toList relation advance block.source.zipIdx.toList 0
    (Tables.reify (Tables.keys block) (Symbolic.initial block.live)) final source target (fun _ member => member) ordered initial executed
  refine ⟨final,ran,output,?_⟩
  simpa only [Array.length_toList,Array.size_zipIdx,Nat.zero_add,sourceExec,Array.toList_zipIdx,List.zipIdx_map_fst,List.length_zipIdx] using result

def OutputMeaning (block : BlockData.Block) (frame : Addr) (state : Tables.State) (source target : FragmentV1Machine.State) : Prop :=
  ∃ environment, Interpretation.Represents (· ∈ block.out) (Tables.get state.source) environment frame source.machine ∧
    Interpretation.Represents (· ∈ block.out) (Tables.get state.target) environment frame target.machine

theorem output (block : BlockData.Block) (frame : Addr) (state : Tables.State) (source target : FragmentV1Machine.State)
    (meaning : OutputMeaning block frame state source target) (accepted : Symbolic.outputCheck block (Tables.interpret state) = true) :
    ∀ q ∈ block.out, q ≠ 30 → Interpretation.valid q = true →
      Interpretation.view frame source.machine q = Interpretation.view frame target.machine q := by
  obtain ⟨environment,left,right⟩ := meaning
  exact ValueInterpretation.output block (Tables.interpret state) environment frame source.machine target.machine left right accepted

#print axioms fold
#print axioms checked
#print axioms output
end SClean.TableFold
