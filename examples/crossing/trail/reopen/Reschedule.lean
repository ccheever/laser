-- @ref LLP 0049.017.011#moving-data-across-branches
open Region

def matchAt (name : String)
    (a : (ElmLoop.Trail.writer.location? name).isSome := by decide +kernel)
    (b : (writer.location? name).isSome := by decide +kernel) :=
  ((ElmLoop.Trail.writer.location? name).get a,(writer.location? name).get b)

-- Refill falls through to pop, advancing the input before shrinking
-- the live prefix. Its pair block hoists the shared cursor update and
-- falls through to the cancelling store. Both edges return to test.
def schedule : Ports := [matchAt "test",matchAt "batch",matchAt "pair",
  matchAt "pop",matchAt "scalar",
  (ElmLoop.Trail.Feed.publishPC,publishPC)]

-- Print the pairs which need a proof. The list is diagnostic only.
#eval Report.issues ElmLoop.Trail.writer.words writer.words schedule 16

theorem rerouted : Valid ElmLoop.Trail.writer.words writer.words schedule := by
  align_blocks 16

theorem runWriter {a : Views} {e : Env} {s : State}
    (bound : Areas a) {x : Mark} (start : incoming a x e s)
    (zero : x.i = 0 := by rfl) :
    Reaches writer.words [publishPC] e firstPC s (final a e x) := by
  obtain ⟨_,t,w,_,ran,rfl,done⟩ :=
    ElmLoop.Trail.Feed.runWriter (e:=e) (s:=s) (x:=x) bound start zero
  refine ⟨.cut publishPC,t,w,⟨.head _,.output64 6 5 (.plus 0),by decide +kernel,by simp⟩,
    Region.transfer rerouted (by decide +kernel) (by decide +kernel) ran,rfl,done⟩
