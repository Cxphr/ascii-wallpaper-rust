/* A rotating night sky over a quiet village. Loop: 12 seconds. */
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

static void draw_star(AsciiCanvas c, int center_x, int center_y, double radius, double glow)
{
    int size = (int)ceil(radius);
    double radius2 = radius*radius;
    for (int y = -size; y <= size; ++y) {
        for (int x = -size; x <= size; ++x) {
            double d = (x*x + 3.0625*y*y) / radius2;
            if (d > 1) continue;
            if (d > .62) {
                if ((x*x+y*y)%3)
                    dot(c, center_x+x, center_y+y, '.', 0x747752);
            } else if (d > .25) {
                dot(c, center_x+x, center_y+y, ':', glow > .54 ? 0xd5aa55 : 0x747752);
            } else {
                dot(c, center_x+x, center_y+y, d > .045 ? '+' : '*',
                    glow > .45 ? 0xffe9a1 : 0xd5aa55);
            }
        }
    }
}

static void poly(AsciiCanvas c,const Point *v,size_t n,const char *texture,uint32_t light,uint32_t dark)
{
    int x0=ASCII_COLUMNS-1,x1=0,y0=ASCII_ROWS-1,y1=0;
    for (size_t i=0;i<n;++i) {
        if(v[i].x<x0)x0=v[i].x;
        if(v[i].x>x1)x1=v[i].x;
        if(v[i].y<y0)y0=v[i].y;
        if(v[i].y>y1)y1=v[i].y;
    }
    int len=(int)strlen(texture);
    for(int y=y0;y<=y1;++y) for(int x=x0;x<=x1;++x){
        bool inside=false;
        for(size_t i=0,j=n-1;i<n;j=i++){
            if((v[i].y>y)!=(v[j].y>y) &&
                x < v[i].x+(double)(v[j].x-v[i].x)*(y-v[i].y)/(v[j].y-v[i].y)) inside=!inside;
        }
        if(inside){
            int grain=(17*x+31*y+7*(x/5))%23;
            uint32_t ink=grain+y%6<11?dark:light;
            dot(c,x,y,texture[grain%len],ink);
        }
    }
}
void draw_art_starry_night(AsciiCanvas c,double seconds)
{
    double phase = seconds * TAU / 12;
    static const Point tree[] = {
        {11,76},{18,63},{22,59},{20,51},{26,42},{28,29},{31,19},{35,11},{36,27},
        {41,35},{43,46},{46,49},{45,54},{53,67},{56,76}
    };
    for (int j = 0; j < 15; ++j) {
        for (int x = 0; x < ASCII_COLUMNS; ++x) {
            double wind = x*.029 + j*.34 - phase;
            int y = 6 + 3*j + (int)lround(5.5*sin(wind) + 2.5*sin(x*.072-j*.24+2*phase));
            uint32_t seed = mix((uint32_t)(x+j*ASCII_COLUMNS));
            if (seed%11 < 9) {
                bool crest = sin(x*.067 + j*.55 - 2*phase) > .65;
                dot(c, x, y, crest ? '~' : seed%4 ? '-' : '.',
                    crest ? 0x4b85aa : 0x335981);
            }
        }
    }
    double swirl_x = 133 + 9*sin(phase);
    double swirl_y = 29 + 3*cos(phase);
    for (int j = 0; j < 7; ++j) {
        Point previous = {0,0};
        for (int i = 0; i < 170; ++i) {
            double t = i*.044;
            double radius = 2 + t*(5.4+j*.47);
            double angle = t - phase + j*.10;
            Point point = {(int)lround(swirl_x + radius*cos(angle)),
                (int)lround(swirl_y + .38*radius*sin(angle))};
            double shimmer = sin(1.4*t + 2*phase + j*.35);
            uint32_t ink = shimmer > .5 ? 0xa9bcbc : j%2 ? 0x5ca0b9 : 0x649ec1;
            if (i) stroke(c, previous.x, previous.y, point.x, point.y, j%2 ? '~' : '-', ink);
            previous = point;
        }
    }
    for (unsigned i = 0; i < 85; ++i) {
        uint32_t seed = mix(i+4601);
        int x = (int)(seed%ASCII_COLUMNS);
        int y = (int)((seed>>16)%52);
        double glow = sin(phase*(1+i%3) + i*.37);
        if (glow > -.55)
            dot(c,x,y,glow > .9 ? '+' : '.',glow > .9 ? 0xffe9a1 : 0x4b85aa);
    }
    static const Point stars[] = {
        {61,18},{81,11},{94,30},{114,9},{141,16},{165,10},{177,25},{194,15},
        {203,35},{225,11},{24,9},{74,42}
    };
    for (size_t i = 0; i < sizeof stars/sizeof *stars; ++i) {
        double glint = .52 + .48*sin(phase*(1+i%2) + i*1.71);
        int x = stars[i].x + (int)lround(2*sin(phase+i));
        int y = stars[i].y + (int)lround(cos(phase+i));
        draw_star(c, x, y, (i == 9 ? 9.0 : 3.0+i%3) + 2.5*glint, glint);
    }

    for (int x = 0; x < ASCII_COLUMNS; ++x) {
        int ridge = 58 + (int)lround(2*sin(x*.049) + 3*cos(x*.021+.8));
        for (int y = ridge; y < ASCII_ROWS; ++y) {
            uint32_t seed = mix((uint32_t)(x+y*ASCII_COLUMNS));
            if (y == ridge || seed%4 == 0)
                dot(c,x,y,y == ridge ? '-' : '.',y == ridge ? 0x335981 : 0x1c395e);
        }
    }
    for (int i = 0; i < 12; ++i) {
        int x = 61+i*14, width = 7+i%4, y = 62+i%5;
        int roof = y-7-i%2;
        stroke(c, x, y-4, x+width/2, roof, '/', 0x6095a6);
        stroke(c, x+width/2, roof, x+width, y-4, '\\', 0x6095a6);
        for (int row = y-4; row <= y; ++row)
            stroke(c, x+1, row, x+width-1, row, ':', 0x1c395e);
        double lit = sin(phase + i*1.57);
        dot(c, x+3, y-2, '+', lit > .1 ? 0xf1b868 : 0x6095a6);
    }
    stroke(c,164,62,164,49,'|',0xa9bcbc);
    poly(c,tree,sizeof tree/sizeof *tree,".:##",0x33594e,0x1c363b);
}
