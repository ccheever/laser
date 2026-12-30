// What `doubt --ran` puts into a finished library beside its small mistakes. Whoever loads it says in LASER_DOUBT which one is switched on, and in which file to note those that are reached. See outside.py.
// All processes share that file as memory. So what one has noted stays if it dies a moment later, and it makes no difference how many there are, or how often each of them loads this.
#include <fcntl.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/mman.h>
#include <sys/syscall.h>
#include <unistd.h>
static unsigned char nowhere[PLANTED + 1];
__attribute__((visibility("hidden"))) unsigned laser_planted_;
__attribute__((visibility("hidden"))) volatile unsigned char *laser_touched_ = nowhere;
__attribute__((constructor)) static void begin(void) {
    const char *said = getenv("LASER_DOUBT"), *path = said ? strchr(said, ' ') : 0;
    // A process that knows of no mistake would look like one that doesn't notice it.
    if (!path) fprintf(stderr, "stopped: LASER_DOUBT is not in the environment of this process, so it can't know which small mistake it is about\n"), abort();
    int f = (int)syscall(SYS_openat, AT_FDCWD, path + 1, O_RDWR | O_CLOEXEC);      // by number, as the library may have an `open` of its own
    unsigned char *notes = f < 0 ? MAP_FAILED : mmap(0, PLANTED + 1, PROT_READ | PROT_WRITE, MAP_SHARED, f, 0);
    if (notes == MAP_FAILED) fprintf(stderr, "stopped: this process may not write to%s, so it can't note which small mistakes it reaches\n", path), abort();
    syscall(SYS_close, f);
    laser_touched_ = notes, laser_planted_ = (unsigned)atol(said);
    notes[0] = 1;                                           // somebody has loaded it
}
