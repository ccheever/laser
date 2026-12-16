// Expose the calling convention only. The K probe returns a constant.
__attribute__((export_name("collection_new")))
unsigned abi_create(void) {
    unsigned handle = 0;
    if (laser_collection_new(&handle)) return 0;
    return handle;
}
