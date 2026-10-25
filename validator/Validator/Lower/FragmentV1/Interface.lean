import Validator.Showcase.FragmentV1Machine
import Validator.Showcase.FragmentV1Hoare

/-!
[inferred] Runtime interface v2 for the S3 orchestrator brief: data and proof obligations, no compiler stubs.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — checked lowering of the pinned fragment.
-/
namespace Validator.Lower.FragmentV1
open Showcase.FragmentV1


structure Home where
  name : Name
  ty : Ty
  offset : Nat
  /-- An inout home holds the ancestor cell's address, never a copied value. -/
  indirect : Bool := false
  register : Option (Fin 31) := none
  deriving Repr

structure DescriptorHome where
  name : Name
  baseOffset : Nat
  lengthOffset : Nat
  deriving Repr

structure FunctionFrame where
  function : Name
  offset : Nat
  bytes : Nat
  homes : List Home
  descriptors : List DescriptorHome
  results : List Nat
  temporaries : List Nat
  savedLink : Nat
  deriving Repr

structure AllocationCandidate where
  frames : List FunctionFrame
  hostSaveOffsets : List Nat
  deriving Repr

/-- Ranks are interpreter ghosts; their runtime values do not label code. -/
inductive ControlPoint where
  | statement (stmt : Stmt)
  | branch (condition : Expr) (yes no : Stmt)
  | loopHead (prep : Stmt) (condition : Expr) (ann : LoopAnn) (body : Stmt)
  | loopTest (prep : Stmt) (condition : Expr) (ann : LoopAnn) (body : Stmt)
  | loopBreak (ann : LoopAnn)
  | loopNext (prep : Stmt) (condition : Expr) (ann : LoopAnn) (body : Stmt)
  | endFunction
  deriving Repr

def ControlPoint.matches : ControlPoint → List Task → Prop
  | .statement stmt, .stmt actual :: _ => stmt = actual
  | .branch c y n, .branch c' y' n' :: _ => c = c' ∧ y = y' ∧ n = n'
  | .loopHead p c a b, .loopHead p' c' a' b' _ :: _ => p = p' ∧ c = c' ∧ a = a' ∧ b = b'
  | .loopTest p c a b, .loopTest p' c' a' b' _ :: _ => p = p' ∧ c = c' ∧ a = a' ∧ b = b'
  | .loopBreak a, .loopBreak a' :: _ => a = a'
  | .loopNext p c a b, .loopNext p' c' a' b' _ :: _ => p = p' ∧ c = c' ∧ a = a' ∧ b = b'
  | .endFunction, [] => True
  | _, _ => False

structure NodeBoundary where
  function : Name
  path : List Nat
  source : ControlPoint
  code : CodeBoundary
  deriving Repr

structure CallBoundary where
  caller : Name
  callee : Name
  path : List Nat
  returnByte : Nat
  continuation : ControlPoint
  deriving Repr

/-- The manifest exports bytes in placement order, including pool/padding words. -/
structure Image extends FragmentV1Machine.Artifact where
  codeWords : Nat
  frameBytes : Nat
  frameAlign : Nat := 16
  allocation : AllocationCandidate
  nodes : List NodeBoundary
  calls : List CallBoundary
  /-- One intended instruction for each code word; encoder round trips are separate. -/
  intentions : List Arm64.Instr
  deriving Repr

instance : Coe Image FragmentV1Machine.Artifact := ⟨Image.toArtifact⟩

def Image.machine (image : Image) := image.toArtifact.model

def Image.ArtifactEntry (image : Image) (a : EntryInput) (s : FragmentV1Machine.State) : Prop :=
  FragmentV1Machine.ArtifactEntry image.toArtifact a s

inductive CompileError where
  | invalidProgram (message : String)
  | unsupported (message : String)
  | allocation (message : String)
  | encoding (message : String)
  | layout (message : String)
  deriving Repr, DecidableEq

/-- Signatures only: B constructs this record with executable implementations. -/
structure Compiler where
  compile : Program → Except CompileError Image
  compile_with : Program → AllocationCandidate → Except CompileError Image
  check : Program → AllocationCandidate → Except CompileError Unit
  checkedEncode : Arm64.Instr → Except CompileError (BitVec 32)

abbrev compile := Compiler.compile
abbrev compile_with := Compiler.compile_with

def valueBits : Value → BitVec 64
  | .bool b => if b then 1 else 0
  | .bits _ b => b.setWidth 64
  | .lane128 b => b.setWidth 64

def SlotInitialized (s : FragmentV1Machine.State) (addr : Addr) : Prop :=
  ∀ j, j < 8 → s.initialized (addr + BitVec.ofNat 64 j) = true

def homeAddress (a : EntryInput) (frame : FunctionFrame) (home : Home) : Addr :=
  a.frames + BitVec.ofNat 64 (frame.offset + home.offset)

/-- Prologues initialize every home slot. Memory-only homes keep canonical
high bytes even while their source cell is undefined; narrow first assignment
must not expose arbitrary private bytes. Register spills may hold arbitrary
bits when the corresponding source cell is undefined. -/
def HomeStorage (a : EntryInput) (layout : FunctionFrame)
    (s : FragmentV1Machine.State) : Prop :=
  ∀ home ∈ layout.homes, SlotInitialized s (homeAddress a layout home) ∧
    (home.indirect = false → home.register = none →
      s.machine.mem.readLE (homeAddress a layout home) 8 =
        valueBits (home.ty.read s.machine.mem (homeAddress a layout home)))

/-- An inactive frame can borrow only from callers older than that frame.
Using the entire suspended stack would allow an alias into a younger frame
whose static storage can disappear or be reused on return. -/
def olderCallers (ir : Config) (frame : Frame) : List Caller :=
  if frame.function = ir.frame.function then ir.callers
  else (ir.callers.dropWhile (fun caller => caller.frame.function != frame.function)).drop 1

/-- Indirect reads dereference a stable home belonging to an active ancestor. -/
def BindingRel (image : Image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (frame : Frame) (layout : FunctionFrame) (active : Bool) : Prop :=
  ∀ binding ∈ frame.bindings, ∃ home ∈ layout.homes,
    home.name = binding.decl.name ∧ home.ty = binding.decl.ty ∧
    let slot := homeAddress a layout home
    let target := if home.indirect then s.machine.mem.readLE slot 8 else slot
    (home.indirect = true → SlotInitialized s slot ∧
      ∃ caller ∈ olderCallers ir frame, ∃ ancestor ∈ image.allocation.frames,
        ancestor.function = caller.frame.function ∧ ∃ ancestorHome ∈ ancestor.homes,
          ancestorHome.indirect = false ∧ ancestorHome.register = none ∧
          ancestorHome.ty = home.ty ∧ target = homeAddress a ancestor ancestorHome ∧
          ∃ b ∈ caller.frame.bindings, b.decl.name = ancestorHome.name ∧ b.cell = binding.cell) ∧
    (∀ value, ir.state.cells binding.cell = some value →
      binding.decl.ty.accepts value = true ∧
      (if active && home.register.isSome && !home.indirect then
        s.machine.x (home.register.getD 0) = valueBits value
       else SlotInitialized s target ∧ binding.decl.ty.read s.machine.mem target = value ∧
         s.machine.mem.readLE target 8 = valueBits value))

def DescriptorRel (a : EntryInput) (frame : Frame) (layout : FunctionFrame)
    (s : FragmentV1Machine.State) : Prop :=
  ∀ buffer ∈ frame.buffers, buffer.role ≠ .frames →
    (buffer.role ≠ .constant ∨ buffer.name ∈ layout.descriptors.map (·.name)) →
    ∃ home ∈ layout.descriptors, home.name = buffer.name ∧
      let base := a.frames + BitVec.ofNat 64 layout.offset
      s.machine.mem.readLE (base + BitVec.ofNat 64 home.baseOffset) 8 = buffer.base ∧
      s.machine.mem.readLE (base + BitVec.ofNat 64 home.lengthOffset) 8 = BitVec.ofNat 64 buffer.length ∧
      SlotInitialized s (base + BitVec.ofNat 64 home.baseOffset) ∧
      SlotInitialized s (base + BitVec.ofNat 64 home.lengthOffset)

/-- Each active LR belongs to that function, including forwarded/nested calls. -/
def SavedLinkRel (p : Program) (image : Image) (a : EntryInput) (s : FragmentV1Machine.State) :
    List Frame → List Caller → Prop
  | [frame], [] => frame.function = p.entry.function ∧
    ∃ layout ∈ image.allocation.frames, layout.function = frame.function ∧
      let slot := a.frames + BitVec.ofNat 64 (layout.offset + layout.savedLink)
      SlotInitialized s slot ∧ s.machine.mem.readLE slot 8 = s.entry.machine.x 30
  | frame :: frames, caller :: callers =>
    (∃ layout ∈ image.allocation.frames, layout.function = frame.function ∧
      let slot := a.frames + BitVec.ofNat 64 (layout.offset + layout.savedLink)
      SlotInitialized s slot ∧ ∃ site ∈ image.calls,
        site.caller = caller.frame.function ∧ site.callee = frame.function ∧
        site.continuation.matches caller.rest ∧
        s.machine.mem.readLE slot 8 = a.imageBase + BitVec.ofNat 64 site.returnByte) ∧
    SavedLinkRel p image a s frames callers
  | _, _ => False

def inoutFormal (fn : Function) (name : Name) : Bool :=
  fn.params.any fun param => match param with
    | .inout names => names.contains name
    | _ => false

namespace ControlContext

/-- Rank lists are interpreter ghosts; every other task field is retained. -/
def point : Task → ControlPoint
  | .stmt s => .statement s
  | .branch c y n => .branch c y n
  | .loopHead p c a b _ => .loopHead p c a b
  | .loopTest p c a b _ => .loopTest p c a b
  | .loopBreak a => .loopBreak a
  | .loopNext p c a b _ => .loopNext p c a b

structure Node where
  path : List Nat
  source : ControlPoint
  tail : List ControlPoint

def Node.matches (node : Node) (todo : List Task) : Prop :=
  match node.source with
  | .endFunction => todo = []
  | source => todo.map point = source :: node.tail

/-- This is independent of code layout and finite IR execution. -/
def statement (path : List Nat) (tail : List ControlPoint) (stmt : Stmt) : List Node :=
  ⟨path,.statement stmt,tail⟩ ::
  match stmt with
  | .seq first second =>
    statement (path++[0]) (.statement second::tail) first ++ statement (path++[1]) tail second
  | .ite prep condition yes no =>
    statement (path++[0]) (.branch condition yes no::tail) prep ++
    [⟨path++[1],.branch condition yes no,tail⟩] ++
    statement (path++[2]) tail yes ++ statement (path++[3]) tail no
  | .while prep condition ann body =>
    [⟨path++[0],.loopHead prep condition ann body,tail⟩] ++
    statement (path++[1]) (.loopTest prep condition ann body::tail) prep ++
    [⟨path++[2],.loopTest prep condition ann body,tail⟩] ++
    statement (path++[3]) (.loopNext prep condition ann body::tail) body ++
    [⟨path++[4],.loopNext prep condition ann body,tail⟩,
     ⟨path++[5],.loopBreak ann,tail⟩]
  | _ => []
termination_by structural stmt

def function (fn : Function) : List Node :=
  statement [] [] fn.body ++ [⟨[],.endFunction,[]⟩]

/-- The current structural path and its entire pending task stack agree. -/
def Current (p : Program) (image : Image) (a : EntryInput)
    (ir : Config) (s : FragmentV1Machine.State) : Prop :=
  ∃ fn, p.function ir.frame.function = .ok fn ∧
    ∃ source ∈ function fn, ∃ node ∈ image.nodes,
      node.function = ir.frame.function ∧ node.path = source.path ∧
      node.source = source.source ∧ source.matches ir.todo ∧
      s.machine.pc = a.imageBase+BitVec.ofNat 64 node.code.startByte

/-- A suspended caller is tied to a specific structural call, destinations,
and full saved IR tail. The next recursive frame is that caller's caller. -/
def Suspended (p : Program) (image : Image) (a : EntryInput)
    (mem : Mem) (initialized : Addr → Bool) : Name → List Caller → Prop
  | _, [] => True
  | callee, caller::rest => ∃ fn, p.function caller.frame.function = .ok fn ∧
    ∃ source ∈ function fn, ∃ destinations args location,
      source.source = .statement (.call destinations callee args location) ∧
      caller.destinations = destinations ∧ caller.rest.map point = source.tail ∧
      (∃ site ∈ image.calls, site.caller = caller.frame.function ∧ site.callee = callee ∧
        site.path = source.path ∧ site.continuation = source.tail.headD .endFunction ∧
        ∃ layout ∈ image.allocation.frames, layout.function = callee ∧
          let slot := a.frames + BitVec.ofNat 64 (layout.offset + layout.savedLink)
          (∀ j, j < 8 → initialized (slot + BitVec.ofNat 64 j) = true) ∧
          mem.readLE slot 8 = a.imageBase + BitVec.ofNat 64 site.returnByte) ∧
      Suspended p image a mem initialized caller.frame.function rest

/-- Source frame shape is a runtime invariant, not a consequence of validating
an unrelated Program or of the one-directional original BindingRel. -/
def FrameShape (p : Program) (frame : Frame) : Prop :=
  ∃ fn, p.function frame.function = .ok fn ∧
    frame.bindings.map (·.decl) = fn.locals ∧ frame.results = fn.results ∧
    (frame.bindings.map (·.cell)).Nodup ∧ (frame.buffers.map (·.name)).Nodup ∧
    (∀ spec, Param.buffer spec ∈ fn.params → ∃ buffer ∈ frame.buffers,
      buffer.name = spec.name ∧ buffer.layout = spec.layout ∧ buffer.writable = spec.writable) ∧
    (∀ buffer ∈ frame.buffers, buffer.role = .frames → buffer.name = p.entry.frameArea)

/-- Only non-inout locals own cells; forwarded parameters share an ancestor's
cell and are already tied to its address by BindingRel. -/
def ownedBindings (p : Program) (frame : Frame) : List Binding :=
  match p.function frame.function with
  | .error _ => []
  | .ok fn => frame.bindings.filter fun binding => !inoutFormal fn binding.decl.name

/-- Allocation is fresh even for arbitrary body states. Without this clause,
prepareCall could allocate over a live caller cell, or revive a prefilled cell
that the encoded callee prologue correctly treats as undefined. -/
def CellShape (p : Program) (ir : Config) : Prop :=
  let frames := ir.frame :: ir.callers.map (·.frame)
  (∀ frame ∈ frames, ∀ binding ∈ frame.bindings, binding.cell < ir.state.nextCell) ∧
  (∀ cell, ir.state.nextCell ≤ cell → ir.state.cells cell = none) ∧
  ((frames.flatMap (ownedBindings p)).map (·.cell)).Nodup

end ControlContext

/-- StateRel v2: full continuations, canonical full-slot values and source frame shape.
Body entry follows encoded ingress; public callers never supply this relation. -/
structure StateRel (p : Program) (image : Image) (a : EntryInput)
    (ir : Config) (s : FragmentV1Machine.State) : Prop where
  entryContract : InputContract p a s.entry.machine.mem
  rawEntry : MachineEntry p image.machine.mem image.machine.initialized image.machine.reg
    a s.entry.machine.mem (FragmentV1Machine.lift p a s.entry.machine)
  artifactEntry : FragmentV1Machine.ArtifactEntryFor p image.toArtifact a
    (FragmentV1Machine.lift p a s.entry.machine)
  placed : FragmentV1Machine.Placed image.words a.imageBase s.machine.mem
  extent : a.imageBytes = 4*image.words.length
  snapshot : s.entry.input = a ∧ s.entry.regions = entryRegions p a
  publicMemory : ∀ r ∈ entryRegions p a, r.role ≠ .frames →
    ∀ addr, r.Contains addr → s.machine.mem addr = ir.state.mem addr
  publicInitialized : ∀ r ∈ entryRegions p a, r.role ≠ .frames →
    ∀ addr, r.Contains addr → s.initialized addr = ir.state.initialized addr
  current : ∃ layout ∈ image.allocation.frames, layout.function = ir.frame.function ∧
    BindingRel image a ir s ir.frame layout true ∧ DescriptorRel a ir.frame layout s
  callers : ∀ caller ∈ ir.callers, ∃ layout ∈ image.allocation.frames,
    layout.function = caller.frame.function ∧ BindingRel image a ir s caller.frame layout false ∧
    DescriptorRel a caller.frame layout s
  control : ∃ node ∈ image.nodes, node.function = ir.frame.function ∧
    node.source.matches ir.todo ∧
    s.machine.pc = a.imageBase + BitVec.ofNat 64 node.code.startByte
  completeControl : ControlContext.Current p image a ir s
  suspendedControl : ControlContext.Suspended p image a s.machine.mem s.initialized ir.frame.function ir.callers
  frameShape : ControlContext.FrameShape p ir.frame ∧
    ∀ caller ∈ ir.callers, ControlContext.FrameShape p caller.frame
  cellShape : ControlContext.CellShape p ir
  homeStorage : ∀ frame ∈ ir.frame :: ir.callers.map (·.frame),
    ∀ layout ∈ image.allocation.frames, layout.function = frame.function → HomeStorage a layout s
  activeDistinct : (ir.frame.function :: ir.callers.map (·.frame.function)).Pairwise Ne
  savedLinks : SavedLinkRel p image a s (ir.frame :: ir.callers.map (·.frame)) ir.callers
  savedHost : ∀ (j : Nat) (_hj : j < 10),
    let slot := a.frames + BitVec.ofNat 64 (8*j)
    SlotInitialized s slot ∧
      s.machine.mem.readLE slot 8 = s.entry.machine.x ⟨19+j, by omega⟩
  reserved : s.machine.x 18 = s.entry.machine.x 18 ∧ s.machine.x 29 = s.entry.machine.x 29 ∧
    (∀ r : Fin 32, 8 ≤ r.val → r.val < 16 → s.machine.v r = s.entry.machine.v r)
  constants : ∀ frame ∈ ir.frame :: ir.callers.map (·.frame), ∀ buffer ∈ frame.buffers,
    buffer.role = .constant → ∃ region ∈ poolRegions p a,
      buffer.region = region.name ∧ buffer.base = region.base ∧ buffer.length = region.bytes ∧
      buffer.layout = "u8" ∧ buffer.writable = false ∧
      (buffer.name ∈ p.constants.map (·.name) → buffer.name = region.name)
  frameBase : s.machine.x 6 = a.frames
  stack : s.machine.sp = s.entry.machine.sp

/-- Eight-byte slots are globally disjoint, so every root-to-leaf path is disjoint. -/
def FunctionFrame.slots (frame : FunctionFrame) : List Nat :=
  frame.homes.map (·.offset) ++ frame.descriptors.flatMap (fun d => [d.baseOffset, d.lengthOffset]) ++
    frame.results ++ frame.temporaries ++ [frame.savedLink]

def addressTaken : Stmt → List Name
  | .seq a b => addressTaken a ++ addressTaken b
  | .ite prep _ yes no => addressTaken prep ++ addressTaken yes ++ addressTaken no
  | .while prep _ _ body => addressTaken prep ++ addressTaken body
  | .call _ _ args _ => args.flatMap fun arg => match arg with
    | .inout names => names
    | _ => []
  | _ => []


def AllocationValid (p : Program) (candidate : AllocationCandidate) : Prop :=
  candidate.frames.map (·.function) = p.functions.map (·.name) ∧
  candidate.hostSaveOffsets = (List.range 10).map (8*·) ∧
  (∀ frame ∈ candidate.frames, frame.offset ≥ 80 ∧ frame.offset % 16 = 0 ∧
    frame.bytes % 16 = 0 ∧ frame.offset + frame.bytes ≤ p.entry.frameBytes ∧
    frame.temporaries.length = 64 ∧
    (∀ offset ∈ frame.slots, offset % 8 = 0 ∧ offset + 8 ≤ frame.bytes) ∧
    frame.slots.Pairwise (fun a b => a+8 ≤ b ∨ b+8 ≤ a) ∧
    (∀ fn ∈ p.functions, fn.name = frame.function →
      frame.homes.map (·.name) = fn.locals.map (·.name) ∧
      frame.descriptors.map (·.name) = fn.params.filterMap (fun param => match param with
        | .buffer spec => some spec.name | _ => none) ∧
      (∀ home ∈ frame.homes, home.indirect = inoutFormal fn home.name ∧
        (∃ decl ∈ fn.locals, home.name = decl.name ∧ home.ty = decl.ty) ∧
        (home.name ∈ addressTaken fn.body → home.register = none)) ∧
      frame.results.length = fn.results.length ∧
      (∀ names, Param.inout names ∈ fn.params → ∀ name ∈ names,
        ∃ home ∈ frame.homes, home.name = name ∧ home.indirect = true ∧ home.register = none)) ∧
    (∀ home ∈ frame.homes, ∀ r, home.register = some r →
      (9 ≤ r.val ∧ r.val ≤ 15 ∨ 19 ≤ r.val ∧ r.val ≤ 28) ∧ home.indirect = false) ∧
    frame.homes.Pairwise (fun a b => ∀ r, a.register = some r → b.register ≠ some r)) ∧
  candidate.frames.Pairwise (fun a b => a.offset+a.bytes ≤ b.offset ∨ b.offset+b.bytes ≤ a.offset)

/-- B proves a successful executable check establishes this fixed predicate. -/
def CheckerSound (compiler : Compiler) : Prop :=
  ∀ p candidate, compiler.check p candidate = .ok () → AllocationValid p candidate

def EncodeRoundTrip (compiler : Compiler) : Prop :=
  ∀ instruction word, compiler.checkedEncode instruction = .ok word → Arm64.decode word = some instruction

/-- Semantic no-write contract also covers implicit writebacks and vector writes. -/
def ReservedInstruction (instruction : Arm64.Instr) : Prop :=
  ∀ s : Arm64.State, let t := Arm64.exec instruction s
    t.sp = s.sp ∧ t.x 6 = s.x 6 ∧ t.x 18 = s.x 18 ∧ t.x 29 = s.x 29 ∧
    (∀ r : Fin 32, 8 ≤ r.val → r.val < 16 → t.v r = s.v r)

def ImagePlacement (p : Program) (image : Image) : Prop :=
  FragmentV1Machine.Compatible image.toArtifact p ∧ image.codeWords = image.intentions.length ∧
  image.codeWords ≤ image.words.length ∧ image.frameBytes = p.entry.frameBytes ∧ image.frameAlign = 16 ∧
  (∀ j, j < image.words.length → image.codeBitmap[j]? = some (decide (j < image.codeWords))) ∧
  (∀ j (hj : j < image.intentions.length), Arm64.decode (image.words[j]!) = some image.intentions[j]) ∧
  (∀ node ∈ image.nodes, node.code.startByte % 4 = 0 ∧
    node.code.startByte + 4*node.code.wordLength ≤ 4*image.codeWords) ∧
  (∀ site ∈ image.calls, site.returnByte % 4 = 0 ∧ site.returnByte < 4*image.codeWords) ∧
  (∀ pool ∈ image.poolOffsets, 4*image.codeWords ≤ pool.offset) ∧
  (∀ instruction ∈ image.intentions, ReservedInstruction instruction) ∧
  FragmentV1Machine.PlacementLaws image.toArtifact image.codeWords

/-- Static guarantees only; these do not assert execution refinement. -/
def PlacementSound (compiler : Compiler) : Prop :=
  (∀ p candidate image, compiler.compile_with p candidate = .ok image →
    p.validate = .ok () ∧ compiler.check p candidate = .ok () ∧
    image.allocation = candidate ∧ ImagePlacement p image) ∧
  (∀ p image, compiler.compile p = .ok image →
    ∃ candidate, compiler.compile_with p candidate = .ok image)

def MachineCompletion (image : Image) (a : EntryInput) (initial : FragmentV1Machine.State)
    (observation : Observation) : Prop :=
  ∃ fuel final, image.machine.run fuel initial = some final ∧ image.machine.normalReturn final ∧
    image.machine.observation a final = some observation ∧ image.machine.dataSafe a fuel initial ∧
    image.machine.fetchedPCsValid fuel initial ∧ image.machine.externalReturnOnlyAtCompletion fuel initial ∧
    image.machine.spConstant fuel initial ∧ final.machine.x 30 = initial.entry.machine.x 30 ∧
    image.machine.immutablePreserved a initial final ∧ FragmentV1Machine.ABIFrame initial.entry.machine final.machine ∧
    FragmentV1Machine.ReservedConstant fuel initial

/-- A proves this for B's implementation in phase 2. Keeping the compiler as an
explicit record avoids an opaque axiom or a fake executable implementation.
The guarantee arguments are static proofs B supplies, not caller assumptions. -/
structure CompileSimulation (compiler : Compiler)
    (certificate : Program → AllocationCandidate → Image → Prop) : Prop where
  compile_simulates : CheckerSound compiler → EncodeRoundTrip compiler → PlacementSound compiler →
    ∀ p candidate image a ir initial irFuel result observation,
      compiler.compile_with p candidate = .ok image → certificate p candidate image →
      StateRel p image a ir initial →
      run p irFuel ir = result → observeResult a result = some observation →
      AccessSafe p a irFuel ir → MachineCompletion image a initial observation

abbrev compile_simulates := @CompileSimulation.compile_simulates

end Validator.Lower.FragmentV1
