#include <stdbool.h>
#include <stdint.h>

// Rust owns the renderer and its per-pet action clock. Calls stay on the main thread.
typedef struct {
    double t, run, phase, heading, rest, look, gaze, tap;
    uint64_t serial;
    int32_t pet, action;
    bool sleeping;
} AnimalFrame;
void *ac_create(void *metalLayer);
void ac_free(void *engine);
bool ac_draw(void *engine, const AnimalFrame *frame);
double ac_duration(int32_t index);
const char *ac_pet(int32_t index, bool title);
const char *ac_clip(int32_t index, bool title);
void ac_release_string(const char *value);
