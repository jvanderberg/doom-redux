#include "compat.h"

#include <stdlib.h>

void I_Error(char *error, ...);

void *I_Realloc(void *ptr, size_t size)
{
    void *out = realloc(ptr, size);
    if (size != 0 && out == NULL)
        I_Error("I_Realloc: failed on reallocation of %zu bytes", size);
    return out;
}

FILE *M_fopen(const char *filename, const char *mode) { return fopen(filename, mode); }
int M_remove(const char *path) { return remove(path); }
