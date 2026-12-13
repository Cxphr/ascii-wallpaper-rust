#include <math.h>
#include "wallpaper.h"

#define TAU 6.28318530718f
#define CELL_ASPECT ((float)CELL_HEIGHT / CELL_WIDTH)

static float clamp(float value)
{
    return fminf(1, fmaxf(0, value));
}

static float noise(uint32_t seed)
{
    seed = (seed ^ (seed >> 16)) * 0x7feb352du;
    seed = (seed ^ (seed >> 15)) * 0x846ca68bu;
    return (seed ^ (seed >> 16)) * (1.0f / 4294967296.0f);
}

static uint32_t color(float red, float green, float blue)
{
    unsigned r = (unsigned)(clamp(red / 255) * 255 + .5f);
    unsigned g = (unsigned)(clamp(green / 255) * 255 + .5f);
    unsigned b = (unsigned)(clamp(blue / 255) * 255 + .5f);
    return (r << 16) | (g << 8) | b;
}

static void put(AsciiCanvas canvas, int x, int y, char glyph, uint32_t ink)
{
    if ((unsigned)x < ASCII_COLUMNS && (unsigned)y < ASCII_ROWS)
        canvas[y][x] = (AsciiCell){glyph, ink};
}

static float stem_center(int row, float phase)
{
    float height = (73 - row) / 47.0f;
    return 125 + (7*cosf(phase) + 2.7f*sinf(2*phase+.8f))*height*height
               - 9*height*(1-height);
}

static void draw_leaf(AsciiCanvas canvas, int row, int side, float phase)
{
    float base = stem_center(row, phase);
    float bend = 1.8f*sinf(phase + row*.18f);
    const int length = row < 60 ? 25 : 20;
    for (int x = 1; x < length; ++x) {
        float t = x / (float)length;
        float arch = sinf(t*TAU*.5f);
        float middle = row - 4.8f*t - (3.0f + bend)*arch;
        float span = 3.0f*arch;
        for (int y = (int)floorf(middle-span); y <= (int)ceilf(middle+span); ++y) {
            float offset = y-middle;
            float edge = 1 - fabsf(offset)/span;
            if (edge < 0) continue;
            bool vein = fabsf(offset) < .50f || (x%4==0 && edge > .32f);
            float light = clamp(.38f + .29f*edge - .16f*offset + .11f*sinf(phase+t*3));
            put(canvas, (int)lroundf(base + side*x), y, vein ? '+' : edge > .42f ? '*' : ':',
                color(32 + 36*light, 67 + 112*light, 76 + 64*light));
        }
    }
}

static void draw_blossom(AsciiCanvas canvas, float center_x, float center_y, float phase)
{
    const float radius = 31;
    float spin = phase;
    float tilt = .80f + .11f*sinf(phase+.6f);
    float skew = .16f*cosf(phase);
    const char ramp[] = ".:-=+*#%@";

    for (int row = 5; row < 49; ++row) {
        for (int col = (int)center_x - 36; col <= (int)center_x + 36; ++col) {
            float y = (row-center_y)*CELL_ASPECT/(radius*tilt);
            float x = (col-center_x)/radius - skew*y;
            float r = sqrtf(x*x+y*y);
            if (r > 1.10f) continue;
            float viewing_angle = atan2f(y, x);
            float angle = viewing_angle - spin;
            float layer_scale = 1.03f;
            float edge = 0, fold = 0, asymmetry = 0;
            bool covered = false;
            for (int layer = 0; layer < 6; ++layer, layer_scale *= .76f) {
                float petals = 4 + (layer+1)%3;
                float petal_angle = angle + layer*.61f + .51f*r;
                float shape = cosf(petals*petal_angle);
                float side = cosf(petal_angle+.7f) + .42f*cosf(2*petal_angle-1.9f);
                float lip = layer_scale*(.86f + .12f*shape + .07f*side);
                if (r > lip) continue;
                covered = true;
                edge = (lip-r)/(layer_scale*.24f+.035f);
                fold = .5f + .5f*sinf(petals*petal_angle + 2.4f*edge);
                asymmetry = side;
            }
            if (!covered) continue;

            float rim = clamp(1 - 1.9f*edge);
            float front_light = .53f - .18f*x - .19f*y;
            float shade = clamp(front_light + .20f*asymmetry + .18f*fold + .26f*rim);
            float texture = .89f + .11f*noise((uint32_t)(row*ASCII_COLUMNS+col+470));
            float ink = clamp((.23f + .57f*shade + .20f*rim)*texture);
            int glyph = (int)(ink*(sizeof ramp-2));
            put(canvas, col, row, ramp[glyph],
                color(91 + 149*ink + 24*rim, 18 + 59*ink + 57*rim, 52 + 105*ink + 41*rim));
        }
    }
}

void draw_rose_rotating(AsciiCanvas canvas, double seconds)
{
    float phase = (float)(seconds * (TAU / 10.0));
    float center_x = stem_center(26, phase);
    float center_y = 24 + 1.8f*sinf(phase+.6f);
    for (unsigned i = 0; i < 108; ++i) {
        float x = noise(i+311), y = noise(i+611);
        float drift = phase + noise(i+941)*TAU;
        float glint = .5f + .5f*sinf(2*phase+i*.69f);
        int col = 18 + (int)(x*203 + 9*cosf(drift));
        int row = 5 + (int)(y*66 + 3*sinf(drift));
        if (glint > .14f)
            put(canvas,col,row,glint > .94f && i%7==0 ? '+' : '.',
                color(45 + 49*glint, 51 + 33*glint, 77 + 53*glint));
    }
    draw_leaf(canvas, 47, 1, phase);
    draw_leaf(canvas, 58, -1, phase);
    draw_leaf(canvas, 66, 1, phase);
    for (int row = 26; row <= 73; ++row) {
        float x = stem_center(row, phase);
        float light = .6f + .4f*cosf(row*.31f - phase);
        int col = (int)lroundf(x);
        put(canvas,col,row,'|',color(55+32*light,115+54*light,97+39*light));
        if (row < 71)
            put(canvas,col-1,row,':',color(32,80+21*light,73));
    }
    draw_blossom(canvas, center_x, center_y, phase);
}
