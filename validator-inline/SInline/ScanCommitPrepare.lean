import S4Shape.V2.ScanValues.CommitCode
import SInline.PureRewrite
import SInline.CallerDeclarations
import SInline.ScanRelation

-- @ref LLP 0002.003#118-s4-the-route — reuse the entire shared scalar commit prefix while stopping at the actual expanded emit body.
namespace SInline.ScanCommitPrepare
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open Hoare.CoreRules.Symbolic
open S4Shape.V2.ScanProgress (Path)
open S4Shape.V2.ScanValues
open S4Shape.V2.ScanValues.Commit
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem spine_map (rewrite : Stmt → Stmt) (hom : CodeContext.Homomorphic rewrite)
    (spine : ScanSplit.Commit.Spine prefix_ tail whole) :
    ScanSplit.Commit.Spine (rewrite prefix_) (rewrite tail) (rewrite whole) := by
  induction spine with
  | last head tail => rw [hom.seq]; exact .last _ _
  | seq head spine ih => rw [hom.seq,hom.seq]; exact .seq _ ih

theorem rewritten_spine : ScanSplit.Commit.Spine
    (ScanCode.rewrite (.seq seenSetup columnArithmetic)) (ScanCode.rewrite emitStatement)
    (ScanCode.rewrite emission) :=
  spine_map ScanCode.rewrite (CodeContext.inline_homomorphic S4Shape.V2.shapeProgram.functions) emission_spine

/-- Actual target prefix through first/second/seen and both column guards.
It stops at the real emit statement with the cursor and caller aliases intact. -/
theorem prepare (a : EntryInput) (c : Config) (initial current : LexState)
    (cursor next finish kind depth : Nat) (rest : List Task)
    (live : LiveFrame inlineScan c)
    (inputs : Inputs c (({current with depth := depth} : LexState).values "s@1319" ++
      ScanSplit.Commit.extras next cursor finish kind (cursor-initial.base+1)))
    (seenBound : current.seen < 2^64) (seenSize : current.seen+1 ≤ 9007199254740991)
    (ordered : current.base ≤ cursor) (bound : cursor ≤ 16777214)
    (todo : c.todo = (tasks []).map (CodeContext.task ScanCode.rewrite) ++ rest) :
    ∃ t, Path inlineProgram a c t ∧ LiveFrame inlineScan t ∧ t.frame = c.frame ∧
      LocalEffect c.frame commitKeep c.state t.state ∧
      Inputs t ((ScanSplit.Commit.preEmit current kind depth).values "s@1319" ++
        ScanSplit.Commit.extras next cursor finish kind (cursor-initial.base+1)) ∧
      t.todo = .stmt (ScanCode.rewrite emitStatement) :: rest := by
  let s : LexState := {current with depth := depth}
  let env := s.values "s@1319" ++ ScanSplit.Commit.extras next cursor finish kind (cursor-initial.base+1)
  have classInputs : Inputs c (classInput s.seen kind env) := by
    intro nv member
    simp only [classInput,List.mem_append,List.mem_cons,List.mem_nil_iff,or_false] at member
    rcases member with (rfl | rfl) | member
    · exact inputs ("s@1319.seen",u64 s.seen) (by simp [s,LexState.values])
    · exact inputs ("kind@1773",u32 kind) (by simp [ScanSplit.Commit.extras])
    · exact inputs nv member
  obtain ⟨t1,path1,live1,frame1,effect1,agree1,todo1⟩ := Lockstep.scalar_path
    (p := inlineProgram) (a := a) live (agrees_of_inputs classInputs) todo
    (PureRewrite.extend ScanCode.rewrite (CodeContext.inline_homomorphic S4Shape.V2.shapeProgram.functions)
      S4Shape.V2.shapeScan.locals inlineScan.locals CallerDeclarations.scan commitKeep noLengths
      classification _ _ _ (classification_exec s.seen kind env seenBound))
  let env1 := classEnv s.seen kind env
  have readSeen : Symbolic.read env1 "s@1319.seen" = .ok (u64 current.seen) := by
    by_cases zero : current.seen = 0 <;> by_cases one : current.seen = 1 <;>
      simp [env1,classEnv,classInput,env,s,LexState.values,read_cons,zero,one]
  obtain ⟨t2,path2,live2,frame2,effect2,agree2,todo2⟩ := Lockstep.scalar_path
    (p := inlineProgram) (a := a) live1 agree1 todo1 (PureRewrite.extend ScanCode.rewrite (CodeContext.inline_homomorphic S4Shape.V2.shapeProgram.functions)
      S4Shape.V2.shapeScan.locals inlineScan.locals CallerDeclarations.scan commitKeep noLengths
      increment _ _ _ (increment_exec env1 current.seen readSeen seenSize))
  let finalEnv := ("s@1319.seen",u64 (current.seen+1))::env1
  have readBegin : Symbolic.read finalEnv "begin@1610" = .ok (u64 cursor) := by
    by_cases zero : current.seen = 0 <;> by_cases one : current.seen = 1 <;>
      simp [finalEnv,env1,classEnv,classInput,env,s,LexState.values,ScanSplit.Commit.extras,
        read_cons,zero,one]
  have readBase : Symbolic.read finalEnv "s@1319.base" = .ok (u64 current.base) := by
    by_cases zero : current.seen = 0 <;> by_cases one : current.seen = 1 <;>
      simp [finalEnv,env1,classEnv,classInput,env,s,LexState.values,read_cons,zero,one]
  have prefixRun : Symbolic.exec inlineScan.locals commitKeep noLengths env1
      (ScanCode.rewrite (.seq seenSetup columnArithmetic)) = .ok (finalEnv,none) :=
    PureRewrite.extend ScanCode.rewrite (CodeContext.inline_homomorphic S4Shape.V2.shapeProgram.functions)
      S4Shape.V2.shapeScan.locals inlineScan.locals CallerDeclarations.scan commitKeep noLengths
      (.seq seenSetup columnArithmetic) _ _ _
      (Symbolic.pure_seq (seen_setup_exec env1 current.seen readSeen)
        (column_exec finalEnv cursor current.base readBegin readBase ordered bound))
  obtain ⟨t,path3,liveT,frame3,effect3,agree3,todo3⟩ := Lockstep.spine_path
    (p := inlineProgram) (a := a) rewritten_spine t2 rest env1 finalEnv live2 agree2 todo2 prefixRun
  have effect2' : LocalEffect c.frame commitKeep t1.state t2.state := by simpa only [frame1] using effect2
  have effect3' : LocalEffect c.frame commitKeep t2.state t.state := by simpa only [frame2,frame1] using effect3
  refine ⟨t,path1.trans (path2.trans path3),liveT,frame3.trans (frame2.trans frame1),
    effect1.trans (effect2'.trans effect3'),?_,todo3⟩
  apply inputs_of_agrees agree3
  intro nv member
  by_cases zero : current.seen = 0 <;> by_cases one : current.seen = 1 <;>
    simp [ScanSplit.Commit.preEmit,ScanSplit.Commit.classified,LexState.values,ScanSplit.Commit.extras,
      zero,one] at member <;>
    rcases member with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;>
    simp [finalEnv,env1,classEnv,classInput,env,s,LexState.values,ScanSplit.Commit.extras,
      read_cons,zero,one]


#print axioms prepare
#print axioms spine_map
end SInline.ScanCommitPrepare
