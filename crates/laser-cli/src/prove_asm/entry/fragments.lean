-- @ref LLP 0049.017.013.003#revision-before-the-trial
-- For an entry over 256 words, count the actual exploration of decoded
-- control flow. A cut stops descent but never grants reachability.
namespace Fragments

structure Visit where
  pc : Nat
  weight : Nat := 1
  split : Bool := false
  depth : Nat := 0

structure Work where
  pending : List Visit := []
  todo : List Nat := []
  roots : List Nat := []
  covered : Nat := 0
  localMask : Nat := 0
  size : Nat := 0
  peak : Nat := 0
  steps : Nat := 0
  expanded : Nat := 0

def successors (v : Visit) : Code → List Visit
  | .basic .ret => []
  | .basic (.jump d) => [{v with pc := d}]
  | .basic (.test _ _ d) | .bound _ d => [{v with pc := d}, {v with pc := v.pc+1}]
  | .basic (.decision (.compare ..)) => [{v with pc := v.pc+1, split := false}]
  | .basic (.decision (.select ..)) =>
    [{v with pc := v.pc+1, split := true, weight := if v.split then v.weight else 2*v.weight}]
  | _ => [{v with pc := v.pc+1}]

def push (heads : List Nat) (v : Visit) (w : Work) : Work :=
  if heads.contains v.pc then
    if w.roots.contains v.pc then w
    else { w with roots := v.pc :: w.roots, todo := v.pc :: w.todo }
  else {w with pending := v :: w.pending}

def walk (code : Nat → Option Code) (heads : List Nat) : Nat → Work → Option Work
  | 0, _ => none
  | fuel+1, w => do
    let v :: rest := w.pending | do
      let root :: todo := w.todo | return w
      walk code heads fuel {w with todo, pending := [{pc := root}], localMask := 0, size := 0}
    guard (v.depth < 256 && w.steps < 1024)
    let inst ← code v.pc
    let bit := 2^v.pc
    let size := if w.localMask &&& bit == 0 then w.size+1 else w.size
    guard (size ≤ 256)
    let next := { w with
      pending := rest
      covered := w.covered ||| bit
      localMask := w.localMask ||| bit
      size := size
      peak := max size w.peak
      steps := w.steps+1
      expanded := w.expanded + v.weight }
    let edges := successors {v with depth := v.depth + 1} inst
    walk code heads fuel (edges.foldr (push heads) next)

theorem sameWalk (xs : List Code) (heads : List Nat) (fuel : Nat) (w : Work) :
    walk (CodeIndex.read xs) heads fuel w =
      walk (fun i => xs.toArray[i]?) heads fuel w :=
  CodeIndex.through xs (fun get => walk get heads fuel w)

def fits (code : List Code) (heads : List Nat) (peak steps : Nat) (allow : Bool) : Bool :=
  if code.length > 1024 || heads.length > 256 then false else
  match walk (CodeIndex.read code) heads (1024+heads.length+1) {pending := [{pc := 0}]} with
  | none => false
  | some w => w.covered == 2^code.length-1 && w.roots.length == heads.length &&
      w.peak == peak && w.steps == steps && allow == decide (w.expanded ≤ 1024)

end Fragments
