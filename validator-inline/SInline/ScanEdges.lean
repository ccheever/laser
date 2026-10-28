import SInline.ScanDash
import SInline.ScanSlashRoute
import SInline.Remaining

-- @ref LLP 0002.003#118-s4-the-route — discharge the last slash/dash identifier-edge interface without hypotheses.
namespace SInline.ScanEdges
 theorem route : Remaining.EdgeIdentifier := by
  intro o entry originFrame live b r selected _ edge
  rcases edge with slash | dash
  · exact ScanSlashRoute.slash o entry originFrame live b r selected slash
  · exact ScanDash.route o entry originFrame live b r selected dash
#print axioms route
end SInline.ScanEdges
