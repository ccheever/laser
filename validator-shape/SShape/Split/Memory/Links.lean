import SShape.Split.Memory.Bytes
import SShape.Sound
import SPromote.Ghost

/-!
[inferred] Link words retain a numerical tuned-to-shaped code-address map.
Its interpretation is required only after the real source has initialized a
saved-link word; arbitrary entry payloads impose no condition.
-- @ref LLP 0002.003#34-producers — preserve actual saved return addresses separately from ordinary equal data.
-/
namespace SShape.Split.Memory.Links
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def codeMap (run : Run) (value : Addr) : Addr :=
  if value = run.target.machine.x 30 then value else
    run.a.imageBase+BitVec.ofNat 64 (4*Certificate.point ((value-run.a.imageBase).toNat/4))

def Origin (run : Run) (value : Addr) : Prop :=
  value = run.target.machine.x 30 ∨ ∃ index, index < 4419 ∧
    (∃ off, Certificate.source index = .branch true off) ∧
    value = run.a.imageBase+BitVec.ofNat 64 (4*(index+1))

def Pair (run : Run) (source target : Addr) : Prop :=
  target = codeMap run source ∧ Origin run source

structure Related (run : Run) (source target : FragmentV1Machine.State) : Prop where
  link : Pair run (source.machine.x 30) (target.machine.x 30)
  words : ∀ offset ∈ SClean.Links.proposal.links,
    source.initialized (run.a.frames+BitVec.ofNat 64 offset) = true →
    Pair run (source.machine.mem.readLE (run.a.frames+BitVec.ofNat 64 offset) 8)
      (target.machine.mem.readLE (run.a.frames+BitVec.ofNat 64 offset) 8)

theorem code_address (run : Run) (index : Nat) (bound : index ≤ 4419) :
    codeMap run (run.a.imageBase+BitVec.ofNat 64 (4*index)) =
      run.a.imageBase+BitVec.ofNat 64 (4*Certificate.point index) := by
  have extent : run.a.imageBytes = 24420 := by rw [run.entry.extent,DecodeFacts.word_count]
  have nowrap : run.a.imageBase.toNat+24420 ≤ 2^64 := by rw [←extent]; exact run.entry.noWrap
  have numeric := Lower.add_toNat run.a.imageBase (4*index) (by omega)
  have different : run.a.imageBase+BitVec.ofNat 64 (4*index) ≠ run.target.machine.x 30 := by
    intro same
    apply run.entry.returnOutside
    change run.a.imageBase.toNat ≤ (run.target.machine.x 30).toNat ∧
      (run.target.machine.x 30).toNat < run.a.imageBase.toNat+4*shapedImage.words.length
    rw [←same,numeric,DecodeFacts.word_count]
    omega
  unfold codeMap
  rw [if_neg different]
  have cancel : run.a.imageBase+BitVec.ofNat 64 (4*index)-run.a.imageBase = BitVec.ofNat 64 (4*index) := by bv_omega
  rw [cancel,BitVec.toNat_ofNat,Nat.mod_eq_of_lt (by omega)]
  have divided : 4*index/4 = index := by omega
  rw [divided]

theorem initial (run : Run) : Related run (Reference.state run.a run.target) run.target := by
  refine ⟨⟨by simp [codeMap,Reference.state,Reference.raw,FragmentV1Machine.lift],Or.inl rfl⟩,?_⟩
  intro offset member initialized
  have bounds : offset%8 = 0 ∧ offset+8 ≤ 25904 := of_decide_eq_true (List.all_eq_true.mp link_bounds offset member)
  have inside : (privateFrameRegion lexerS3 run.a).Contains (run.a.frames+BitVec.ofNat 64 offset) := by
    change run.a.frames.toNat ≤ _ ∧ _ < run.a.frames.toNat+25904
    rw [SPromote.PrivateMemory.byte_toNat run.a.frames offset 25904 run.entry.frameNoWrap (by omega)]
    omega
  have absent := SClean.Split.Safety.entry_frame_uninitialized run.a run.memory run.contract _ inside
  change entryInitialized lexerS3 run.a (run.a.frames+BitVec.ofNat 64 offset) = true at initialized
  rw [absent] at initialized
  contradiction

theorem frame (run : Run) (source target left right : FragmentV1Machine.State)
    (related : Related run source target)
    (leftLink : left.machine.x 30 = source.machine.x 30)
    (rightLink : right.machine.x 30 = target.machine.x 30)
    (leftMemory : ∀ offset ∈ SClean.Links.proposal.links, ∀ i, i < 8 →
      left.machine.mem (run.a.frames+BitVec.ofNat 64 offset+BitVec.ofNat 64 i) =
        source.machine.mem (run.a.frames+BitVec.ofNat 64 offset+BitVec.ofNat 64 i) ∧
      left.initialized (run.a.frames+BitVec.ofNat 64 offset+BitVec.ofNat 64 i) =
        source.initialized (run.a.frames+BitVec.ofNat 64 offset+BitVec.ofNat 64 i))
    (rightMemory : ∀ offset ∈ SClean.Links.proposal.links, ∀ i, i < 8 →
      right.machine.mem (run.a.frames+BitVec.ofNat 64 offset+BitVec.ofNat 64 i) =
        target.machine.mem (run.a.frames+BitVec.ofNat 64 offset+BitVec.ofNat 64 i)) : Related run left right := by
  refine ⟨by rw [leftLink,rightLink]; exact related.link,?_⟩
  intro offset member initialized
  have first := (leftMemory offset member 0 (by decide)).2
  rw [show run.a.frames+BitVec.ofNat 64 offset+BitVec.ofNat 64 0 =
    run.a.frames+BitVec.ofNat 64 offset by bv_omega] at first
  have old := related.words offset member (first.symm.trans initialized)
  have leftWord : left.machine.mem.readLE (run.a.frames+BitVec.ofNat 64 offset) 8 =
      source.machine.mem.readLE (run.a.frames+BitVec.ofNat 64 offset) 8 :=
    Lower.readLE_congr _ _ _ _ (fun i bound => (leftMemory offset member i bound).1)
  have rightWord : right.machine.mem.readLE (run.a.frames+BitVec.ofNat 64 offset) 8 =
      target.machine.mem.readLE (run.a.frames+BitVec.ofNat 64 offset) 8 :=
    Lower.readLE_congr _ _ _ _ (rightMemory offset member)
  rw [leftWord,rightWord]
  exact old

theorem call (run : Run) (source target : FragmentV1Machine.State) (index : Nat) (left right : Addr)
    (bound : index < 4419) (width : (Certificate.row index).width = true)
    (sourceShape : Certificate.source index = .branch true left)
    (sourcePC : source.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*index))
    (targetPC : target.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*Certificate.point index))
    (related : Related run source target) :
    Related run (Word.exec (.branch true left) source) (Word.exec (.branch true right) target) := by
  have next := Sound.step index bound
  rw [width] at next
  simp only [↓reduceIte] at next
  have pointer : target.machine.pc+4 = codeMap run (source.machine.pc+4) := by
    have sourceNext : source.machine.pc+4 = run.a.imageBase+BitVec.ofNat 64 (4*(index+1)) := by rw [sourcePC]; bv_omega
    rw [sourceNext,code_address run (index+1) (by omega),next,targetPC]
    bv_omega
  refine ⟨?_,?_⟩
  · constructor
    · simpa [Word.exec,Arm64.exec,Arm64.State.writeX,show (30 : Reg).toNat = 30 from rfl,
        show (30 : Fin 31).val = 30 from rfl] using pointer
    · apply Or.inr
      refine ⟨index,bound,⟨left,sourceShape⟩,?_⟩
      change (source.machine.writeX 30 (source.machine.pc+4)).x 30 = _
      simp only [Arm64.State.writeX,show (30 : Reg).toNat = 30 from rfl,
        show (30 : Fin 31).val = 30 from rfl,show (30 : Nat) < 31 by decide,↓reduceDIte,↓reduceIte]
      rw [sourcePC]
      bv_omega
  · intro offset member initialized
    have unchanged := SPromote.MemoryFrame.no_stores (fun _ => True) (.branch true left) source rfl
      (run.a.frames+BitVec.ofNat 64 offset) trivial
    exact related.words offset member (unchanged.2.symm.trans initialized)

#print axioms code_address
#print axioms initial
#print axioms call
end SShape.Split.Memory.Links
