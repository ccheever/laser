-- @ref LLP 0049.017.013.007#finite-work
namespace Batch

structure Point where
  cut : Cut
  width : Nat
  lo : Nat
  hi : Nat
  byCount : Bool := false
  bias : Nat := 0

def point (k : Nat) (v : Cut × Nat × Nat) : Point := ⟨v.1,k,v.2.1,v.2.2+1,false,0⟩

-- @ref LLP 0049.017.013.011#the-contract
def counted (v : Cut × Nat × Nat) : Point := ⟨v.1,v.2.2,v.2.1,v.2.2+1,true,0⟩

-- @ref LLP 0049.017.013.015#counter-representation
def biased (n : Nat) (p : Point) := {p with bias := n}

def Point.valid (p : Point) := decide (p.bias ≤ p.lo ∧ p.lo < p.hi ∧ p.hi ≤ 2^32) &&
  if p.byCount then decide (1 ≤ p.lo ∧ p.hi ≤ spanLimit+1 ∧ p.hi-p.lo ≤ 16 ∧ p.width+1 = p.hi)
  else decide (p.width ≤ 16 ∧ p.width ≤ spanLimit ∧ (p.width ≠ 0 ∨ p.hi = 1))

namespace Budget

-- Start only at entry. Track reached roots separately from covered
-- words. BL visits the leaf and resumes at the next PC. The separate
-- leaf proof requires an exact return with no nested calls.
structure Pending where
  pc : Nat
  miss : Bool := false

structure Work where
  todo : List Pending := [{pc := 0}]
  roots : List Nat := []
  queue : List Nat := []
  seen : Nat := 0
  here : Nat := 0
  size : Nat := 0
  spent : Nat := 0
  weight : Nat := 1

def push (heads : List Nat) (pc : Nat) (miss : Bool) (w : Work) :=
  if !miss && heads.contains pc then
    if w.roots.contains pc then w
    else {w with roots := pc :: w.roots, queue := pc :: w.queue}
  else {w with todo := ⟨pc,miss⟩ :: w.todo}

def weights (ps : List Point) := ps.filterMap fun p =>
  if p.byCount then some (p.cut.pc,p.hi-p.lo) else none

def walk (code : Nat → Option Item) (heads : List Nat) (costs : List (Nat × Nat)) (guardPC : Nat) :
    Nat → Work → Option Work
  | 0, _ => none
  | fuel+1, w => do
    let ⟨pc,miss⟩ :: more := w.todo | do
      let pc :: queue := w.queue | return w
      let weight := (costs.lookup pc).getD 1
      walk code heads costs guardPC fuel {w with queue, weight, todo := [{pc}], here := 0, size := 0}
    let op ← code pc
    let bit := 2^pc
    let size := if (w.here &&& bit) == 0 then w.size+1 else w.size
    guard (size ≤ 256 && w.spent+w.weight ≤ visitLimit)
    let v := {w with
      todo := more, size, spent := w.spent+w.weight
      seen := w.seen ||| bit, here := w.here ||| bit}
    let send := push heads
    let next := send (pc+1) miss v
    let after := match op with
      | .plain (.arm (.basic .ret)) => v
      | .plain (.arm (.basic (.jump dst))) => send dst miss v
      | .above lo dst | .plain (.arm (.bound lo dst)) =>
        send dst (miss || (pc == guardPC && lo))
          (send (pc+1) (miss || (pc == guardPC && !lo)) v)
      | .plain (.arm (.basic (.test _ _ dst))) | .plain (.call dst)
      | .bit _ _ _ dst | .plain (.onZero _ dst) => send dst miss next
      | _ => next
    walk code heads costs guardPC fuel after

-- Full traversal equality, including remaining work and failure.
theorem sameWalk (xs : List Item) (heads : List Nat) (costs : List (Nat × Nat)) (guardPC fuel : Nat) (w : Work) :
    walk (CodeIndex.read xs) heads costs guardPC fuel w =
      walk (fun i => xs.toArray[i]?) heads costs guardPC fuel w :=
  CodeIndex.through xs (fun get => walk get heads costs guardPC fuel w)

def fits (code : List Item) (points : List Point) (first : Nat) :=
  let heads := points.map fun p => p.cut.pc
  (0 < spanLimit && spanLimit ≤ 32 && 0 < visitLimit && visitLimit ≤ 2048) &&
    !heads.isEmpty && heads.length ≤ 256 && code.length ≤ 1024 &&
    decide heads.Nodup && points.all Point.valid &&
    match walk (CodeIndex.read code) heads (weights points) (first+1) (visitLimit+1+heads.length) {} with
    | none => false
    | some w => w.seen == 2^code.length-1 && w.roots.length == heads.length

end Budget
end Batch
