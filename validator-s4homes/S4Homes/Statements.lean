import S4Homes.Symbolic

/-!
[inferred] Structured control and calls retain source task boundaries as metadata.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — static call frames and address-holding inouts.
-/
namespace Validator.Lower.FragmentV1.S4Homes
open Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc

structure Exits where
  returned : String
  broken : String
  continued : String

def addNode (ctx : Context) (path : List Nat) (source : ControlPoint)
    (startLabel endLabel : String) (exits : Exits) : Build Unit :=
  modify fun s => { s with
    nodes := ⟨ctx.fn.name, path, source, startLabel, endLabel,
      exits.returned, exits.broken, exits.continued⟩ :: s.nodes }

def fieldLayout (ctx : Context) (buffer field : Name) : LowerM (Layout × Field) := do
  let b ← fromIR (ctx.types.buffer buffer)
  let layout ← fromIR (ctx.program.layout b.layout)
  let fld ← requireSome (layout.fields.find? (·.name == field)) ("unknown field: " ++ field)
  return (layout, fld)

/-- x0 is an index on entry, the byte address on exit. x1 and x2 are scratch. -/
def fieldAddress (ctx : Context) (buffer : Name) (layout : Layout) (field : Field) : Build Unit := do
  constant 1 (BitVec.ofNat 64 layout.stride)
  ins (.multiply .x64 false 0 0 1 31)
  bufferPart ctx buffer false 1
  addReg 0 1 0
  if field.offset != 0 then
    constant 2 (BitVec.ofNat 64 field.offset)
    addReg 0 0 2

def prepareArgument (ctx : Context) (callee : FunctionFrame) (param : Param) (arg : CallArg) : Build Unit := do
  match param, arg with
  | .value name, .value expr =>
    expression ctx 0 expr
    slot false 0 callee (← home callee name).offset
  | .inout names, .inout actuals =>
    if names.length != actuals.length then throw (.invalidProgram "inout arity")
    for (name, actual) in names.zip actuals do
      let source ← contextHome ctx actual
      if source.register.isSome then throw (.allocation "address-taken local allocated a register")
      homePointer ctx.frame source 0
      slot false 0 callee (← home callee name).offset
  | .buffer spec, .buffer actual =>
    let target ← descriptor callee spec.name
    bufferPart ctx actual false 0
    slot false 0 callee target.baseOffset
    bufferPart ctx actual true 0
    slot false 0 callee target.lengthOffset
  | _, _ => throw (.invalidProgram "call argument mode")

def call (ctx : Context) (path : List Nat) (continuation : ControlPoint)
    (dst : List Name) (name : Name) (args : List CallArg) : Build Unit := do
  let calleeFn ← fromIR (ctx.program.function name)
  let callee ← requireSome (ctx.allocation.frames.find? (·.function == name)) ("missing callee: " ++ name)
  if calleeFn.params.length != args.length || dst.length != callee.results.length then
    throw (.invalidProgram "call arity")
  spill ctx.frame false
  for (param, arg) in calleeFn.params.zip args do prepareArgument ctx callee param arg
  emit (.branch true (functionLabel name))
  let returnSite ← freshLabel
  mark returnSite
  modify fun s => { s with calls := ⟨ctx.fn.name, name, path, returnSite, continuation⟩ :: s.calls }
  spill ctx.frame true
  for (name, offset) in dst.zip callee.results do
    slot true 0 callee offset
    writeHome ctx.options ctx.frame (← contextHome ctx name) 0

/-- Administrative, guard and annotation transitions have zero-word boundaries. -/
def statement (ctx : Context) (path : List Nat) (exits : Exits)
    (continuation : ControlPoint) (stmt : Stmt) : Build Unit := do
  let start ← freshLabel
  let finish ← freshLabel
  mark start
  addNode ctx path (.statement stmt) start finish exits
  match stmt with
  | .skip | .guard .. | .fact .. | .invariant .. | .checkAccess .. => pure ()
  | .assign dst expr =>
    expression ctx 0 expr
    writeHome ctx.options ctx.frame (← contextHome ctx dst) 0
  | .seq first second =>
    statement ctx (path ++ [0]) exits (.statement second) first
    statement ctx (path ++ [1]) exits continuation second
  | .load dst buffer index field _ =>
    expression ctx 0 index
    let (layout, fld) ← fieldLayout ctx buffer field
    fieldAddress ctx buffer layout fld
    memoryAt true (← sizeOf fld.ty) 0 0 0
    if fld.ty == .bool then compare 0 31; setCondition 0 1
    writeHome ctx.options ctx.frame (← contextHome ctx dst) 0
  | .store buffer index field value _ =>
    expression ctx 0 index
    let (layout, fld) ← fieldLayout ctx buffer field
    fieldAddress ctx buffer layout fld
    slot false 0 ctx.frame (ctx.frame.temporaries[0]!)
    expression ctx 1 value
    slot true 1 ctx.frame (ctx.frame.temporaries[0]!)
    memoryAt false (← sizeOf fld.ty) 0 1 0
  | .ite prep condition yes no =>
    let branchLabel ← freshLabel
    let noLabel ← freshLabel
    let joinLabel ← freshLabel
    statement ctx (path ++ [0]) exits (.branch condition yes no) prep
    mark branchLabel
    addNode ctx (path ++ [1]) (.branch condition yes no) branchLabel noLabel exits
    expression ctx 0 condition
    emit (.compareBranch .x64 false 0 noLabel)
    statement ctx (path ++ [2]) exits continuation yes
    emit (.branch false joinLabel)
    mark noLabel
    statement ctx (path ++ [3]) exits continuation no
    mark joinLabel
  | .while prep condition annotation body =>
    let headLabel ← freshLabel
    let testLabel ← freshLabel
    let nextLabel ← freshLabel
    let breakLabel ← freshLabel
    let bodyLabel ← freshLabel
    let innerExits := { exits with broken := breakLabel, continued := headLabel }
    mark headLabel
    addNode ctx (path ++ [0]) (.loopHead prep condition annotation body) headLabel testLabel exits
    statement ctx (path ++ [1]) innerExits (.loopTest prep condition annotation body) prep
    mark testLabel
    addNode ctx (path ++ [2]) (.loopTest prep condition annotation body) testLabel bodyLabel innerExits
    expression ctx 0 condition
    emit (.compareBranch .x64 false 0 breakLabel)
    mark bodyLabel
    statement ctx (path ++ [3]) innerExits (.loopNext prep condition annotation body) body
    mark nextLabel
    addNode ctx (path ++ [4]) (.loopNext prep condition annotation body) nextLabel breakLabel innerExits
    emit (.branch false headLabel)
    mark breakLabel
    addNode ctx (path ++ [5]) (.loopBreak annotation) breakLabel breakLabel exits
  | .call dst fn args _ => call ctx path continuation dst fn args
  | .ret values =>
    if values.length != ctx.frame.results.length then throw (.invalidProgram "return arity")
    for (value, offset) in values.zip ctx.frame.results do
      expression ctx 0 value
      slot false 0 ctx.frame offset
    emit (.branch false exits.returned)
  | .breakLoop => emit (.branch false exits.broken)
  | .continueLoop => emit (.branch false exits.continued)
  | .loadLane .. | .storeLane .. => throw (.unsupported "executable lane memory")
  mark finish
termination_by structural stmt

/-- Ingress captures every argument before the first use of expression scratch. -/
def ingress (ctx : Context) : Build Unit := do
  let e := ctx.program.entry
  let source ← descriptor ctx.frame e.source
  let tokens ← descriptor ctx.frame e.tokens
  let refusals ← descriptor ctx.frame e.refusals
  let levels ← descriptor ctx.frame e.levels
  let saved ← descriptor ctx.frame e.saved
  slot false 0 ctx.frame source.baseOffset
  slot false 1 ctx.frame (← home ctx.frame e.logicalLength).offset
  slot false 2 ctx.frame tokens.baseOffset
  slot false 3 ctx.frame (← home ctx.frame e.tokenCapacity).offset
  slot false 4 ctx.frame refusals.baseOffset
  slot false 5 ctx.frame levels.baseOffset
  slot false 6 ctx.frame (ctx.frame.temporaries[63]!)
  slot false 30 ctx.frame ctx.frame.savedLink
  for j in [:10] do memoryAt false .x (BitVec.ofNat 5 (19+j)) 6 (8*j)
  slot true 0 ctx.frame (← home ctx.frame e.logicalLength).offset
  constant 1 (BitVec.ofNat 64 e.paddingBytes)
  addReg 0 0 1
  slot false 0 ctx.frame source.lengthOffset
  slot true 0 ctx.frame (← home ctx.frame e.tokenCapacity).offset
  slot false 0 ctx.frame tokens.lengthOffset
  constant 0 20
  slot false 0 ctx.frame refusals.lengthOffset
  constant 0 (BitVec.ofNat 64 e.levelCount)
  slot false 0 ctx.frame levels.lengthOffset
  slot false 0 ctx.frame saved.lengthOffset
  slot true 0 ctx.frame levels.baseOffset
  constant 1 (BitVec.ofNat 64 (e.levelCount * e.levelStride))
  addReg 0 0 1
  slot false 0 ctx.frame saved.baseOffset

/-- LR is saved once on entry and is never overwritten at nested call sites. -/
def lowerFunction (options : LoweringOptions) (p : Program) (allocation : AllocationCandidate) (fn : Function) :
    Build Unit := do
  let frame ← requireSome (allocation.frames.find? (·.function == fn.name)) ("missing frame: " ++ fn.name)
  let types ← fromIR (staticFrame p fn)
  let locations := frame.homes.foldl (fun map h => map.insert h.name h)
    ({} : Std.TreeMap Name Home Ord.compare)
  let ctx := Context.mk options p allocation fn frame types locations
  mark (functionLabel fn.name)
  if fn.name == p.entry.function then ingress ctx
  else slot false 30 frame frame.savedLink
  -- @ref LLP 0002.003#115-for-ccheever — undefined cells have no backing-byte obligation.
  if !options.definedOnly then
    constant 0 0
    for h in frame.homes do
      let parameter := fn.params.any fun param => match param with
        | .value name => name == h.name
        | .inout names => names.contains h.name
        | .buffer _ => false
      if !parameter then slot false 0 frame h.offset
  -- Only parameter registers are initialized; other IR locals remain undefined.
  for param in fn.params do
    if let .value name := param then
      let h ← home frame name
      if let some reg := h.register then
        memoryAt true (← if options.wideHomes then pure .x else sizeOf h.ty) (homeRegister reg) 6 (frame.offset + h.offset)
  let exits := Exits.mk (returnLabel fn.name) (returnLabel fn.name) (returnLabel fn.name)
  statement ctx [] exits .endFunction fn.body
  mark (returnLabel fn.name)
  addNode ctx [] .endFunction (returnLabel fn.name) (returnLabel fn.name) exits
  if fn.name == p.entry.function then
    if frame.results.length > 3 then throw (.unsupported "entry has more than three results")
    for (offset, j) in frame.results.zipIdx do slot true (BitVec.ofNat 5 j) frame offset
    for j in [:10] do memoryAt true .x (BitVec.ofNat 5 (19+j)) 6 (8*j)
  slot true 30 frame frame.savedLink
  ins (.branchReg 30 true)

def lowerFunctionState (options : LoweringOptions) (p : Program) (allocation : AllocationCandidate) (fn : Function)
    (fresh : Nat) : LowerM BuildState := do
  let (_, state) ← (lowerFunction options p allocation fn).run { fresh }
  return state

def appendFunction (head tail : BuildState) : BuildState := {
  items := head.items.reverse ++ tail.items,
  nodes := head.nodes.reverse ++ tail.nodes,
  calls := head.calls.reverse ++ tail.calls,
  fresh := tail.fresh }

def lowerFunctions (options : LoweringOptions) (p : Program) (allocation : AllocationCandidate) :
    List Function → Nat → LowerM BuildState
  | [], fresh => .ok { fresh }
  | fn :: rest, fresh => do
    let head ← lowerFunctionState options p allocation fn fresh
    let tail ← lowerFunctions options p allocation rest head.fresh
    return appendFunction head tail

/-- Entry is emitted first; frame allocation retains the original function order. -/
def lowerProgram (options : LoweringOptions) (p : Program) (allocation : AllocationCandidate) : LowerM BuildState := do
  let root ← fromIR (p.function p.entry.function)
  lowerFunctions options p allocation
    (root :: p.functions.filter (fun fn => fn.name != p.entry.function)) 0

-- @ref LLP 0002.003#118-s4-the-route — isolate recipe selection from incumbent syntax proofs.
def recipePrepareArgument (ctx : Context) (callee : FunctionFrame) (param : Param) (arg : CallArg) : Build Unit := do
  match param, arg with
  | .value name, .value expr =>
    recipeExpression ctx 0 expr
    slot false 0 callee (← home callee name).offset
  | .inout names, .inout actuals =>
    if names.length != actuals.length then throw (.invalidProgram "inout arity")
    for (name, actual) in names.zip actuals do
      let source ← contextHome ctx actual
      if source.register.isSome then throw (.allocation "address-taken local allocated a register")
      homePointer ctx.frame source 0
      slot false 0 callee (← home callee name).offset
  | .buffer spec, .buffer actual =>
    let target ← descriptor callee spec.name
    bufferPart ctx actual false 0
    slot false 0 callee target.baseOffset
    bufferPart ctx actual true 0
    slot false 0 callee target.lengthOffset
  | _, _ => throw (.invalidProgram "call argument mode")

def recipeCall (ctx : Context) (path : List Nat) (continuation : ControlPoint)
    (dst : List Name) (name : Name) (args : List CallArg) : Build Unit := do
  let calleeFn ← fromIR (ctx.program.function name)
  let callee ← requireSome (ctx.allocation.frames.find? (·.function == name)) ("missing callee: " ++ name)
  if calleeFn.params.length != args.length || dst.length != callee.results.length then
    throw (.invalidProgram "call arity")
  spill ctx.frame false
  for (param, arg) in calleeFn.params.zip args do recipePrepareArgument ctx callee param arg
  emit (.branch true (functionLabel name))
  let returnSite ← freshLabel
  mark returnSite
  modify fun s => { s with calls := ⟨ctx.fn.name, name, path, returnSite, continuation⟩ :: s.calls }
  spill ctx.frame true
  for (name, offset) in dst.zip callee.results do
    slot true 0 callee offset
    writeHome ctx.options ctx.frame (← contextHome ctx name) 0

/-- Administrative, guard and annotation transitions have zero-word boundaries. -/
def recipeStatement (ctx : Context) (path : List Nat) (exits : Exits)
    (continuation : ControlPoint) (stmt : Stmt) : Build Unit := do
  let start ← freshLabel
  let finish ← freshLabel
  mark start
  addNode ctx path (.statement stmt) start finish exits
  match stmt with
  | .skip | .guard .. | .fact .. | .invariant .. | .checkAccess .. => pure ()
  | .assign dst expr =>
    recipeExpression ctx 0 expr
    writeHome ctx.options ctx.frame (← contextHome ctx dst) 0
  | .seq first second =>
    recipeStatement ctx (path ++ [0]) exits (.statement second) first
    recipeStatement ctx (path ++ [1]) exits continuation second
  | .load dst buffer index field _ =>
    recipeExpression ctx 0 index
    let (layout, fld) ← fieldLayout ctx buffer field
    fieldAddress ctx buffer layout fld
    memoryAt true (← sizeOf fld.ty) 0 0 0
    if fld.ty == .bool then compare 0 31; setCondition 0 1
    writeHome ctx.options ctx.frame (← contextHome ctx dst) 0
  | .store buffer index field value _ =>
    recipeExpression ctx 0 index
    let (layout, fld) ← fieldLayout ctx buffer field
    fieldAddress ctx buffer layout fld
    slot false 0 ctx.frame (ctx.frame.temporaries[0]!)
    recipeExpression ctx 1 value
    slot true 1 ctx.frame (ctx.frame.temporaries[0]!)
    memoryAt false (← sizeOf fld.ty) 0 1 0
  | .ite prep condition yes no =>
    let branchLabel ← freshLabel
    let noLabel ← freshLabel
    let joinLabel ← freshLabel
    recipeStatement ctx (path ++ [0]) exits (.branch condition yes no) prep
    mark branchLabel
    addNode ctx (path ++ [1]) (.branch condition yes no) branchLabel noLabel exits
    recipeExpression ctx 0 condition
    emit (.compareBranch .x64 false 0 noLabel)
    recipeStatement ctx (path ++ [2]) exits continuation yes
    emit (.branch false joinLabel)
    mark noLabel
    recipeStatement ctx (path ++ [3]) exits continuation no
    mark joinLabel
  | .while prep condition annotation body =>
    let headLabel ← freshLabel
    let testLabel ← freshLabel
    let nextLabel ← freshLabel
    let breakLabel ← freshLabel
    let bodyLabel ← freshLabel
    let innerExits := { exits with broken := breakLabel, continued := headLabel }
    mark headLabel
    addNode ctx (path ++ [0]) (.loopHead prep condition annotation body) headLabel testLabel exits
    recipeStatement ctx (path ++ [1]) innerExits (.loopTest prep condition annotation body) prep
    mark testLabel
    addNode ctx (path ++ [2]) (.loopTest prep condition annotation body) testLabel bodyLabel innerExits
    recipeExpression ctx 0 condition
    emit (.compareBranch .x64 false 0 breakLabel)
    mark bodyLabel
    recipeStatement ctx (path ++ [3]) innerExits (.loopNext prep condition annotation body) body
    mark nextLabel
    addNode ctx (path ++ [4]) (.loopNext prep condition annotation body) nextLabel breakLabel innerExits
    emit (.branch false headLabel)
    mark breakLabel
    addNode ctx (path ++ [5]) (.loopBreak annotation) breakLabel breakLabel exits
  | .call dst fn args _ => recipeCall ctx path continuation dst fn args
  | .ret values =>
    if values.length != ctx.frame.results.length then throw (.invalidProgram "return arity")
    for (value, offset) in values.zip ctx.frame.results do
      recipeExpression ctx 0 value
      slot false 0 ctx.frame offset
    emit (.branch false exits.returned)
  | .breakLoop => emit (.branch false exits.broken)
  | .continueLoop => emit (.branch false exits.continued)
  | .loadLane .. | .storeLane .. => throw (.unsupported "executable lane memory")
  mark finish
termination_by structural stmt


/-- LR is saved once on entry and is never overwritten at nested call sites. -/
def recipeFunction (options : LoweringOptions) (p : Program) (allocation : AllocationCandidate) (fn : Function) :
    Build Unit := do
  let frame ← requireSome (allocation.frames.find? (·.function == fn.name)) ("missing frame: " ++ fn.name)
  let types ← fromIR (staticFrame p fn)
  let locations := frame.homes.foldl (fun map h => map.insert h.name h)
    ({} : Std.TreeMap Name Home Ord.compare)
  let ctx := Context.mk options p allocation fn frame types locations
  mark (functionLabel fn.name)
  if fn.name == p.entry.function then ingress ctx
  else slot false 30 frame frame.savedLink
  -- @ref LLP 0002.003#115-for-ccheever — undefined cells have no backing-byte obligation.
  if !options.definedOnly then
    constant 0 0
    for h in frame.homes do
      let parameter := fn.params.any fun param => match param with
        | .value name => name == h.name
        | .inout names => names.contains h.name
        | .buffer _ => false
      if !parameter then slot false 0 frame h.offset
  -- Only parameter registers are initialized; other IR locals remain undefined.
  for param in fn.params do
    if let .value name := param then
      let h ← home frame name
      if let some reg := h.register then
        memoryAt true (← if options.wideHomes then pure .x else sizeOf h.ty) (homeRegister reg) 6 (frame.offset + h.offset)
  let exits := Exits.mk (returnLabel fn.name) (returnLabel fn.name) (returnLabel fn.name)
  recipeStatement ctx [] exits .endFunction fn.body
  mark (returnLabel fn.name)
  addNode ctx [] .endFunction (returnLabel fn.name) (returnLabel fn.name) exits
  if fn.name == p.entry.function then
    if frame.results.length > 3 then throw (.unsupported "entry has more than three results")
    for (offset, j) in frame.results.zipIdx do slot true (BitVec.ofNat 5 j) frame offset
    for j in [:10] do memoryAt true .x (BitVec.ofNat 5 (19+j)) 6 (8*j)
  slot true 30 frame frame.savedLink
  ins (.branchReg 30 true)

def recipeFunctionState (options : LoweringOptions) (p : Program) (allocation : AllocationCandidate) (fn : Function)
    (fresh : Nat) : LowerM BuildState := do
  let (_, state) ← (recipeFunction options p allocation fn).run { fresh }
  return state

def recipeFunctions (options : LoweringOptions) (p : Program) (allocation : AllocationCandidate) :
    List Function → Nat → LowerM BuildState
  | [], fresh => .ok { fresh }
  | fn :: rest, fresh => do
    let head ← recipeFunctionState options p allocation fn fresh
    let tail ← recipeFunctions options p allocation rest head.fresh
    return appendFunction head tail

/-- Entry is emitted first; frame allocation retains the original function order. -/
def recipeProgram (options : LoweringOptions) (p : Program) (allocation : AllocationCandidate) : LowerM BuildState := do
  let root ← fromIR (p.function p.entry.function)
  recipeFunctions options p allocation
    (root :: p.functions.filter (fun fn => fn.name != p.entry.function)) 0

/-- Only the experimental configuration selects the new expression recipes. -/
abbrev configuredProgram (options : LoweringOptions) (p : Program)
    (allocation : AllocationCandidate) : LowerM BuildState :=
  match options.literalOperands, options.atomicOperands with
  | false, false => lowerProgram options p allocation
  | _, _ => recipeProgram options p allocation

end Validator.Lower.FragmentV1.S4Homes
