-- @ref LLP 0049.017.011#moving-blocks-between-proved-boundaries
namespace Trail.Feed
open ArmBlock ArmBlock.Path Laser.Portable
set_option maxHeartbeats 8000000
set_option maxRecDepth 16384

-- Only the exported procedure name changes. The link must still
-- match this second definition and its own exact instruction words.
theorem sameProgram :
    {writer.source with name := ElmLoop.Trail.writer.source.name} =
      ElmLoop.Trail.writer.source := rfl

export ElmLoop.Trail.Feed
  (Views Areas args regs accessible enter invalid budget Mark incoming completed)

-- Linked positions.

def final (a : Views) (e : Env) (mark : Mark) : Post := fun exit t w =>
  exit = .cut publishPC ∧ completed a e mark t w

section ByBranches
theorem rerouted :
    Fragment.route ElmLoop.Trail.writer.words writer.words
      ElmLoop.Trail.Feed.firstPC firstPC ElmLoop.Trail.Feed.publishPC publishPC = true := by
  decide +kernel

theorem runWriter {a : Views} {e : Env} {s : State}
    (bound : Areas a) {x : Mark} (start : incoming a x e s)
    (zero : x.i = 0 := by rfl) :
    Reaches writer.words [publishPC] e firstPC s (final a e x) := by
  have before := ElmLoop.Trail.Feed.runWriter (e:=e) (s:=s) (x:=x) bound start zero
  refine Fragment.redirect (post:=completed a e x) rerouted ?_ ?_ ?_ before
  · intro op f
    conv at f => lhs; cbv
    cases f
    exact fun _ _ => ⟨rfl,rfl⟩
  · exact ⟨.head _,.output64 6 5 (.plus 0),by decide +kernel,by simp⟩
  · intro u v w bank done
    simp only [completed,bank.result,bank.r]
    exact done

end ByBranches

#print axioms sameProgram
#print axioms rerouted
#print axioms runWriter
end Trail.Feed
