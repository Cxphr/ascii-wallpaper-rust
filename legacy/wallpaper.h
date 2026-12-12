#ifndef WALLPAPER_H
#define WALLPAPER_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

enum {
    FRAME_WIDTH = 1920,
    FRAME_HEIGHT = 1080,
    CELL_WIDTH = 8,
    CELL_HEIGHT = 14,
    ASCII_COLUMNS = FRAME_WIDTH / CELL_WIDTH,
    ASCII_ROWS = FRAME_HEIGHT / CELL_HEIGHT
};

typedef struct {
    char glyph;
    uint32_t ink; /* 0xRRGGBB */
} AsciiCell;

typedef AsciiCell AsciiCanvas[ASCII_ROWS][ASCII_COLUMNS];

/* Add custom scenes by drawing printable ASCII into the canvas. */
void draw_horizon(AsciiCanvas canvas, double seconds);
void draw_rose(AsciiCanvas canvas, double seconds);

typedef struct {
    const wchar_t *title;
    double period;
    uint32_t background;
    bool (*initialize)(void);
    void (*render)(double seconds);
    const uint32_t *(*pixels)(void); /* Top-down BGRA */
    void (*text_row)(int row, char out[ASCII_COLUMNS]);
} Wallpaper;

extern const Wallpaper horizon_wallpaper;
extern const Wallpaper bloom_wallpaper;
extern const Wallpaper rose_wallpaper;

#endif
