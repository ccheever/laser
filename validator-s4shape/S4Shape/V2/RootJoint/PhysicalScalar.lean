import S4Shape.V2.RootJoint.PhysicalSearch

-- @ref LLP 0002.003#118-s4-the-route — small exact literal scalar groups around the physical-line loops.
namespace S4Shape.V2.RootJoint.Physical
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def lineCode : Stmt :=
Stmt.seq
  (Stmt.seq
    (Stmt.skip)
    (Stmt.seq
      (Stmt.skip)
      (Stmt.guard
        (Expr.safe
          (BinOp.add)
          (Signedness.unsigned)
          (Expr.local "s@5117.line")
          (Expr.lit
            (Value.bits (Width.w32) 0x00000001#32))
          0
          4294967295)
        { file := "lexer.lsr", line := 205, column := 5, inlineFrames := [] }
        "E_OVERFLOW")))
  (Stmt.seq
    (Stmt.assign
      "s@5117.line"
      (Expr.binary
        (BinOp.add)
        (Signedness.unsigned)
        (Expr.local "s@5117.line")
        (Expr.lit
          (Value.bits (Width.w32) 0x00000001#32))))
    (Stmt.seq
      (Stmt.skip)
      (Stmt.assign
        "physical_end@5453"
        (Expr.local "s@5117.base"))))

theorem lineCode_shape : lineInit = lineCode := rfl

def nextCode : Stmt :=
Stmt.seq
  (Stmt.seq
    (Stmt.ite
      (Stmt.seq
        (Stmt.skip)
        (Stmt.skip))
      (Expr.binary
        (BinOp.lt)
        (Signedness.unsigned)
        (Expr.local "physical_end@5453")
        (Expr.local "n@4773"))
      (Stmt.seq
        (Stmt.seq
          (Stmt.skip)
          (Stmt.skip))
        (Stmt.seq
          (Stmt.guard
            (Expr.safe
              (BinOp.add)
              (Signedness.unsigned)
              (Expr.local "physical_end@5453")
              (Expr.lit
                (Value.bits
                  (Width.w64)
                  0x0000000000000001#64))
              0
              9007199254740991)
            { file := "lexer.lsr", line := 211, column := 7, inlineFrames := [] }
            "E_OVERFLOW")
          (Stmt.assign
            "$ifResult61"
            (Expr.binary
              (BinOp.add)
              (Signedness.unsigned)
              (Expr.local "physical_end@5453")
              (Expr.lit
                (Value.bits
                  (Width.w64)
                  0x0000000000000001#64))))))
      (Stmt.assign "$ifResult61" (Expr.local "n@4773")))
    (Stmt.skip))
  (Stmt.seq
    (Stmt.assign "next@5638" (Expr.local "$ifResult61"))
    (Stmt.seq
      (Stmt.skip)
      (Stmt.skip)))

theorem nextCode_shape : Stmt.seq nextSetup callSetup = nextCode := rfl

def positionCode : Stmt :=
Stmt.seq
  (Stmt.seq
    (Stmt.skip)
    (Stmt.assign "end@5725" (Expr.local "$callResult69")))
  (Stmt.seq
    (Stmt.skip)
    (Stmt.seq
      (Stmt.assign "pos@5780" (Expr.local "s@5117.base"))
      (Stmt.skip)))

theorem positionCode_shape : Stmt.seq endSetup posSetup = positionCode := rfl

def tabCode : Stmt :=
Stmt.assign
  "tab@5805"
  (Expr.lit (Value.bool false))

theorem tabCode_shape : tabSetup = tabCode := rfl

def indentCode : Stmt :=
Stmt.seq
  (Stmt.seq
    (Stmt.skip)
    (Stmt.skip))
  (Stmt.seq
    (Stmt.guard
      (Expr.safe
        (BinOp.sub)
        (Signedness.unsigned)
        (Expr.local "pos@5780")
        (Expr.local "s@5117.base")
        0
        9007199254740991)
      { file := "lexer.lsr", line := 228, column := 18, inlineFrames := [] }
      "E_OVERFLOW")
    (Stmt.skip))

theorem indentCode_shape : indentSetup = indentCode := rfl

theorem declLine : shapeRoot.locals.find? (fun d => decide (d.name = "s@5117.line")) =
    some ⟨"s@5117.line",.int .w32 .unsigned .machine,"s@5117"⟩ := rfl
theorem declNext : shapeRoot.locals.find? (fun d => decide (d.name = "next@5638")) =
    some ⟨"next@5638",.int .w64 .unsigned .size,"next@5638"⟩ := rfl
theorem declNextResult : shapeRoot.locals.find? (fun d => decide (d.name = "$ifResult61")) =
    some ⟨"$ifResult61",.int .w64 .unsigned .size,"$ifResult61"⟩ := rfl
theorem declEnd : shapeRoot.locals.find? (fun d => decide (d.name = "end@5725")) =
    some ⟨"end@5725",.int .w64 .unsigned .size,"end@5725"⟩ := rfl
theorem declPos : shapeRoot.locals.find? (fun d => decide (d.name = "pos@5780")) =
    some ⟨"pos@5780",.int .w64 .unsigned .size,"pos@5780"⟩ := rfl
theorem declTab : shapeRoot.locals.find? (fun d => decide (d.name = "tab@5805")) =
    some ⟨"tab@5805",.bool,"tab@5805"⟩ := rfl

theorem declCursorBEq : shapeRoot.locals.find? (fun d => d.name == "physical_end@5453") =
    some ⟨"physical_end@5453",.int .w64 .unsigned .size,"physical_end@5453"⟩ := rfl

theorem line_exec (lengths : Name → EvalM Value) (known : Symbolic.Env) (line base : Nat)
    (bound : line+1 ≤ 4294967295)
    (rl : Symbolic.read known "s@5117.line" = .ok (u32 line))
    (rb : Symbolic.read known "s@5117.base" = .ok (u64 base)) :
    Symbolic.exec shapeRoot.locals RootPhysical.rootParams lengths known lineInit =
      .ok ([("physical_end@5453",u64 base),("s@5117.line",u32 (line+1))] ++ known,none) := by
  have safe := Hoare.safe_u32_add line 1 bound
  have sum : evalBinary .add .unsigned (u32 line) (u32 1) = .ok (u32 (line+1)) := by
    simp only [u32]
    rw [unsigned_add]
    exact congrArg Except.ok (congrArg (Value.bits .w32) (BitVec.ofNat_add line 1).symm)
  simp only [u32] at safe sum
  simp [lineCode_shape,lineCode,Symbolic.exec,Symbolic.eval,Symbolic.read_cons,rl,rb,
    safe,sum,declLine,declCursor,RootPhysical.rootParams,u32,u64,Ty.accepts,Value.asBool,BEq.beq,
    instBEqWidth.beq,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem next_exec (a : EntryInput) (known : Symbolic.Env) (i : Nat) (cap : a.n ≤ 16777214) (bound : i ≤ a.n)
    (ri : Symbolic.read known "physical_end@5453" = .ok (u64 i))
    (rn : Symbolic.read known "n@4773" = .ok (u64 a.n)) :
    Symbolic.exec shapeRoot.locals RootPhysical.rootParams (Scan.sourceLengths a) known (.seq nextSetup callSetup) =
      .ok ([("next@5638",u64 (RootPhysical.nextValue a i)),("$ifResult61",u64 (RootPhysical.nextValue a i))] ++ known,none) := by
  rw [nextCode_shape]
  by_cases inside : i < a.n
  · have safe := safe_size_add i 1 (show i+1 ≤ 9007199254740991 by omega)
    have sum := RootPhysical.size_add_one i
    simp only [u64] at safe sum
    simp (disch := omega) [nextCode_shape,nextCode,Symbolic.exec,Symbolic.eval,Symbolic.read_cons,ri,rn,
      safe,sum,declNext,declNextResult,RootPhysical.rootParams,RootPhysical.nextValue,inside,
      u64,Ty.accepts,Value.asBool,unsigned_lt,Width.bits,Nat.mod_eq_of_lt,BEq.beq,
      instBEqWidth.beq,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]
  · simp (disch := omega) [nextCode_shape,nextCode,Symbolic.exec,Symbolic.eval,Symbolic.read_cons,ri,rn,
      declNext,declNextResult,RootPhysical.rootParams,RootPhysical.nextValue,inside,
      u64,Ty.accepts,Value.asBool,unsigned_lt,Width.bits,Nat.mod_eq_of_lt,BEq.beq,
      instBEqWidth.beq,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem next_setup_code : nextSetup = RootSplit.left nextCode := rfl
theorem call_setup_code : callSetup = RootSplit.right nextCode := rfl

theorem next_result_exec (a : EntryInput) (known : Symbolic.Env) (i : Nat) (cap : a.n ≤ 16777214) (bound : i ≤ a.n)
    (ri : Symbolic.read known "physical_end@5453" = .ok (u64 i))
    (rn : Symbolic.read known "n@4773" = .ok (u64 a.n)) :
    Symbolic.exec shapeRoot.locals RootPhysical.rootParams (Scan.sourceLengths a) known nextSetup =
      .ok ([("$ifResult61",u64 (RootPhysical.nextValue a i))] ++ known,none) := by
  rw [next_setup_code]
  by_cases inside : i < a.n
  · have safe := safe_size_add i 1 (show i+1 ≤ 9007199254740991 by omega)
    have sum := RootPhysical.size_add_one i
    simp only [u64] at safe sum
    simp (disch := omega) [RootSplit.left,nextCode,Symbolic.exec,Symbolic.eval,Symbolic.read_cons,ri,rn,
      safe,sum,declNext,declNextResult,RootPhysical.rootParams,RootPhysical.nextValue,inside,
      u64,Ty.accepts,Value.asBool,unsigned_lt,Width.bits,Nat.mod_eq_of_lt,BEq.beq,
      instBEqWidth.beq,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]
  · simp (disch := omega) [RootSplit.left,nextCode,Symbolic.exec,Symbolic.eval,Symbolic.read_cons,ri,rn,
      declNext,declNextResult,RootPhysical.rootParams,RootPhysical.nextValue,inside,
      u64,Ty.accepts,Value.asBool,unsigned_lt,Width.bits,Nat.mod_eq_of_lt,BEq.beq,
      instBEqWidth.beq,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem call_setup_exec (lengths : Name → EvalM Value) (known : Symbolic.Env) (next : Nat)
    (rn : Symbolic.read known "$ifResult61" = .ok (u64 next)) :
    Symbolic.exec shapeRoot.locals RootPhysical.rootParams lengths known callSetup =
      .ok (("next@5638",u64 next)::known,none) := by
  rw [call_setup_code]
  simp [RootSplit.right,nextCode,Symbolic.exec,Symbolic.eval,Symbolic.read_cons,rn,declNext,
    RootPhysical.rootParams,Ty.accepts,u64,BEq.beq,instBEqWidth.beq,
    Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem position_exec (lengths : Name → EvalM Value) (known : Symbolic.Env) (base finish : Nat)
    (rb : Symbolic.read known "s@5117.base" = .ok (u64 base))
    (rf : Symbolic.read known "$callResult69" = .ok (u64 finish)) :
    Symbolic.exec shapeRoot.locals RootPhysical.rootParams lengths known (.seq endSetup posSetup) =
      .ok ([("pos@5780",u64 base),("end@5725",u64 finish)] ++ known,none) := by
  rw [positionCode_shape]
  simp [positionCode,Symbolic.exec,Symbolic.eval,Symbolic.read_cons,rb,rf,
    declPos,declEnd,RootPhysical.rootParams,u64,Ty.accepts,BEq.beq,instBEqWidth.beq,
    Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem tab_exec (lengths : Name → EvalM Value) (known : Symbolic.Env) :
    Symbolic.exec shapeRoot.locals RootPhysical.rootParams lengths known tabSetup =
      .ok (("tab@5805",.bool false)::known,none) := by
  rw [tabCode_shape]
  simp [tabCode,Symbolic.exec,Symbolic.eval,Symbolic.read_cons,
    declTab,RootPhysical.rootParams,Ty.accepts,BEq.beq,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem indent_exec (lengths : Name → EvalM Value) (known : Symbolic.Env) (base pos : Nat)
    (ordered : base ≤ pos) (bound : pos ≤ 9007199254740991)
    (rb : Symbolic.read known "s@5117.base" = .ok (u64 base))
    (rp : Symbolic.read known "pos@5780" = .ok (u64 pos)) :
    Symbolic.exec shapeRoot.locals RootPhysical.rootParams lengths known indentSetup = .ok (known,none) := by
  rw [indentCode_shape]
  have safe := safe_size_sub pos base ordered bound
  simp [indentCode,Symbolic.exec,Symbolic.eval,Symbolic.read_cons,rb,rp,safe,
    u64,Value.asBool,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

end S4Shape.V2.RootJoint.Physical
