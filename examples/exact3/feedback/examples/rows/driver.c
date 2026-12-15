#include "app.h"
#include <assert.h>
int main(void) {
    GsSpan a={2,7}, b={0,0}; bool ok=false;
    assert(!laser_transfer((SlabView_GsSpan){&a,1}, (LaserMutRows_GsSpan){&b,1}, &ok));
    assert(ok && b.first==2 && b.count==7);
    assert(!laser_transfer((SlabView_GsSpan){&a,0}, (LaserMutRows_GsSpan){&b,1}, &ok));
    assert(!ok && b.first==2 && b.count==7);
}
