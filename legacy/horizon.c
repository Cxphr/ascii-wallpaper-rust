// REPERES : Event Horizon : calcule la lumiere de la scene, puis choisit un caractere et une couleur dans chaque case.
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

static float bell(float distance)
{
    return expf(-distance * distance);
}

static float noise(uint32_t seed)
{
    seed ^= seed >> 16;
    seed *= 0x7feb352du;
    seed ^= seed >> 15;
    seed *= 0x846ca68bu;
    seed ^= seed >> 16;
    return (seed >> 8) * (1.0f / 16777216);
}

typedef struct {
    float disk;
    float lens;
} Light;

typedef struct {
    float spread, side, rim;
    float arch, upper, lower, outer_lens;
    float ring, ring_falloff;
} SampleGeometry;

static SampleGeometry geometry[ASCII_ROWS][ASCII_COLUMNS][4];
static bool geometry_ready;

// REPERES : Calcule les distances et autres valeurs fixes pour une position. Elles peuvent etre reutilisees.
static SampleGeometry prepare_sample(float x, float y)
{
    SampleGeometry fixed = {0};
    float distance = sqrtf(x * x + y * y);
    fixed.rim = smooth(.293f, .312f, distance);
    fixed.spread = .23f + .045f * clamp(fabsf(x));
    fixed.side = .69f + .31f * smooth(-1.06f, .59f, -x);
    if (fabsf(x) < .89f && fabsf(y) < .65f && fixed.rim > 0) {
        fixed.arch = sqrtf(fmaxf(0, 1 - (x * x) / (.89f * .89f)));
        fixed.upper = -.465f * fixed.arch + .035f * x;
        fixed.lower = .357f * fixed.arch + .045f * x;
        fixed.outer_lens = .31f * bell((y - fixed.upper * 1.21f) / .035f);
    }
    fixed.ring = bell((distance - .308f) / .018f);
    fixed.ring_falloff = 1 - .62f * smooth(.01f, .24f, y);
    return fixed;
}

// REPERES : Combine les valeurs fixes avec la phase de l'animation pour obtenir la lumiere actuelle.
static Light sample(float x, float y, float phase, const SampleGeometry *fixed)
{
    float disk = 0;
    /* The vertical wave moves the disk at most .019 units. */
    if (fabsf(y) <= 1.42f * fixed->spread + .020f) {
        float disk_y = (y - .019f * sinf(3 * x + phase)) / fixed->spread;
        float radius = sqrtf(x * x + disk_y * disk_y);
        if (radius > .28f && radius < 1.42f) {
            float angle = atan2f(disk_y, x);
            float spiral = sinf(28 * radius - 4 * angle + phase);
            float strands = sinf(59 * radius + 7 * angle - 2 * phase);
            float knots = sinf(11 * angle + 19 * radius - 3 * phase);
            float grain = .30f + .32f * smooth(-.75f, .94f, spiral)
                         + .26f * smooth(-.52f, .9f, strands)
                         + .15f * smooth(.12f, .96f, knots);
            float outer = 1 - smooth(.61f, 1.40f, radius);
            float inner = smooth(.28f, .40f, radius);
            float hot = bell((radius - .49f) / .14f);
            disk = grain * outer * inner * (1 + .53f * hot) * fixed->side;
            if (y < 0) disk *= fixed->rim * .79f;
        }
    }

    float lens = 0;
    if (fixed->arch > 0) {
        float drift = .012f * sinf(9 * x - phase);
        float upper_grain = .60f + .19f * sinf(19 * x + phase)
                          + .13f * sinf(42 * x - 2 * phase);
        float lower_grain = .68f + .26f * sinf(25 * x + 2 * phase);
        lens = fixed->arch * (.81f * upper_grain * bell((y - fixed->upper - drift) / .055f)
               + fixed->outer_lens
               + .46f * lower_grain * bell((y - fixed->lower + drift) / .042f)) * fixed->rim;
    }

    if (fixed->ring > 0)
        lens += fixed->ring * (.43f + .16f * sinf(15 * x - 11 * y + phase)) * fixed->ring_falloff;
    return (Light){disk, lens};
}

// REPERES : Transforme la luminosite et la chaleur en couleur RGB.
static uint32_t ink(float brightness, float heat)
{
    float t = smooth(.04f, .95f, brightness);
    float white = smooth(.66f, 1, brightness);
    float r = 78 + 176 * t;
    float g = 48 + (92 + 69 * heat) * t;
    float b = 136 + (93 - 103 * heat) * t;
    r += (255 - r) * white;
    g += (248 - g) * white;
    b += (236 - b) * white;
    return ((uint32_t)r << 16) | ((uint32_t)g << 8) | (uint32_t)b;
}

// REPERES : Parcourt la grille et choisit les glyphes a partir de la lumiere de la scene.
void draw_horizon(AsciiCanvas canvas, double seconds)
{
    const char ramp[] = " .,:;-~=+*ox%#@";
    float phase = (float)(seconds / horizon_wallpaper.period) * TAU;
    for (int row = 0; row < ASCII_ROWS; ++row) {
        for (int col = 0; col < ASCII_COLUMNS; ++col) {
            /* Use pixel coordinates so the horizon stays round on rectangular cells. */
            float px = (col + .5f - ASCII_COLUMNS * .555f) * (CELL_WIDTH / 540.f);
            float py = (row + .5f - ASCII_ROWS * .50f) * (CELL_HEIGHT / 540.f);
            float x = .9664f * px - .2571f * py;
            float y = .2571f * px + .9664f * py;
            Light light = {0, 0};
            if (fabsf(x) < 1.45f && fabsf(y) < .72f) {
                SampleGeometry *subsample = geometry[row][col];
                for (int sy = -1; sy <= 1; sy += 2) {
                    for (int sx = -1; sx <= 1; sx += 2) {
                        float sample_x = x + sx * .0037f;
                        float sample_y = y + sy * .0065f;
                        if (!geometry_ready) *subsample = prepare_sample(sample_x, sample_y);
                        Light point = sample(sample_x, sample_y, phase, subsample++);
                        light.disk += point.disk * .25f;
                        light.lens += point.lens * .25f;
                    }
                }
            }
            float brightness = clamp(light.disk + light.lens);
            uint32_t seed = (uint32_t)(row * ASCII_COLUMNS + col);
            int shade = (int)(brightness * (sizeof(ramp) - 2) + noise(seed + 47));
            if (shade > 0) {
                float heat = clamp((.82f * light.disk + .27f * light.lens)
                                   / fmaxf(.01f, brightness));
                canvas[row][col] = (AsciiCell){ramp[shade], ink(brightness, heat)};
            } else if (x * x + y * y > .325f * .325f) {
                float star = noise(seed + 217);
                if (star > .978f) {
                    float twinkle = .5f + .5f * sinf((1 + seed % 3) * phase + star * 31 + seed);
                    unsigned glow = (unsigned)(31 + 37 * twinkle + 68 * smooth(.996f, 1, star));
                    char glyph = star > .999f ? '+' : star > .996f ? ':' : '.';
                    uint32_t color = (glow << 16) | ((glow * 8 / 9) << 8) | (glow + 26);
                    canvas[row][col] = (AsciiCell){glyph, color};
                }
            }
        }
    }
    geometry_ready = true;
}
