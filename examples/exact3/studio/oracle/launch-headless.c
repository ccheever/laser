// Optional CHROME executable for shared hosts. Preserve the debug pipe,
// profile and all other arguments from the original session helper.
#include <stdio.h>
#include <stdlib.h>
#include <unistd.h>

int main(int argc, char **argv) {
    char *browser = getenv("STUDIO_HEADLESS");
    if (!browser || !*browser) {
        fputs("Set STUDIO_HEADLESS to the Chromium headless executable\n", stderr);
        return 2;
    }
    char **args = calloc((size_t)argc + 8, sizeof(*args));
    if (!args) return 1;
    int i = 0;
    args[i++] = browser;
    args[i++] = "--disable-gpu";
    args[i++] = "--in-process-gpu";
    args[i++] = "--disable-extensions";
    args[i++] = "--disable-component-update";
    args[i++] = "--disable-breakpad";
    args[i++] = "--disable-sync";
    args[i++] = "--no-default-browser-check";
    for (int k = 1; k < argc; k++) args[i++] = argv[k];
    execv(browser, args);
    perror("execv");
    return 127;
}
