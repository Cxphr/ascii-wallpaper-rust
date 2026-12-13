/* Two hands reach toward a blue C badge. Loop: 12 seconds. */
#include "wallpaper.h"
#include <math.h>
#include <stdlib.h>
#include <string.h>
#define TAU 6.283185307179586
typedef struct { int x, y; } Point;
static void dot(AsciiCanvas c,int x,int y,char ch,uint32_t ink)
{
    if ((unsigned)x<ASCII_COLUMNS && (unsigned)y<ASCII_ROWS)
        c[y][x]=(AsciiCell){ch,ink};
}
static void stroke(AsciiCanvas c, int x, int y, int ex, int ey, char ch, uint32_t ink)
{
    int dx=abs(ex-x),dy=-abs(ey-y),sx=x<ex?1:-1,sy=y<ey?1:-1,e=dx+dy;
    for (;;) {
        dot(c,x,y,ch,ink);
        if(x==ex && y==ey) break;
        int q=2*e;
        if(q>=dy){e+=dy;x+=sx;}
        if(q<=dx){e+=dx;y+=sy;}
    }
}

static uint32_t mix(uint32_t n)
{
    n=(n^(n>>16))*0x7feb352du;
    n=(n^(n>>15))*0x846ca68bu;
    return n^(n>>16);
}

static void draw_hand(AsciiCanvas c, const Point *outline, size_t count, int shift,
                      double phase, uint32_t light, uint32_t dark, uint32_t rim)
{
    int x0=ASCII_COLUMNS-1,x1=0,y0=ASCII_ROWS-1,y1=0;
    for (size_t i=0;i<count;++i) {
        if(outline[i].x<x0)x0=outline[i].x;
        if(outline[i].x>x1)x1=outline[i].x;
        if(outline[i].y<y0)y0=outline[i].y;
        if(outline[i].y>y1)y1=outline[i].y;
    }
    const char texture[] = ".:+=#";
    int sweep = (int)(24 * sin(phase));
    for(int y=y0;y<=y1;++y) for(int x=x0;x<=x1;++x){
        bool inside=false;
        for(size_t i=0,j=count-1;i<count;j=i++){
            Point u = outline[i], v = outline[j];
            if((u.y>y)!=(v.y>y) &&
                x < u.x+(double)(v.x-u.x)*(y-u.y)/(v.y-u.y)) inside=!inside;
        }
        if(inside){
            uint32_t grain = mix((uint32_t)(x + ASCII_COLUMNS*y));
            bool scan = (x + 2*y + sweep) % 21 < 4;
            dot(c, x + shift, y, scan ? '+' : texture[grain % (sizeof texture - 1)],
                scan ? rim : grain % 9 > 5 ? light : dark);
        }
    }
    for (size_t i = 0, j = count - 1; i < count; j = i++)
        stroke(c, outline[j].x + shift, outline[j].y, outline[i].x + shift, outline[i].y,
               '.', rim);
}

static void draw_c_badge(AsciiCanvas c, double center_y, double phase)
{
    /* Familiar C-language badge: a point-up hexagon, faceted blue field and an open white ring. */
    const double radius = 22;
    const double center_x = 121;
    for (int y = (int)center_y - 14; y <= (int)center_y + 14; ++y) {
        for (int x = (int)center_x - 21; x <= (int)center_x + 21; ++x) {
            double u = (x-center_x)/radius;
            double v = (y-center_y)*CELL_HEIGHT/(radius*CELL_WIDTH);
            double boundary = fmax(fabs(u) / .8660254, fabs(v) + fabs(u) / 1.7320508);
            if (boundary > 1.03) continue;
            if (boundary > .94) {
                dot(c, x, y, '+', 0x89caff);
                continue;
            }
            uint32_t blue = v < .15*u ? 0x6ca8df : u < 0 ? 0x337bbf : 0x154b91;
            double r2 = u*u + v*v;
            bool mark = r2 > .31*.31 && r2 < .66*.66 && u < 1.53*fabs(v);
            if (mark) {
                dot(c, x, y, '#', v < 0 ? 0xf2fbff : 0xd9ebfc);
            } else {
                bool reflected = fabs(v - .57*sin(phase) + .25*u) < .04;
                dot(c, x, y, reflected ? '#' : (v < .15*u ? '*' : '+'), blue);
            }
        }
    }
}

void draw_art_creation_of_adam(AsciiCanvas c,double seconds)
{
    double phase = seconds * (TAU / 12);
    double badge_y = 36 + 2.0 * sin(phase + .45);
    int reach = (int)lround(4 + 3.8*sin(phase));
    static const Point left[] = {
        {-10,62},{27,51},{52,41},{66,36},{75,37},{84,34},{91,35},{94,36},{90,38},
        {80,40},{75,44},{76,49},{73,50},{68,48},{62,48},{42,55},{15,69},{-10,76}
    };
    static const Point right[] = {
        {252,17},{216,21},{188,27},{170,30},{158,29},{151,32},{148,34},{151,36},
        {159,34},{165,35},{161,40},{162,43},{168,45},{172,41},{171,37},{180,39},
        {211,33},{252,27}
    };
    for (unsigned i = 0; i < 205; ++i) {
        uint32_t seed = mix(i + 211);
        int x = seed % ASCII_COLUMNS, y = (seed >> 16) % ASCII_ROWS;
        double glint = sin(phase * (1 + i%3) + i*.37);
        dot(c, x, y, glint > .93 ? '+' : '.', glint > .93 ? 0x9877d2 : 0x665044);
    }

    draw_hand(c, left, sizeof left/sizeof *left, reach, phase, 0xdcb287, 0x966259, 0xf2c59e);
    draw_hand(c, right, sizeof right/sizeof *right, -reach, -phase, 0xe9c79d, 0xab7569, 0xf6d9a8);
    for (int i = 0; i < 70; ++i) {
        double angle = phase + i*TAU/70;
        double orbit = 29 + 3*sin(angle*3 + phase);
        int x = 121 + (int)lround(orbit*cos(angle));
        int y = (int)lround(badge_y + orbit*.56*sin(angle));
        dot(c, x, y, i%9 == 0 ? '*' : '.', i%9 == 0 ? 0xe2c2ff : 0x9877d2);
    }
    draw_c_badge(c, badge_y, phase);
}
