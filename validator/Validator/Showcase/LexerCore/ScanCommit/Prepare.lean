import Validator.Showcase.LexerCore.ScanCommit.Path

/-!
[inferred] Execute classification and every emit argument assignment at the real
continuation. No preinitialized argument temporary is assumed.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — establish emit's exact precondition.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanSplit.Commit
open Hoare.CoreRules Scan
set_option maxRecDepth 8192
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def preEmit (s : LexState) (kind depth : Nat) : LexState :=
  { classified s kind with depth := depth, seen := s.seen+1 }

def args (kind cursor next base : Nat) : Symbolic.Env :=
  [("$callArgument422",u32 kind),("$callArgument423",u64 cursor),
   ("$callArgument424",u64 next),("$callArgument429",u64 (cursor-base+1))]

theorem prepare (a : EntryInput) (c : Config) (initial current : LexState)
    (start finish cursor next kind depth : Nat) (rest : List Task)
    (live : LiveFrame LaserFragment.fn_934 c)
    (inputs : Inputs c (({ current with depth := depth } : LexState).values "s@1319" ++
      extras next cursor finish kind (cursor-initial.base+1)))
    (seenBound : current.seen < 2^64) (seenSize : current.seen+1 ≤ 9007199254740991)
    (ordered : current.base ≤ cursor) (bound : cursor ≤ 16777214)
    (todo : c.todo = commitTasks rest) :
    ∃ t, Path a initial start finish c t ∧ LiveFrame LaserFragment.fn_934 t ∧
      t.frame = c.frame ∧ LocalEffect c.frame keep c.state t.state ∧
      Inputs t ((preEmit current kind depth).values "s@1319" ++
        extras next cursor finish kind (cursor-initial.base+1) ++ args kind cursor next current.base) ∧
      t.todo = .stmt emissionStatement :: rest := by
  let s : LexState := { current with depth := depth }
  let env := s.values "s@1319" ++ extras next cursor finish kind (cursor-initial.base+1)
  have classInputs : Inputs c (classInput s.seen kind env) := by
    intro nv hm
    simp only [classInput,List.append_assoc,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at hm
    rcases hm with (rfl | rfl) | hm
    · exact inputs ("s@1319.seen",u64 s.seen) (by simp [s,LexState.values])
    · exact inputs ("kind@1773",u32 kind) (by simp [extras])
    · exact inputs nv hm
  obtain ⟨t1,path1,live1,frame1,effect1,agree1,todo1⟩ :=
    pure_path a c initial start finish classification (.stmt increment::.stmt emission::rest)
      (classInput s.seen kind env) (classEnv s.seen kind env) live (agrees_of_inputs classInputs) todo
      (classification_exec s.seen kind env seenBound)
  let env1 := (classified s kind).values "s@1319" ++ extras next cursor finish kind (cursor-initial.base+1)
  have inputs1 : Inputs t1 env1 := inputs_of_agrees agree1 (class_reads s next cursor finish kind _)
  have readSeen : Symbolic.read env1 "s@1319.seen" = .ok (u64 current.seen) := by
    simp [env1,classified,s,LexState.values,Symbolic.read_cons]
  obtain ⟨t2,path2,live2,frame2,effect2,agree2,todo2⟩ :=
    pure_path a t1 initial start finish increment (.stmt emission::rest) env1 (incrementEnv current.seen env1)
      live1 (agrees_of_inputs inputs1) todo1 (increment_exec current.seen env1 readSeen seenSize)
  let setup := setupInput current.seen kind cursor next current.base env1
  have setupInputs : Inputs t2 setup := by
    apply inputs_of_agrees agree2
    intro nv hm
    simp [setup,setupInput,env1,classified,s,LexState.values,extras] at hm
    rcases hm with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;>
      simp [incrementEnv,env1,classified,s,LexState.values,extras,Symbolic.read_cons]
  let tailEnv : Symbolic.Env :=
    ("$callArgument424",u64 next)::("$callArgument423",u64 cursor)::("$callArgument422",u32 kind)::
      ("s@1319.seen",u64 (current.seen+1))::setup
  have columnRun := column_exec cursor current.base tailEnv ordered bound
  have setupRun := setup_exec current.seen kind cursor next current.base env1
  have prefixRun : Symbolic.exec LaserFragment.fn_934.locals keep Symbolic.noLengths setup
      (.seq emitSetup columnArithmetic) = .ok (columnEnv cursor current.base tailEnv,none) := by
    apply Symbolic.pure_seq setupRun
    exact columnRun
  obtain ⟨t,path3,tLive,frame3,effect3,agree3,todo3⟩ :=
    spine_path a initial start finish emission_spine t2 rest setup (columnEnv cursor current.base tailEnv)
      live2 (agrees_of_inputs setupInputs) todo2 prefixRun
  have effect2' : LocalEffect c.frame keep t1.state t2.state := by simpa only [frame1] using effect2
  have effect3' : LocalEffect c.frame keep t2.state t.state := by simpa only [frame2,frame1] using effect3
  refine ⟨t,path1.trans (path2.trans path3),tLive,frame3.trans (frame2.trans frame1),
    effect1.trans (effect2'.trans effect3'),?_,todo3⟩
  apply inputs_of_agrees agree3
  intro nv hm
  simp [preEmit,classified,LexState.values,extras,args,List.append_assoc] at hm
  rcases hm with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;>
    simp [columnEnv,columnInput,tailEnv,setup,setupInput,env1,classified,s,LexState.values,extras,Symbolic.read_cons]

#print axioms prepare
end Validator.Showcase.FragmentV1.Lexer.ScanSplit.Commit
