#include "wallpaper.h"

static const Wallpaper *scene(int id) {
    return id == 1 ? &bloom_wallpaper : &horizon_wallpaper;
}
int preserved_initialize(int id) { return scene(id)->initialize(); }
const uint32_t *preserved_render(int id, double seconds) {
    scene(id)->render(seconds);
    return scene(id)->pixels();
}
void preserved_row(int id, int row, char *out) { scene(id)->text_row(row, out); }
void preserved_bloom_cells(uint32_t *out);
void preserved_horizon_cells(uint32_t *out);
void preserved_capture_cells(int id,uint32_t *out) {
    if (id==1) preserved_bloom_cells(out); else preserved_horizon_cells(out);
}
