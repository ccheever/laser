import SClean.ReferenceEntry

/-!
[inferred] Pure IR expressions and borrow identities do not observe pool
addresses. Relocation preserves descriptor metadata and all scalar cells.
These are address-independent parts of the remaining IR transport adapter.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — keep the frozen IR while relocating canonical pool descriptors.
-/
namespace SClean.PoolExpressions
open Validator Showcase.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

def buffer (move : Addr → Addr) (b : Buffer) : Buffer :=
  {b with base := if b.role = .constant then move b.base else b.base}

def frame (move : Addr → Addr) (f : Frame) : Frame :=
  {f with buffers := f.buffers.map (buffer move)}

theorem binding (move : Addr → Addr) (f : Frame) (name : Name) :
    (frame move f).binding name = f.binding name := rfl

theorem lookup (move : Addr → Addr) (f : Frame) (name : Name) :
    (frame move f).buffer name = (f.buffer name).map (buffer move) := by
  simp only [Frame.buffer,frame,List.find?_map]
  change ((f.buffers.find? (fun b => b.name == name)).map (buffer move)).toExcept _ = _
  cases f.buffers.find? (fun b => b.name == name) <;> rfl

theorem read (move : Addr → Addr) (f : Frame) (s t : State) (cells : s.cells = t.cells) (name : Name) :
    (frame move f).read t name = f.read s name := by
  simp only [Frame.read,binding]
  rw [cells]

theorem length (move : Addr → Addr) (f : Frame) (s t : State) (name : Name) :
    eval (frame move f) t (.len name) = eval f s (.len name) := by
  simp only [eval,lookup]
  cases f.buffer name <;> rfl

mutual
 theorem expression (move : Addr → Addr) (f : Frame) (s t : State)
     (cells : s.cells = t.cells) (e : Expr) : eval (frame move f) t e = eval f s e := by
   cases e with
   | «local» name => exact read move f s t cells name
   | lit value => rfl
   | len name => exact length move f s t name
   | unary op sign arg => simp only [eval,expression move f s t cells arg]
   | binary op sign lhs rhs => simp only [eval,expression move f s t cells lhs,expression move f s t cells rhs]
   | andThen lhs rhs => simp only [eval,expression move f s t cells lhs,expression move f s t cells rhs]
   | orElse lhs rhs => simp only [eval,expression move f s t cells lhs,expression move f s t cells rhs]
   | boolNot arg => simp only [eval,expression move f s t cells arg]
   | cast width sign arg => simp only [eval,expression move f s t cells arg]
   | inRange sign arg lo hi => simp only [eval,expression move f s t cells arg]
   | safe op sign lhs rhs lo hi => simp only [eval,expression move f s t cells lhs,expression move f s t cells rhs]
   | lane op args => simp only [eval,expressions move f s t cells args]
 termination_by sizeOf e
 theorem expressions (move : Addr → Addr) (f : Frame) (s t : State)
     (cells : s.cells = t.cells) (es : List Expr) : evalList (frame move f) t es = evalList f s es := by
   cases es with
   | nil => rfl
   | cons e es => simp only [evalList,expression move f s t cells e,expressions move f s t cells es]
 termination_by sizeOf es
end

theorem boolean (move : Addr → Addr) (f : Frame) (s t : State)
    (cells : s.cells = t.cells) (e : Expr) : evalBool (frame move f) t e = evalBool f s e := by
  simp only [evalBool,expression move f s t cells e]

theorem rank (move : Addr → Addr) (f : Frame) (e : Expr) :
    rankSign (frame move f) e = rankSign f e := by
  cases e <;> rfl

mutual
 theorem roots (move : Addr → Addr) (f : Frame) (e : Expr) :
     reads (frame move f) e = reads f e := by
   cases e with
   | «local» name | lit value => rfl
   | len name =>
     simp only [Validator.Showcase.FragmentV1.reads,lookup]
     cases f.buffer name <;> rfl
   | unary op sign arg | boolNot arg | cast width sign arg | inRange sign arg lo hi =>
     exact roots move f arg
   | binary op sign lhs rhs | andThen lhs rhs | orElse lhs rhs | safe op sign lhs rhs lo hi =>
     simp only [Validator.Showcase.FragmentV1.reads,roots move f lhs,roots move f rhs]
   | lane op args => exact rootList move f args
 termination_by sizeOf e
 theorem rootList (move : Addr → Addr) (f : Frame) (es : List Expr) :
     readList (frame move f) es = readList f es := by
   cases es with
   | nil => rfl
   | cons e es => simp only [readList,roots move f e,rootList move f es]
 termination_by sizeOf es
end

theorem clauses (move : Addr → Addr) (f : Frame) (s t : State)
    (cells : s.cells = t.cells) (cs : List Clause) :
    checkClauses (frame move f) t cs = checkClauses f s cs := by
  induction cs with
  | nil => rfl
  | cons c cs ih => simp only [checkClauses,boolean move f s t cells c.proposition,ih]

#print axioms expression
#print axioms roots
end SClean.PoolExpressions
