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

typedef struct {
    double x, y, angle, distance, dt, food_x, food_y, bite;
    int32_t clip, mode;
    bool visible;
} Guide;
void ac_mode(void *engine, int32_t mode);
Guide ac_guide(void *engine, AnimalFrame *pose, double x, double y,
               double mx, double my, double left, double top, double width, double height, double scale);
const char *ac_food(int32_t pet);
uint32_t ac_call(int32_t pet, bool up, const uint8_t **out);
