// REPERES : Pont entre une grille ASCII (caracteres et couleurs) et une image BGRA pour les fenetres Windows.
#include <windows.h>
#include <string.h>
#include "wallpaper.h"

// REPERES : Un masque contient la force de l'encre de chaque pixel d'un caractere.
static unsigned char masks[127][CELL_HEIGHT][CELL_WIDTH];
static AsciiCanvas canvas;
static uint32_t screen[FRAME_WIDTH * FRAME_HEIGHT];
static bool font_ready;

// REPERES : Construit les masques des glyphes une seule fois. Les images suivantes reutilisent ces masques.
static bool initialize(void)
{
    if (font_ready) return true;

    HDC dc = CreateCompatibleDC(NULL);
    if (!dc) return false;

    BITMAPINFO info = {0};
    info.bmiHeader.biSize = sizeof(BITMAPINFOHEADER);
    info.bmiHeader.biWidth = CELL_WIDTH;
    info.bmiHeader.biHeight = -CELL_HEIGHT;
    info.bmiHeader.biPlanes = 1;
    info.bmiHeader.biBitCount = 32;
    uint32_t *bits = NULL;
    HBITMAP bitmap = CreateDIBSection(dc, &info, DIB_RGB_COLORS, (void **)&bits, NULL, 0);
    HFONT font = CreateFontW(-14, CELL_WIDTH, 0, 0, FW_BOLD, FALSE, FALSE, FALSE,
                             ANSI_CHARSET, OUT_DEFAULT_PRECIS, CLIP_DEFAULT_PRECIS,
                             ANTIALIASED_QUALITY, FIXED_PITCH, L"Consolas");
    if (bitmap && font) {
        HGDIOBJ old_bitmap = SelectObject(dc, bitmap);
        HGDIOBJ old_font = SelectObject(dc, font);
        TEXTMETRICW metrics;
        SetTextColor(dc, RGB(255, 255, 255));
        SetBkColor(dc, RGB(0, 0, 0));
        SetBkMode(dc, OPAQUE);
        if (old_bitmap && old_font && GetTextMetricsW(dc, &metrics)) {
            RECT bounds = {0, 0, CELL_WIDTH, CELL_HEIGHT};
            for (wchar_t glyph = '!'; glyph <= '~'; ++glyph) {
                ExtTextOutW(dc, 0, (CELL_HEIGHT - metrics.tmHeight) / 2,
                            ETO_OPAQUE | ETO_CLIPPED, &bounds, &glyph, 1, NULL);
                GdiFlush();
                for (int y = 0; y < CELL_HEIGHT; ++y)
                    for (int x = 0; x < CELL_WIDTH; ++x)
                        masks[glyph][y][x] = (unsigned char)bits[y * CELL_WIDTH + x];
            }
            font_ready = true;
        }
        if (old_font) SelectObject(dc, old_font);
        if (old_bitmap) SelectObject(dc, old_bitmap);
    }
    if (font) DeleteObject(font);
    if (bitmap) DeleteObject(bitmap);
    DeleteDC(dc);
    return font_ready;
}

// REPERES : Melange la couleur du caractere et celle du fond selon la couverture du pixel (0 a 255).
static unsigned blend(unsigned ink, unsigned paper, unsigned alpha)
{
    return (ink * alpha + paper * (255 - alpha) + 127) / 255;
}

// REPERES : Efface la grille, dessine Event Horizon, puis traduit chaque case en bloc de pixels.
static void render(double seconds)
{
    memset(canvas, 0, sizeof(canvas));
    draw_horizon(canvas, seconds);

    const uint32_t background = horizon_wallpaper.background;
    const unsigned paper_r = (background >> 16) & 255;
    const unsigned paper_g = (background >> 8) & 255;
    const unsigned paper_b = background & 255;
    const int top = (FRAME_HEIGHT - ASCII_ROWS * CELL_HEIGHT) / 2;
    for (int i = 0; i < FRAME_WIDTH * FRAME_HEIGHT; ++i)
        screen[i] = 0xff000000u | background;

    for (int row = 0; row < ASCII_ROWS; ++row) {
        for (int col = 0; col < ASCII_COLUMNS; ++col) {
            AsciiCell cell = canvas[row][col];
            unsigned glyph = (unsigned char)cell.glyph;
            if (glyph < '!' || glyph > '~') continue;

            const unsigned r = (cell.ink >> 16) & 255;
            const unsigned g = (cell.ink >> 8) & 255;
            const unsigned b = cell.ink & 255;
            for (int y = 0; y < CELL_HEIGHT; ++y) {
                uint32_t *out = screen + (top + row * CELL_HEIGHT + y) * FRAME_WIDTH
                                + col * CELL_WIDTH;
                for (int x = 0; x < CELL_WIDTH; ++x) {
                    unsigned alpha = masks[glyph][y][x];
                    if (alpha)
                        out[x] = 0xff000000u | (blend(r, paper_r, alpha) << 16)
                               | (blend(g, paper_g, alpha) << 8) | blend(b, paper_b, alpha);
                }
            }
        }
    }
}

// REPERES : Fait la meme conversion pour Wild Rose, avec le dessin et le fond de cette scene.
static void rose_render(double seconds)
{
    memset(canvas, 0, sizeof(canvas));
    draw_rose(canvas, seconds);

    const uint32_t background = rose_wallpaper.background;
    const unsigned paper_r = (background >> 16) & 255;
    const unsigned paper_g = (background >> 8) & 255;
    const unsigned paper_b = background & 255;
    const int top = (FRAME_HEIGHT - ASCII_ROWS * CELL_HEIGHT) / 2;
    for (int i = 0; i < FRAME_WIDTH * FRAME_HEIGHT; ++i)
        screen[i] = 0xff000000u | background;

    for (int row = 0; row < ASCII_ROWS; ++row) {
        for (int col = 0; col < ASCII_COLUMNS; ++col) {
            AsciiCell cell = canvas[row][col];
            unsigned glyph = (unsigned char)cell.glyph;
            if (glyph < '!' || glyph > '~') continue;
            unsigned r = (cell.ink >> 16) & 255;
            unsigned g = (cell.ink >> 8) & 255;
            unsigned b = cell.ink & 255;
            for (int y = 0; y < CELL_HEIGHT; ++y) {
                uint32_t *out = screen + (top + row * CELL_HEIGHT + y) * FRAME_WIDTH
                                + col * CELL_WIDTH;
                for (int x = 0; x < CELL_WIDTH; ++x) {
                    unsigned alpha = masks[glyph][y][x];
                    if (alpha)
                        out[x] = 0xff000000u | (blend(r, paper_r, alpha) << 16)
                               | (blend(g, paper_g, alpha) << 8) | blend(b, paper_b, alpha);
                }
            }
        }
    }
}

// REPERES : Expose le tampon que le lecteur peut afficher, sans en faire une copie.
static const uint32_t *pixels(void)
{
    return screen;
}

// REPERES : Pour l'export texte, lit uniquement les caracteres de la ligne, sans les couleurs.
static void text_row(int row, char out[ASCII_COLUMNS])
{
    for (int col = 0; col < ASCII_COLUMNS; ++col) {
        char glyph = canvas[row][col].glyph;
        out[col] = glyph >= ' ' && glyph <= '~' ? glyph : ' ';
    }
}

static void rose_text_row(int row, char out[ASCII_COLUMNS])
{
    for (int col = 0; col < ASCII_COLUMNS; ++col) {
        char glyph = canvas[row][col].glyph;
        out[col] = glyph >= ' ' && glyph <= '~' ? glyph : ' ';
    }
}

const Wallpaper horizon_wallpaper = {
    L"ASCII Event Horizon", 18, 0x070610, initialize, render, pixels, text_row
};

// REPERES : Fiche de Wild Rose : nom, duree de boucle, fond et operations disponibles.
const Wallpaper rose_wallpaper = {
    L"Wild Rose", 10, 0x07100d, initialize, rose_render, pixels, rose_text_row
};

void preserved_horizon_cells(uint32_t *out) {
    for (int i=0;i<ASCII_ROWS*ASCII_COLUMNS;++i) {
        AsciiCell cell=canvas[i/ASCII_COLUMNS][i%ASCII_COLUMNS];
        out[i]=(cell.glyph>32 && cell.glyph<=126)?(cell.ink<<8)|(unsigned char)cell.glyph:32;
    }
}
