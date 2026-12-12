// REPERES : Adaptateur : branche Bloom sur le lecteur commun sans reprendre son lecteur autonome.
#include <stddef.h>
#include "wallpaper.h"

/* Compile the original scene with its window code disabled. */
#define EXPORT
#define main bloom_original_export
#include "Bloom.c"
#undef main
#undef EXPORT

typedef char bloom_canvas_must_match_engine[
    (W == (int)FRAME_WIDTH && H == (int)FRAME_HEIGHT &&
     NX == (int)ASCII_COLUMNS && NY == (int)ASCII_ROWS) ? 1 : -1];

// REPERES : Prepare les ressources du dessinateur Bloom a son premier usage.
static bool bloom_initialize(void)
{
    static bool ready;
    if (!ready) {
        makeFont();
        ready = true;
    }
    return ready;
}

// REPERES : Transmet le temps du lecteur au moteur de Bloom pour produire une image.
static void bloom_render(double seconds)
{
    frame((float)seconds);
}

static const uint32_t *bloom_pixels(void)
{
    return screen;
}

// REPERES : Recopie une rangee de caracteres pour l'export texte.
static void bloom_text_row(int row, char out[ASCII_COLUMNS])
{
    memcpy(out, letters[row], ASCII_COLUMNS);
}

const Wallpaper bloom_wallpaper = {
    L"ASCII Bloom", PERIOD, 0x04030a, bloom_initialize, bloom_render,
    bloom_pixels, bloom_text_row
};

void preserved_bloom_cells(uint32_t *out) { memcpy(out,captured_cells,sizeof captured_cells); }
void preserved_bloom_masks(unsigned char *out) { memcpy(out,mask,sizeof mask); }
