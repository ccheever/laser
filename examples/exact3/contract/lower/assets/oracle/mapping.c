#include <sys/mman.h>
#include <stdlib.h>
void *zero_pages(size_t len) {
    void *p = mmap(NULL,len,PROT_READ|PROT_WRITE,MAP_PRIVATE|MAP_ANONYMOUS,-1,0);
    if (p==MAP_FAILED) abort();
    return p;
}
void release_pages(void *ptr, size_t len) { if (munmap(ptr,len)!=0) abort(); }
