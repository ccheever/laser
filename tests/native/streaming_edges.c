/* Runtime fixture: the generated preamble supplies the same reader used by Laser. */
#include <assert.h>
#include <signal.h>
int main(int argc, char **argv) {
    (void)argc;
    lsr_buf root = lsr_buf_lit(argv[1], strlen(argv[1]));
    lsr_host_result d = lsr_read_dir(&root);
    assert(d.error < 0);
    lsr_buf name = lsr_buf_lit("mutable", 7);
    lsr_file_result opened = lsr_file_open(&d.dir, &name);
    assert(opened.host.error < 0);
    lsr_read_file *file = opened.file;
    lsr_file_result r = lsr_file_line(&file);
    assert(r.some && r.host.value.len == 3); drop_buf(&r.host.value);
    r = lsr_file_line(&file); assert(!r.some);
    int writer = openat(d.dir->fd, "mutable", O_WRONLY | O_APPEND);
    assert(write(writer, "\ntwo\n", 5) == 5); close(writer);
    r = lsr_file_line(&file); assert(r.some && r.host.value.len == 0);
    r = lsr_file_line(&file); assert(r.some && r.host.value.len == 3);
    assert(!memcmp(buf_data(&r.host.value), "two", 3)); drop_buf(&r.host.value);
    drop_lsr_read_file(&file);

    /* Force EIO without depending on /proc, then keep a real resource open. */
    lsr_read_file broken = { .rc = 1, .fd = dup(d.dir->fd) };
    file = &broken;
    r = lsr_file_read(&file, 1); assert(r.host.error >= 0); drop_buf(&r.host.message);
    r = lsr_file_read(&file, 0); assert(r.host.error < 0 && r.host.value.len == 0);
    lsr_close_file(&file);

    /* A complete line in a short read must return with the writer still open. */
    int fds[2]; assert(pipe(fds) == 0);
    lsr_read_file pipe_file = { .rc = 1, .fd = fds[0] };
    file = &pipe_file;
    assert(write(fds[1], "x\n", 2) == 2);
    alarm(2);
    r = lsr_file_line(&file);
    assert(r.some && r.host.value.len == 1 && buf_data(&r.host.value)[0] == 'x');
    drop_buf(&r.host.value); lsr_close_file(&file); close(fds[1]); alarm(0);
    drop_buf(&name); name = lsr_buf_lit("fifo", 4);
    alarm(2); r = lsr_file_open(&d.dir, &name); alarm(0);
    assert(r.host.error == 5); drop_buf(&r.host.message);
    drop_buf(&name); drop_buf(&root); drop_lsr_dir(&d.dir);
    puts("edges");
}
