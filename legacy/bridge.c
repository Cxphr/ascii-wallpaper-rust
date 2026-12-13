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

void draw_rose_rotating(AsciiCanvas, double);
void draw_art_creation_of_adam(AsciiCanvas, double);
void draw_art_starry_night(AsciiCanvas, double);

void curated_capture_cells(int id, double time, uint32_t *out)
{
    AsciiCanvas canvas = {0};
    if (id == 0) draw_rose_rotating(canvas, time);
    else if (id == 1) draw_art_creation_of_adam(canvas, time);
    else draw_art_starry_night(canvas, time);
    for (int row = 0; row < ASCII_ROWS; ++row) {
        for (int col = 0; col < ASCII_COLUMNS; ++col) {
            AsciiCell item = canvas[row][col];
            unsigned char glyph = (unsigned char)item.glyph;
            out[row * ASCII_COLUMNS + col] = glyph > 32 && glyph <= 126 ?
                ((item.ink & 0xffffffu) << 8) | glyph : 32u;
        }
    }
}
