// Minimal pthread stand-in for the few SDL primitives the OPL library uses.
#ifndef REDUX_SDL_SHIM_H
#define REDUX_SDL_SHIM_H

#include <pthread.h>
#include <stdlib.h>

typedef pthread_mutex_t SDL_mutex;
typedef pthread_cond_t SDL_cond;

static inline SDL_mutex *SDL_CreateMutex(void)
{
    SDL_mutex *m = malloc(sizeof(*m));
    pthread_mutex_init(m, NULL);
    return m;
}
static inline void SDL_DestroyMutex(SDL_mutex *m) { pthread_mutex_destroy(m); free(m); }
static inline void SDL_LockMutex(SDL_mutex *m) { pthread_mutex_lock(m); }
static inline void SDL_UnlockMutex(SDL_mutex *m) { pthread_mutex_unlock(m); }

static inline SDL_cond *SDL_CreateCond(void)
{
    SDL_cond *c = malloc(sizeof(*c));
    pthread_cond_init(c, NULL);
    return c;
}
static inline void SDL_DestroyCond(SDL_cond *c) { pthread_cond_destroy(c); free(c); }
static inline void SDL_CondSignal(SDL_cond *c) { pthread_cond_signal(c); }
static inline void SDL_CondWait(SDL_cond *c, SDL_mutex *m) { pthread_cond_wait(c, m); }

#endif
