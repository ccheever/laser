import STune.Split.Values.Memory
import STune.Split.Values.ReturnTrace
import STune.Split.Values.Entry
import STune.PathCompletion
import SClean.PoolBytes

/-!
[inferred] Actual memory equality excludes saved-link payloads and includes
the bounded shared pool. Code bytes are never compared as scalar data.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — initialize the actual-machine simulation invariant.
-/
namespace STune.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 SClean.Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Certificate.source Certificate.selected Certificate.point

def optional (next : Option Instr) (state : FragmentV1Machine.State) : FragmentV1Machine.State :=
  match next with | none => state | some instruction => Word.exec instruction state

def Meaning (base : Addr) (values : Symbolic.Pair) (source target : Arm64.State) : Prop :=
  ∃ environment : Environment, Based environment base ∧ ADRBased environment base ∧
    Holds values.source environment source ∧ Holds values.target environment target

structure MachinePair (run : STune.Run) (index : Nat) (source target : FragmentV1Machine.State) : Prop where
  sourceEntry : source.entry = (Reference.state run.a run.target).entry
  targetEntry : target.entry = run.target.entry
  sourcePC : source.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*index)
  targetPC : target.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*Certificate.point index)
  sourceBase : source.machine.x 6 = run.a.frames
  targetBase : target.machine.x 6 = run.a.frames
  memory : SPromote.MemoryFrame.EqualOn (SourceReads.Domain run.a) source target
  link : Links.Tagged run.a.imageBase (run.target.machine.x 30) (source.machine.x 30) (target.machine.x 30)
  words : Links.LinkPairs run.a.frames (Links.Tagged run.a.imageBase (run.target.machine.x 30)) source target

theorem initial_pool (run : STune.Run) (index : Nat) (bound : index < 309) :
    (Reference.state run.a run.target).machine.mem (run.a.imageBase+24108+BitVec.ofNat 64 index) =
      run.target.machine.mem (run.a.imageBase+24108+BitVec.ofNat 64 index) := by
  have source := Reference.admitted run.a run.memory run.target run.contract run.machine run.entry
  have target := SPromote.ContractMemory.machine run.a run.memory run.target run.contract run.machine
  have found : run.a.pools.find? (·.name == SClean.PoolBytes.threshold.name) =
      some ⟨SClean.PoolBytes.threshold.name,run.a.imageBase+BitVec.ofNat 64 24108⟩ := by rw [run.entry.pools]; rfl
  have fits : index < SClean.PoolBytes.threshold.bytes.length := by rw [SClean.PoolBytes.threshold_size]; exact bound
  have left := SClean.PoolBytes.matched lexerS3 run.a _ source.2.2.2.2.2.2.2.2.2
    _ SClean.PoolBytes.threshold_member _ found index fits
  have right := SClean.PoolBytes.matched lexerS3 run.a _ target.2.2.2.2.2.2.2.2.2
    _ SClean.PoolBytes.threshold_member _ found index fits
  exact left.trans right.symm

theorem pool_nowrap (run : STune.Run) : (run.a.imageBase+24108).toNat+309 ≤ 2^64 := by
  have extent : run.a.imageBytes = 24420 := by rw [run.entry.extent,DecodeFacts.word_count]
  have bound := run.entry.noWrap
  rw [extent] at bound
  have numeric := Lower.add_toNat run.a.imageBase 24108 (by omega)
  change (run.a.imageBase+BitVec.ofNat 64 24108).toNat+309 ≤ 2^64
  rw [numeric]
  omega

theorem initial_memory (run : STune.Run) :
    SPromote.MemoryFrame.EqualOn (SourceReads.Domain run.a) (Reference.state run.a run.target) run.target := by
  intro address member
  refine ⟨?_,?_⟩
  · rcases member.1 with caller | pool
    · obtain ⟨region,regionMember,inside⟩ := caller
      exact Reference.preserve run.a run.memory run.target run.contract run.entry region regionMember address inside
    · let base : Addr := run.a.imageBase+24108
      have inside : base.toNat ≤ address.toNat ∧ address.toNat < base.toNat+309 := pool
      let index := address.toNat-base.toNat
      have bound : index < 309 := by dsimp [index]; omega
      have nowrap := pool_nowrap run
      have equal : base+BitVec.ofNat 64 index = address := by
        apply BitVec.eq_of_toNat_eq
        rw [Lower.add_toNat base index (by dsimp [base,index] at *; omega)]
        dsimp [index]
        omega
      rw [←equal]
      exact initial_pool run index bound
  · have initialized : run.target.initialized = entryInitialized lexerS3 run.a := run.machine.2.1
    change entryInitialized lexerS3 run.a address = run.target.initialized address
    rw [initialized]

theorem initial_words (run : STune.Run) :
    Links.LinkPairs run.a.frames (Links.Tagged run.a.imageBase (run.target.machine.x 30))
      (Reference.state run.a run.target) run.target := by
  intro offset member initialized
  have bounds := SPromote.ProtectedMemory.link_bounds offset member
  have nowrap : run.a.frames.toNat+25904 ≤ 2^64 := run.entry.frameNoWrap
  have inside : (privateFrameRegion lexerS3 run.a).Contains (run.a.frames+BitVec.ofNat 64 offset) := by
    change run.a.frames.toNat ≤ (run.a.frames+BitVec.ofNat 64 offset).toNat ∧
      (run.a.frames+BitVec.ofNat 64 offset).toNat < run.a.frames.toNat+25904
    rw [Lower.add_toNat _ offset (by omega)]
    omega
  have contract := Reference.admitted run.a run.memory run.target run.contract run.machine run.entry
  have uninitialized := SClean.Split.Memory.Source.entry_frame_uninitialized run.a _ contract _ inside
  change entryInitialized lexerS3 run.a _ = true at initialized
  rw [uninitialized] at initialized
  contradiction

theorem initial_machine (run : STune.Run) : MachinePair run 0 (Reference.state run.a run.target) run.target := by
  have frameBase : run.target.machine.x 6 = run.a.frames := run.machine.2.2.2.2.2.2.2.2
  have entryPC := run.entry.pc
  change run.target.machine.pc = run.a.imageBase+BitVec.ofNat 64 0 at entryPC
  refine ⟨rfl,rfl,entryPC,?_,frameBase,frameBase,initial_memory run,?_,initial_words run⟩
  · rw [Sound.root]
    exact entryPC
  · exact ⟨0,by decide,rfl,rfl⟩

theorem initial_meaning (block : Certificate.Block) (run : STune.Run)
    (empty : block.claims = []) :
    Meaning run.a.imageBase (initial block) (Reference.state run.a run.target).machine run.target.machine := by
  have invariant : EntryInvariant block (Reference.state run.a run.target).machine run.target.machine :=
    ⟨fun _ _ => rfl,rfl,fun _ => rfl,by rw [empty]; intros; contradiction⟩
  have holds := initial_holds block run.a.imageBase _ _ invariant
  have based := entry_based block run.a.imageBase (Reference.state run.a run.target).machine run.target.machine
  exact ⟨entryEnvironment run.a.imageBase (Reference.state run.a run.target).machine run.target.machine,based.1,based.2,holds.1,holds.2⟩

#print axioms initial_machine
#print axioms initial_meaning
end STune.Split.Values
