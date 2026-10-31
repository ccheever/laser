import SDscan.Split.InlineIdent.Replay.Checked

/-! [inferred] Logical reading of the checked finite demand bitsets.
-- @ref LLP 0002.003#34-producers — obtain semantic carry premises from the independent bitset checker.
-/
namespace SDscan.Split.InlineIdent
open Validator
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false

theorem keyBits_fold (keys : List Nat) (initial key : Nat) :
    (keys.foldl (fun bits next => bits ||| 2^next) initial).testBit key =
      (initial.testBit key || keys.contains key) := by
  induction keys generalizing initial with
  | nil => simp
  | cons next rest ih =>
    rw [List.foldl_cons,ih,Nat.testBit_or,Nat.testBit_two_pow]
    simp only [List.contains_cons,beq_iff_eq]
    by_cases same : next = key
    · subst next
      simp
    · have different : (key == next) = false := beq_eq_false_iff_ne.mpr (Ne.symm same)
      simp [same,different]

theorem keyBits_bit (keys : List Nat) (key : Nat) :
    (keyBits keys).testBit key = keys.contains key := by
  rw [keyBits,keyBits_fold]
  have zero : Nat.testBit 0 key = false := by exact Nat.zero_testBit key
  rw [zero,Bool.false_or]

theorem subsetBits_sound (left right : Nat) (checked : subsetBits left right = true)
    (key : Nat) (member : left.testBit key = true) : right.testBit key = true := by
  have equal : left &&& right = left := by
    simpa only [subsetBits,beq_iff_eq] using checked
  have bits := congrArg (fun value : Nat => value.testBit key) equal
  simp only [Nat.testBit_and,member,Bool.true_and] at bits
  exact bits

theorem carryBits_sound (before definitions after key : Nat)
    (checked : subsetBits after (before ||| definitions) = true)
    (member : after.testBit key = true) (unwritten : definitions.testBit key = false) :
    before.testBit key = true := by
  have carried := subsetBits_sound _ _ checked key member
  simpa only [Nat.testBit_or,unwritten,Bool.or_false] using carried

structure ReplayFacts (number : Nat) : Prop where
  indexBound : (replayRow number).index < 4359
  effects : replayEffects (replayRow number).index = some ((replayRow number).uses,(replayRow number).definitions)
  edges : (replayRow number).next.map (fun next => ((replayRow next).context,(replayRow next).index)) =
    replayNext (replayRow number).context (replayRow number).index
  nextBound : ∀ next ∈ (replayRow number).next, next < 4669
  input : ∀ key, (replayRow number).uses.testBit key = true → (replayRow number).live.testBit key = true
  carry : ∀ next ∈ (replayRow number).next, ∀ key,
    (replayRow next).live.testBit key = true → (replayRow number).definitions.testBit key = false →
      (replayRow number).live.testBit key = true

theorem replay_facts (number : Nat) (bound : number < 4669) : ReplayFacts number := by
  have checked := replay_checked number bound
  simp only [replayCheck,Bool.and_eq_true] at checked
  obtain ⟨⟨⟨⟨⟨⟨ranges,effects⟩,edges⟩,next⟩,input⟩,_exit⟩,_join⟩ := checked
  refine ⟨(of_decide_eq_true ranges).1,of_decide_eq_true effects,of_decide_eq_true edges,?_,?_,?_⟩
  · intro successor member
    exact of_decide_eq_true (Bool.and_eq_true_iff.mp (List.all_eq_true.mp next successor member)).1
  · exact fun key member => subsetBits_sound _ _ input key member
  · intro successor member key needed unwritten
    exact carryBits_sound _ _ _ key (Bool.and_eq_true_iff.mp (List.all_eq_true.mp next successor member)).2 needed unwritten

#print axioms replay_facts
end SDscan.Split.InlineIdent
