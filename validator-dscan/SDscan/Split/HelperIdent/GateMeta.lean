import SDscan.Split.HelperIdent.CallerFields
import SDscan.Split.HelperIdent.CopyPullback
import SDscan.Split.HelperIdent.AtCallTransfer

/-! [inferred] A small caller relation carries shared ordinary memory and
canonical call metadata separately from scratch registers and private homes.
-- @ref LLP 0002.003#34-producers — expose real caller resource boundaries.
-/
namespace SDscan.Split.HelperIdent.Contextual
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine SPromote.CopyMachine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

structure GateMeta (run : Run 0) (source target : FragmentV1Machine.State) : Prop where
  sourceEntry : source.entry = (Reference.state 0 run.a run.target).entry
  targetEntry : target.entry = run.target.entry
  sourceBase : source.machine.x 6 = run.a.frames
  targetBase : target.machine.x 6 = run.a.frames
  stack : source.machine.sp = target.machine.sp
  framePointer : source.machine.x 29 = target.machine.x 29
  memory : SPromote.MemoryFrame.EqualOn (Common run.a) source target

def RootsEqual (a : EntryInput) (source target : FragmentV1Machine.State) : Prop :=
  ∀ q : Fin 31, q.val ∈ callerRoots → source.machine.x q = target.machine.x q

theorem gate_initial (run : Run 0) (source target : FragmentV1Machine.State) (pair : Pair run 2127 source target) :
    GateMeta run source target ∧ RootsEqual run.a source target := by
  have roots : ∀ q ∈ callerRoots, q ∈ (row 2127).live := by decide +kernel
  have registers := fun q member => register run 2127 source target pair q (roots q.val member)
  exact ⟨⟨pair.sourceEntry,pair.targetEntry,pair.sourceBase,pair.targetBase,pair.stack,registers 29 (by decide),pair.memory⟩,registers⟩

theorem GateMeta.after (run : Run 0) (source target : FragmentV1Machine.State) (paired : GateMeta run source target)
    (left right : List Instr) (ll : Word.Located SShape.shapedImage left source) (rl : Word.Located localImage right target)
    (memory : SPromote.MemoryFrame.EqualOn (Common run.a) (Word.execute left source) (Word.execute right target)) :
    GateMeta run (Word.execute left source) (Word.execute right target) := by
  have l := SClean.ReservedPath.execute left source (source_reserved _ _ ll)
  have r := SClean.ReservedPath.execute right target (target_reserved_path _ _ rl)
  exact ⟨by rw [Word.execute_entry]; exact paired.sourceEntry,by rw [Word.execute_entry]; exact paired.targetEntry,
    l.2.1.trans paired.sourceBase,r.2.1.trans paired.targetBase,l.1.trans (paired.stack.trans r.1.symm),
    l.2.2.2.1.trans (paired.framePointer.trans r.2.2.2.1.symm),memory⟩

theorem GateMeta.sourceInput (run : Run 0) (source target : FragmentV1Machine.State) (paired : GateMeta run source target) : source.entry.input = run.a := by rw [paired.sourceEntry]; rfl
 theorem GateMeta.targetInput (run : Run 0) (source target : FragmentV1Machine.State) (paired : GateMeta run source target) : target.entry.input = run.a := by rw [paired.targetEntry,run.entry.canonical]; rfl
 theorem GateMeta.sourceRegion (run : Run 0) (source target : FragmentV1Machine.State) (paired : GateMeta run source target) : Recipe.frameRegion lexerS3 run.a ∈ source.entry.regions := by rw [paired.sourceEntry]; exact privateFrameRegion_mem _ _
 theorem GateMeta.targetRegion (run : Run 0) (source target : FragmentV1Machine.State) (paired : GateMeta run source target) : Recipe.frameRegion lexerS3 run.a ∈ target.entry.regions := by rw [paired.targetEntry,run.entry.canonical]; exact privateFrameRegion_mem _ _
 theorem GateMeta.regions (run : Run 0) (source target : FragmentV1Machine.State) (paired : GateMeta run source target) : source.entry.regions = target.entry.regions := by rw [paired.sourceEntry,paired.targetEntry,run.entry.canonical]; rfl

theorem roots_kept (a : EntryInput) (code : List Instr) (source target : FragmentV1Machine.State)
    (roots : RootsEqual a source target) (keeps : ∀ q ∈ callerRoots, code.all (SClean.RegisterPath.keeps q) = true) :
    RootsEqual a (Word.execute code source) (Word.execute code target) := by
  intro q member
  rw [SClean.RegisterPath.execute code q source (keeps q.val member),SClean.RegisterPath.execute code q target (keeps q.val member)]
  exact roots q member

theorem readonly_pair (a : EntryInput) (code : List Instr) (source target : FragmentV1Machine.State)
    (checked : code.all SShape.Split.Values.Scan.readOnly = true)
    (memory : SPromote.MemoryFrame.EqualOn (Common a) source target) :
    SPromote.MemoryFrame.EqualOn (Common a) (Word.execute code source) (Word.execute code target) :=
  SPromote.MemoryFrame.pair_frame _ source target _ _ memory
    (fun address _ => SShape.Split.Values.Scan.readOnly_frame code source checked address)
    (fun address _ => SShape.Split.Values.Scan.readOnly_frame code target checked address)

theorem roots_view (a : EntryInput) (source target : FragmentV1Machine.State)
    (roots : RootsEqual a source target) (q : Nat) (member : q ∈ callerRoots) :
    SPromote.WordView.view 3238 a.frames source.machine q = SPromote.WordView.view 3238 a.frames target.machine q := by
  have bound : q < 31 := by
    have finite : ∀ q ∈ callerRoots, q < 31 := by decide +kernel
    exact finite q member
  simpa only [SPromote.WordView.view,bound,↓reduceDIte] using roots ⟨q,bound⟩ member

 theorem gate_join (run : Run 0) (index : Nat) (join : index ∈ [2195,2245]) (source target : FragmentV1Machine.State)
    (paired : GateMeta run source target) (roots : RootsEqual run.a source target)
    (leftPC : source.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*index))
    (rightPC : target.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*index)) : Pair run index source target := by
  have live : ∀ i ∈ [2195,2245], ∀ q ∈ (row i).live, q ∈ callerRoots := by decide +kernel
  have homes : ∀ i ∈ [2195,2245], (row i).homes = [] := by decide +kernel
  exact ⟨paired.sourceEntry,paired.targetEntry,leftPC,rightPC,paired.sourceBase,paired.targetBase,paired.stack,paired.memory,
    fun q member => roots_view run.a source target roots q (live index join q member),
    fun offset member => False.elim (by rw [homes index join] at member; contradiction)⟩

#print axioms gate_initial
end SDscan.Split.HelperIdent.Contextual
