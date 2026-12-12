// REPERES : Wild Rose : ce fichier remplit une grille de caracteres. Il ne compile ni n'affiche la fenetre.
#include <math.h>
#include "wallpaper.h"

#define TAU 6.28318530718f

static float clamp(float value)
{
    return fminf(1, fmaxf(0, value));
}

static float smooth(float low, float high, float value)
{
    float t = clamp((value - low) / (high - low));
    return t * t * (3 - 2 * t);
}

// REPERES : Calcule une valeur pseudo-aleatoire stable a partir d'un indice. Les points ne sautent pas au hasard a chaque image.
static float noise(uint32_t value)
{
    value ^= value >> 16;
    value *= 0x7feb352du;
    value ^= value >> 15;
    value *= 0x846ca68bu;
    value ^= value >> 16;
    return (value >> 8) * (1.0f / 16777216);
}

static uint32_t rose_color(float red, float green, float blue)
{
    unsigned r = (unsigned)(clamp(red / 255) * 255 + .5f);
    unsigned g = (unsigned)(clamp(green / 255) * 255 + .5f);
    unsigned b = (unsigned)(clamp(blue / 255) * 255 + .5f);
    return (r << 16) | (g << 8) | b;
}

// REPERES : Protege les bords de l'image avant d'ecrire dans le tableau.
static void put(AsciiCanvas canvas, int row, int column, char glyph, uint32_t ink)
{
    if (row >= 0 && row < ASCII_ROWS && column >= 0 && column < ASCII_COLUMNS)
        canvas[row][column] = (AsciiCell){glyph, ink};
}

// REPERES : Le temps change le vent et la lumiere. Les parties proches se dessinent par-dessus les parties du fond.
void draw_rose(AsciiCanvas canvas, double seconds)
{
    float time = (float)seconds;
    float wind = sinf(time * .86f) + .27f * sinf(time * 1.71f + .6f);
    float sway = .105f * wind;
    float phase = time * .62f;
    const int stem_top = 25, stem_bottom = 71, bloom_row = 22;

    // REPERES : Dessine la tige et ses feuilles. Le symbole d'une feuille se choisit dans cette boucle.
    for (int row = stem_top; row <= stem_bottom; ++row) {
        float t = (float)(row - stem_top) / (stem_bottom - stem_top);
        float x = 122 + sway * t * t * 14;
        float leaf_bend = .48f * sinf(t * 7 + phase) * t;
        int col = (int)(x + leaf_bend);
        float leaf = .5f + .5f * sinf(t * 18 - phase);
        uint32_t green = rose_color(53 + 16 * leaf, 133 + 51 * leaf, 73 + 22 * leaf);
        put(canvas, row, col, '|', green);
        if (row == 36 || row == 47 || row == 59) {
            int direction = row == 47 ? 1 : -1;
            for (int k = 1; k <= 12; ++k) {
                float u = k / 12.0f;
                int leaf_row = row - direction * (int)(2 * u);
                int leaf_col = col + direction * k;
                char glyph = k < 3 ? '-' : k > 9 ? '>' : '~';
                put(canvas, leaf_row, leaf_col, glyph,
                    rose_color(47 + 20 * u, 118 + 54 * u, 65 + 25 * u));
            }
        }
    }

    for (int row = bloom_row; row < stem_top; ++row) {
        float t = (float)(stem_top - row) / (stem_top - bloom_row);
        int col = (int)(122 + sway * t * t * 14);
        put(canvas, row, col, '\\',
            rose_color(67 + 15 * t, 142 + 26 * t, 75 + 15 * t));
    }

    // REPERES : Empile les couches de petales dans la grille.
    for (int layer = 0; layer < 5; ++layer) {
        float radius_x = .30f + layer * .087f;
        float offset = (float)layer * .72f;
        for (int row = -10; row <= 10; ++row) {
            for (int column = -17; column <= 17; ++column) {
                float x = column / 17.0f;
                float y = row / 10.0f;
                float radial = sqrtf(x * x / (radius_x * radius_x)
                                   + y * y / (.18f + layer * .062f)
                                           / (.18f + layer * .062f));
                float angle = atan2f(y, x);
                float ripple = .085f * sinf(5 * angle + offset + phase * .12f);
                float petal_radius = radius_x + ripple;
                if (radial > petal_radius || radial < .18f + layer * .028f) continue;
                float edge = smooth(petal_radius, petal_radius - .20f, radial);
                float fold = .65f + .35f * cosf(4 * angle + offset + .3f);
                float facing = clamp((.79f - y * .28f + .18f * fold) * edge);
                float grain = .90f + .10f * sinf(column * .41f + row * .73f + layer);
                float warmth = clamp((radial - .14f) * 2.4f);
                float r = (114 + 112 * warmth) * (.46f + .54f * facing) * grain;
                float g = (20 + 43 * warmth) * (.43f + .57f * facing) * grain;
                float b = (49 + 58 * warmth) * (.53f + .47f * facing) * grain;
                uint32_t color = rose_color(r, g, b);
                int screen_row = bloom_row + row;
                int screen_col = (int)(122 + sway * 14) + column;
                uint32_t seed = (uint32_t)((row + 10) * 37 + column + 17);
                float edge_strength = noise(seed + (uint32_t)layer * 101);
                float threshold = layer == 0 ? .60f : .80f;
                if (edge_strength > threshold && radial > petal_radius - .14f)
                    continue;
                char glyph = radial < .30f ? (edge_strength > .75f ? '@' : 'o')
                           : edge_strength > .91f ? '@'
                           : facing > .75f ? '#'
                           : facing > .47f ? '*'
                           : facing > .24f ? '+'
                           : ':';
                put(canvas, screen_row, screen_col, glyph, color);
            }
        }
    }

    // REPERES : Ajoute les points lumineux au coeur de la fleur.
    for (int i = 0; i < 78; ++i) {
        float x = noise((uint32_t)i + 201) * 2 - 1;
        float y = noise((uint32_t)i + 739) * 2 - 1;
        if (x * x + y * y > .99f) continue;
        float r = .16f * sqrtf(noise((uint32_t)i + 41));
        float a = i * 2.399963f + phase * .055f;
        int row = bloom_row + (int)(y * 8 + r * 5 * sinf(a));
        int col = (int)(122 + sway * 14 + x * 12 + r * 5 * cosf(a));
        float pollen = .64f + .36f * sinf(a * 3 + phase);
        put(canvas, row, col, i % 5 ? '.' : '*',
            rose_color(255, 151 + 78 * pollen, 75 + 56 * pollen));
    }

    // REPERES : Ajoute les particules autour de la fleur avec un eclat qui varie dans le temps.
    for (int i = 0; i < 135; ++i) {
        float x = noise((uint32_t)i + 5511) * 2 - 1;
        float y = noise((uint32_t)i + 6611) * 2 - 1;
        if (fabsf(x) > .85f || y < -.85f || y > .88f) continue;
        int row = 38 + (int)(y * 31 + .7f * sinf(phase + x * 3 + y * 5));
        int col = 122 + (int)(x * 96 - 2 * wind);
        float glow = .38f + .40f * sinf(phase * 1.3f + i * .77f);
        if (glow < 0) continue;
        put(canvas, row, col, i % 11 == 0 ? '+' : '.', rose_color(103 + 36 * glow,
            131 + 60 * glow, 103 + 38 * glow));
    }
}
