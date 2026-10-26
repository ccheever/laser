import S4Shape.V2.ScanValues.CommitCode

-- @ref LLP 0002.003#118-s4-the-route — replay the complete shared scalar continuation before the refined emit call.
namespace S4Shape.V2.ScanValues.Commit
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open Hoare.CoreRules.Symbolic
open ScanProgress (Path)
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

/-- Actual target prefix through first/second/seen and both column guards.
It stops at the real emit statement with the cursor and caller aliases intact. -/
theorem prepare (a : EntryInput) (c : Config) (initial current : LexState)
    (cursor next finish kind depth : Nat) (rest : List Task)
    (live : LiveFrame shapeScan c)
    (inputs : Inputs c (({current with depth := depth} : LexState).values "s@1319" ++
      ScanSplit.Commit.extras next cursor finish kind (cursor-initial.base+1)))
    (seenBound : current.seen < 2^64) (seenSize : current.seen+1 ≤ 9007199254740991)
    (ordered : current.base ≤ cursor) (bound : cursor ≤ 16777214)
    (todo : c.todo = tasks rest) :
    ∃ t, Path shapeProgram a c t ∧ LiveFrame shapeScan t ∧ t.frame = c.frame ∧
      LocalEffect c.frame commitKeep c.state t.state ∧
      Inputs t ((ScanSplit.Commit.preEmit current kind depth).values "s@1319" ++
        ScanSplit.Commit.extras next cursor finish kind (cursor-initial.base+1)) ∧
      t.todo = .stmt emitStatement :: rest := by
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
    (p := shapeProgram) (a := a) live (agrees_of_inputs classInputs) todo
    (classification_exec s.seen kind env seenBound)
  let env1 := classEnv s.seen kind env
  have readSeen : Symbolic.read env1 "s@1319.seen" = .ok (u64 current.seen) := by
    by_cases zero : current.seen = 0 <;> by_cases one : current.seen = 1 <;>
      simp [env1,classEnv,classInput,env,s,LexState.values,read_cons,zero,one]
  obtain ⟨t2,path2,live2,frame2,effect2,agree2,todo2⟩ := Lockstep.scalar_path
    (p := shapeProgram) (a := a) live1 agree1 todo1 (increment_exec env1 current.seen readSeen seenSize)
  let finalEnv := ("s@1319.seen",u64 (current.seen+1))::env1
  have readBegin : Symbolic.read finalEnv "begin@1610" = .ok (u64 cursor) := by
    by_cases zero : current.seen = 0 <;> by_cases one : current.seen = 1 <;>
      simp [finalEnv,env1,classEnv,classInput,env,s,LexState.values,ScanSplit.Commit.extras,
        read_cons,zero,one]
  have readBase : Symbolic.read finalEnv "s@1319.base" = .ok (u64 current.base) := by
    by_cases zero : current.seen = 0 <;> by_cases one : current.seen = 1 <;>
      simp [finalEnv,env1,classEnv,classInput,env,s,LexState.values,read_cons,zero,one]
  have prefixRun : Symbolic.exec shapeScan.locals commitKeep noLengths env1
      (.seq seenSetup columnArithmetic) = .ok (finalEnv,none) :=
    Symbolic.pure_seq (seen_setup_exec env1 current.seen readSeen)
      (column_exec finalEnv cursor current.base readBegin readBase ordered bound)
  obtain ⟨t,path3,liveT,frame3,effect3,agree3,todo3⟩ := Lockstep.spine_path
    (p := shapeProgram) (a := a) emission_spine t2 rest env1 finalEnv live2 agree2 todo2 prefixRun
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

/-- Local paired replay of the shared continuation. Token classifiers can stop
at the two actual commit stacks rather than duplicate the scalar suffix proof. -/
theorem prepare_pair (af av : EntryInput) (c d : Config) (initial current : LexState)
    (start cursor next finish kind depth : Nat) (restF restV : List Task)
    (liveF : LiveFrame LaserFragment.fn_934 c) (liveV : LiveFrame shapeScan d)
    (inputsF : Inputs c (({current with depth := depth} : LexState).values "s@1319" ++
      ScanSplit.Commit.extras next cursor finish kind (cursor-initial.base+1)))
    (inputsV : Inputs d (({current with depth := depth} : LexState).values "s@1319" ++
      ScanSplit.Commit.extras next cursor finish kind (cursor-initial.base+1)))
    (seenBound : current.seen < 2^64) (seenSize : current.seen+1 ≤ 9007199254740991)
    (ordered : current.base ≤ cursor) (bound : cursor ≤ 16777214)
    (todoF : c.todo = ScanSplit.commitTasks restF) (todoV : d.todo = tasks restV) :
    ∃ t u, ScanSplit.Path af initial start finish c t ∧ Path shapeProgram av d u ∧
      Inputs t ((ScanSplit.Commit.preEmit current kind depth).values "s@1319" ++
        ScanSplit.Commit.extras next cursor finish kind (cursor-initial.base+1) ++
        ScanSplit.Commit.args kind cursor next current.base) ∧
      Inputs u ((ScanSplit.Commit.preEmit current kind depth).values "s@1319" ++
        ScanSplit.Commit.extras next cursor finish kind (cursor-initial.base+1)) ∧
      t.todo = .stmt Scan.emissionStatement :: restF ∧ u.todo = .stmt emitStatement :: restV := by
  obtain ⟨t,pathF,_,_,_,inputsT,todoT⟩ := ScanSplit.Commit.prepare af c initial current
    start finish cursor next kind depth restF liveF inputsF seenBound seenSize ordered bound todoF
  obtain ⟨u,pathV,_,_,_,inputsU,todoU⟩ := prepare av d initial current cursor next finish kind depth restV
    liveV inputsV seenBound seenSize ordered bound todoV
  exact ⟨t,u,pathF,pathV,inputsT,inputsU,todoT,todoU⟩

#print axioms prepare
#print axioms prepare_pair
end S4Shape.V2.ScanValues.Commit

namespace S4Shape.V2.ScanValues.Commit
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

/-- Scalar snapshots supplied to the frozen emit call. The remaining buffer
and inout arguments are preserved by the concrete emit_shape certificate. -/
def scalarArgs : Stmt → List Expr
  | .call _ _ args _ => args.filterMap fun arg => match arg with
      | .value e => some e | _ => none
  | _ => []

theorem frozen_emit_scalar_args : scalarArgs Scan.emissionStatement =
    [.local "$callArgument422",.local "$callArgument423",.local "$callArgument424",.local "$callArgument429"] := rfl

theorem literal_emit_scalar_args : scalarArgs emitStatement = emitArgs := rfl

/-- The literals pass identical scalar snapshots to emit, even though V2 no
longer has the frozen argument temporaries. This is actual evalList, not a
constructor comparison or an assumption about callee results. -/
theorem prepared_arguments_equal (c d : Config) (current : LexState)
    (cursor next finish kind depth bad : Nat)
    (inputsF : Inputs c (ScanSplit.Commit.args kind cursor next current.base))
    (inputsV : Inputs d ((ScanSplit.Commit.preEmit current kind depth).values "s@1319" ++
      ScanSplit.Commit.extras next cursor finish kind bad))
    (ordered : current.base ≤ cursor) (bound : cursor ≤ 16777214) :
    evalList c.frame c.state (scalarArgs Scan.emissionStatement) =
      evalList d.frame d.state (scalarArgs emitStatement) := by
  have frozen (nv : Name × Value) (member : nv ∈ ScanSplit.Commit.args kind cursor next current.base) := inputsF nv member
  have kindV := inputsV ("kind@1773",u32 kind) (by simp [ScanSplit.Commit.extras])
  have cursorV := inputsV ("begin@1610",u64 cursor) (by simp [ScanSplit.Commit.extras])
  have nextV := inputsV ("i@1393",u64 next) (by simp [ScanSplit.Commit.extras])
  have baseV := inputsV ("s@1319.base",u64 current.base)
    (by simp [ScanSplit.Commit.preEmit,ScanSplit.Commit.classified,LexState.values])
  have col : eval d.frame d.state Column.value = .ok (u64 (cursor-current.base+1)) := by
    simp [Column.value,Column.difference,eval,cursorV,baseV,u64,unsigned_sub,unsigned_add,Width.bits,
      ofNat64_sub cursor current.base (by omega) ordered,←BitVec.ofNat_add,
      Bind.bind,Except.bind,Pure.pure,Except.pure]
  rw [frozen_emit_scalar_args,literal_emit_scalar_args]
  simp [emitArgs,evalList,eval,kindV,cursorV,nextV,col,
    frozen ("$callArgument422",u32 kind) (by simp [ScanSplit.Commit.args]),
    frozen ("$callArgument423",u64 cursor) (by simp [ScanSplit.Commit.args]),
    frozen ("$callArgument424",u64 next) (by simp [ScanSplit.Commit.args]),
    frozen ("$callArgument429",u64 (cursor-current.base+1)) (by simp [ScanSplit.Commit.args]),
    Bind.bind,Except.bind,Pure.pure,Except.pure]

#print axioms prepared_arguments_equal
end S4Shape.V2.ScanValues.Commit
