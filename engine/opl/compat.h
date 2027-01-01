// Helpers the OPL player expects from Chocolate Doom that doomgeneric lacks.
#ifndef REDUX_OPL_COMPAT_H
#define REDUX_OPL_COMPAT_H

#include <stddef.h>
#include <stdint.h>
#include <stdio.h>

void *I_Realloc(void *ptr, size_t size);
FILE *M_fopen(const char *filename, const char *mode);
int M_remove(const char *path);

// MIDI files are big endian; every supported host is little endian.
#define SDL_SwapBE16(x) __builtin_bswap16((uint16_t) (x))
#define SDL_SwapBE32(x) __builtin_bswap32((uint32_t) (x))

#endif
