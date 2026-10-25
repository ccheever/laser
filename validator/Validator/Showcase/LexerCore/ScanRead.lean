import Validator.Showcase.LexerCore.ScanWhitespace
import Validator.Showcase.LexerCore.Effects

/-!
[inferred] Execute the outer body's actual initialized byte load while keeping
the cursor fixed. This prefix is shared by every token and comment branch.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — checked common source-load prefix.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scan
open Hoare.CoreRules Hoare.CoreRules.Symbolic
set_option maxRecDepth 8192

 theorem read_checked (a : EntryInput) (c : Config) (initial current : LexState)
    (start finish cursor available : Nat) (live : LiveFrame LaserFragment.fn_934 c)
    (inv : ScanInvariant a c initial current start finish cursor available)
    (endRead : Inputs c [("end@1289",u64 finish)]) (inside : cursor < finish) :
    ∃ t, Checked lexerS3 a readPrefixCode c .normal [] t ∧ t.frame = c.frame ∧
      LiveFrame LaserFragment.fn_934 t ∧ ScanInvariant a t initial current start finish cursor available ∧
      Effect LaserFragment.fn_934 c t (fun _ => False) ∧
      Inputs t [("c@1484",.bits .w8 (c.state.mem (a.source+BitVec.ofNat 64 cursor)))] := by
  rcases inv with ⟨src,tokens,pool,bounded,ordered,cursorBound,finishBound,
    nref,line,base,seen,depth,ntok,inputs,⟨badCol,badRead,badLower,badUpper⟩,
    tokPrefix,credit,room,tail⟩
  have envInputs : Inputs c (scanEnv current cursor finish badCol) := by
    intro nv member
    simp only [scanEnv,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with hs | rfl | rfl | rfl
    · exact inputs nv (List.mem_append_left _ hs)
    · exact inputs ("i@1393",u64 cursor) (by simp)
    · exact endRead ("end@1289",u64 finish) (by simp)
    · exact badRead ("bad_col@1360",u32 badCol) (by simp)
  have executed := read_prefix_exec LaserFragment.fn_934.locals frozen_prefix_declarations a c.state.mem
    current cursor finish badCol src.1.1.1 inside finishBound
  obtain ⟨t,checked,frame,readEffect,agree,stack⟩ := execControlRead_sound lexerS3 a readPrefixCode c
    live.shape live.distinct (agrees_of_inputs envInputs) (source_lengths src) (source_fetch src) executed
  have afterInputs : Inputs t (current.values "s@1319" ++ [("i@1393",u64 cursor)]) := by
    apply inputs_of_agrees agree
    simp [readEnv,scanEnv,LexState.values,Symbolic.read,Option.toExcept]
  have afterBad : Inputs t [("bad_col@1360",u32 badCol)] := by
    apply inputs_of_agrees agree
    simp [readEnv,scanEnv,LexState.values,Symbolic.read,Option.toExcept]
  have afterByte : Inputs t [("c@1484",.bits .w8 (c.state.mem (a.source+BitVec.ofNat 64 cursor)))] := by
    apply inputs_of_agrees agree
    simp [readEnv,Symbolic.read,Option.toExcept]
  have callers : t.callers = c.callers := by cases checked.segment <;> assumption
  have effect := effect_of_read live frame callers (by simpa only [scan_readonly] using readEffect)
  have afterLive := live.after frame callers effect.2.2.1 effect.2.2.2.1
  refine ⟨t,checked,frame,afterLive,?_,effect,afterByte⟩
  exact ⟨source_of_same_bytes src frame readEffect.1.2.1 readEffect.1.2.2.1,
    tokens_of_same_bytes tokens frame readEffect.1.2.1 readEffect.1.2.2.1,
    pool_of_same_bytes pool frame readEffect.1.2.1 readEffect.1.2.2.1,bounded,ordered,cursorBound,finishBound,
    nref,line,base,seen,depth,ntok,afterInputs,⟨badCol,afterBad,badLower,badUpper⟩,
    tokenPrefix_of_same_bytes tokPrefix readEffect.1.2.1 readEffect.1.2.2.1,credit,room,tail⟩

#print axioms read_checked
end Validator.Showcase.FragmentV1.Lexer.Scan
