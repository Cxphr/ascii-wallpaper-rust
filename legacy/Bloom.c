// REPERES : Bloom : verifie d'abord frame() pour comprendre le trajet d'une image. Le reste contient le dessin et un lecteur autonome.
/*
 * ASCII Bloom | 1920 x 1080 | Windows, MinGW C99
 *   gcc -O3 -ffast-math -std=c99 Bloom.c -o Bloom.exe -mwindows -lgdi32 -lm
 *   Space pauses. R restarts. Esc quits.
 *
 * For video, add -DEXPORT and omit -mwindows. In cmd.exe:
 *   Bloom 30 | ffmpeg -f rawvideo -pix_fmt bgra -s 1920x1080 -r 30 -i - -pix_fmt yuv420p Bloom.mp4
 * The renderer accepts FPS, start time in seconds, and frame count.
 * Pass "text" as the fourth argument for plain ASCII output.
 */
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#ifdef _WIN32
# include <windows.h>
# include <fcntl.h>
# include <io.h>
#endif

#define CANVAS 540
#define TAU 6.28318530718f
#define PERIOD 16.0f
#define SCALE (0.413f*CANVAS)

typedef struct { float x,y,z; } Vec;
typedef struct { Vec p,c; float u,v; } Vertex;
static uint32_t pixels[CANVAS*CANVAS];
static float depth[CANVAS*CANVAS];
static float origin, phase, bloom;
static int currentLayer;
static Vec vec(float x,float y,float z) { return (Vec){x,y,z}; }
static Vec add(Vec a,Vec b) { return vec(a.x+b.x,a.y+b.y,a.z+b.z); }
static Vec mul(Vec a,float s) { return vec(a.x*s,a.y*s,a.z*s); }
static Vec sub(Vec a,Vec b) { return add(a,mul(b,-1)); }
static Vec mix(Vec a,Vec b,float t) { return add(a,mul(sub(b,a),t)); }
static float dot(Vec a,Vec b) { return a.x*b.x+a.y*b.y+a.z*b.z; }
static Vec cross(Vec a,Vec b) {
    return vec(a.y*b.z-a.z*b.y,a.z*b.x-a.x*b.z,a.x*b.y-a.y*b.x);
}
static Vec unit(Vec a) { return mul(a,1/sqrtf(dot(a,a)+1e-16f)); }
static float sat(float x) { return x<0?0:x>1?1:x; }
static float sq(float x) { return x*x; }
static float ease(float a,float b,float x) {
    float t=sat((x-a)/(b-a));
    return t*t*(3-2*t);
}
static unsigned channel(float x) { return x<0?0:x>255?255:(unsigned)(x+.5f); }
static uint32_t rgb(Vec c) {
    return 0xff000000u | (channel(c.x)<<16) | (channel(c.y)<<8) | channel(c.z);
}
static Vec unpack(uint32_t c) { return vec((c>>16)&255,(c>>8)&255,c&255); }
static float noise(unsigned i) {
    i ^= i>>16; i *= 0x7feb352du; i ^= i>>15; i *= 0x846ca68bu; i ^= i>>16;
    return (i>>8)*(1.f/16777216);
}
/* Orthographic view of the flower. Larger depth is closer. */
// REPERES : Projette une position en trois dimensions vers la surface de dessin.
static Vec project(Vec p) {
    return vec(CANVAS*.5f+SCALE*p.x,origin-SCALE*(.8f*p.y+.6f*p.z),
               .8f*p.z-.6f*p.y);
}
static Vec radial(float a,float r,float z) { return vec(r*cosf(a),r*sinf(a),z); }

/* Barycentric rasterization with a depth buffer for overlapping petals. */
// REPERES : Remplit un triangle et utilise le tampon de profondeur pour garder le fragment au premier plan.
static void triangle(Vertex a,Vertex b,Vertex c) {
    Vec ab=sub(b.p,a.p),ac=sub(c.p,a.p);
    float area=ab.x*ac.y-ab.y*ac.x;
    if(fabsf(area)<1e-6f) return;
    int left=(int)fmaxf(0,ceilf(fminf(a.p.x,fminf(b.p.x,c.p.x))));
    int right=(int)fminf(CANVAS-1,fmaxf(a.p.x,fmaxf(b.p.x,c.p.x)));
    int top=(int)fmaxf(0,ceilf(fminf(a.p.y,fminf(b.p.y,c.p.y))));
    int bottom=(int)fminf(CANVAS-1,fmaxf(a.p.y,fmaxf(b.p.y,c.p.y)));
    float inv=1/area;
    Vec db=sub(b.c,a.c),dc=sub(c.c,a.c);
    for(int j=top;j<=bottom;j++) {
        float y=j-a.p.y;
        for(int i=left;i<=right;i++) {
            float x=i-a.p.x;
            float s=(x*ac.y-y*ac.x)*inv,t=(ab.x*y-ab.y*x)*inv;
            if(s<-.00001f || t<-.00001f || s+t>1.00001f) continue;
            int n=j*CANVAS+i;
            float z=a.p.z+s*ab.z+t*ac.z;
            if(z<=depth[n]) continue;
            depth[n]=z;
            Vec color=add(a.c,add(mul(db,s),mul(dc,t)));
            float u=a.u+s*(b.u-a.u)+t*(c.u-a.u);
            float v=a.v+s*(b.v-a.v)+t*(c.v-a.v);
            float rim=ease(.55f,.96f,fabsf(v));
            float rib=1/(1+sq(v*14));
            float tone=.026f+.376f*u+.61f*rim+.105f*rib+.28f*ease(.72f,1,u)
                      +.21f*(color.y/215.f-.5f);
            /* Store brightness in red, petal layer in blue. Green marks pollen. */
            pixels[n]=rgb(vec(255*sat(tone),0,85*currentLayer));
        }
    }
}

#define ROWS 25
#define COLS 16
static float petal_shape[ROWS+1][COLS+1];
static float petal_arcs[ROWS+1],petal_spans[ROWS+1];

// REPERES : Prepare les valeurs de forme qui restent fixes entre deux images.
static void preparePetals(void) {
    static int ready;
    if(ready) return;
    for(int i=0;i<=ROWS;i++) {
        float u=(float)i/ROWS;
        float arc=sinf(TAU*.5f*u);
        float span=powf(fmaxf(.00002f,arc),.76f)*(.79f+.39f*u);
        span+=.32f*sq(sq(1-u));
        petal_arcs[i]=arc;
        petal_spans[i]=span;
        for(int j=0;j<=COLS;j++) {
            float v=2.f*j/COLS-1;
            petal_shape[i][j]=.31f*v*v+.14f*v+.029f*cosf(6*v+u*3);
        }
    }
    ready=1;
}

// REPERES : Construit la geometrie d'un petale d'apres sa couche, sa position et la phase de la fleur.
static void petal(int layer,int index,int count) {
    static const float lengths[]={1.035f,.92f,.785f,.625f};
    static const float widths[]={.249f,.237f,.224f,.202f};
    static const float angles[]={-.06f,.163f,.345f,.51f};
    currentLayer=layer;
    unsigned id=100*layer+index+19;
    float h=layer/3.f, jitter=noise(id)-.5f;
    float a=phase+TAU*(index+.48f*layer)/count+.071f*jitter+.21f*layer;
    float length=lengths[layer]*(1+.083f*jitter);
    float start=.002f+.104f*layer+.025f*noise(id+71);
    float open=ease(start,start+.65f,bloom);
    float angle=angles[layer]+.12f*(noise(id+33)-.5f)+.022f*sinf(2*phase+index);
    float twist=.095f+.13f*(noise(id+42)-.5f);
    Vec axis=radial(a,1,0), side=vec(-axis.y,axis.x,0);
    Vec grid[ROWS+1][COLS+1];
    Vertex strip[2][COLS+1];
    for(int i=0;i<=ROWS;i++) {
        float u=(float)i/ROWS;
        float arc=petal_arcs[i], span=petal_spans[i];
        float width=widths[layer]*span*(.56f-.14f*h+(.44f+.14f*h)*open);
        float r0=.116f-.032f*h;
        float closed=r0*(1-.66f*u)+(.212f-.127f*h)*arc;
        float bent=length*u;
        float reach=r0+bent*cosf(angle);
        float lift=bent*sinf(angle)+length*(.096f*arc+.17f*u+.052f*u*u*u*u*u);
        float extra=.76f*open*(1-open)*bent;
        float r=closed+(reach-closed)*open+extra-.07f*sq(sq(1-u));
        float z=.036f+.028f*layer+length*u*(1-open)+open*lift+extra;
        float curl=(1-open)*1.55f+open*(angle+.1f);
        Vec mid=add(mul(axis,r),mul(side,length*u*u*twist*(.24f+.76f*open)));
        mid.z=z;
        for(int j=0;j<=COLS;j++) {
            float v=2.f*j/COLS-1;
            float fold=width*petal_shape[i][j];
            fold+=width*.037f*sinf(13*u+index)*v*v;
            Vec p=add(mid,mul(side,width*v));
            p=sub(p,mul(axis,fold*sinf(curl)));
            p.z+=fold*cosf(curl);
            grid[i][j]=p;
        }
    }
    for(int i=0;i<=ROWS;i++) {
        float u=(float)i/ROWS;
        Vertex *row=strip[i%2], *prev=strip[1-i%2];
        for(int j=0;j<=COLS;j++) {
            float v=2.f*j/COLS-1;
            Vec p=grid[i][j];
            Vec du=sub(grid[i<ROWS?i+1:i][j],grid[i?i-1:i][j]);
            Vec dv=sub(grid[i][j<COLS?j+1:j],grid[i][j?j-1:j]);
            Vec normal=unit(cross(du,dv));
            float facing=dot(normal,vec(0,-.6f,.8f));
            if(facing<0) normal=mul(normal,-1);
            float sun=dot(normal,vec(-.57f,.46f,.68f));
            float spec=sq(sat(dot(normal,vec(-.36f,-.09f,.929f))));
            float sheen=sq(sq(spec*spec*spec));
            float edge=sq(1-fabsf(facing));
            Vec base=mix(vec(117,9,63),vec(255,125,40),h*open);
            Vec pink=mix(vec(238,43,113),vec(255,137,140),h);
            Vec tip=mix(vec(255,154,189),vec(255,219,191),h);
            Vec color=mix(base,pink,ease(.01f,.60f,u));
            color=mix(color,tip,ease(.4f,1.04f,u+.12f*v*v));
            float shade=.78f+.19f*sun+.065f*open+.068f*jitter;
            shade*=.58f+.42f*ease(.04f,.69f,u+.24f*h*open);
            color=mul(color,shade);
            color=add(color,mul(vec(48,53,39),sheen*ease(.12f,.86f,u)+.88f*edge));
            color=add(color,mul(vec(91,56,11),open*expf(-6*dot(p,p))));
            row[j]=(Vertex){project(p),color,u,v};
            if(i && j) {
                triangle(prev[j-1],row[j-1],row[j]);
                triangle(prev[j-1],row[j],prev[j]);
            }
        }
    }
}

/* Small round surfaces for the pollen and filaments. */
static void bead(Vec p,float r,Vec c) {
    Vec q=project(p);
    float radius=r*SCALE;
    int left=(int)fmaxf(0,q.x-radius),right=(int)fminf(CANVAS-1,q.x+radius);
    int top=(int)fmaxf(0,q.y-radius),bottom=(int)fminf(CANVAS-1,q.y+radius);
    for(int j=top;j<=bottom;j++) for(int i=left;i<=right;i++) {
        float x=(i-q.x)/radius, y=(j-q.y)/radius;
        float d=1-x*x-y*y;
        if(d<0) continue;
        float nz=sqrtf(d),z=q.z+r*nz;
        int n=j*CANVAS+i;
        if(depth[n]>=z) continue;
        depth[n]=z;
        float f=sat(.72f*nz-.41f*x-.53f*y);
        pixels[n]=rgb(add(mul(c,.67f+.4f*f),mul(vec(66,68,59),sq(sq(f)))));
    }
}
// REPERES : Dessine les details lumineux du coeur de Bloom.
static void heart(void) {
    float show=ease(.52f,.89f,bloom);
    float center=.17f+.081f*show;
    bead(vec(0,0,.105f),.146f,vec(83,0,0));
    bead(vec(0,0,center),.137f,vec(255,148,14));
    for(int i=0;i<115;i++) {
        float a=i*2.399963f+phase;
        float r=.117f*sqrtf(i/115.f);
        bead(radial(a,r,center+sqrtf(.137f*.137f-r*r)),.012f,vec(255,191,24));
    }
    for(unsigned i=0;i<100;i++) {
        float a=i*2.399963f+phase;
        float t=i/100.f;
        float height=center+.159f-.052f*t+.043f*noise(i+10);
        float spread=.10f+(.042f+.080f*t)*show;
        for(int k=0;k<=44;k++) {
            float u=k/44.f;
            Vec p=radial(a,.087f+(spread-.087f)*u*u,center+(height-center)*u);
            if(k==44) bead(p,.010f+.005f*noise(i),vec(255,204,51));
            else bead(p,.0058f,vec(255,127+80*u,16+38*u));
        }
    }
}
/* Rasterize printable ASCII once. Only these glyphs appear in the wallpaper. */
enum { W=1920, H=1080, CW=8, CH=14, NX=W/CW, NY=H/CH };
static unsigned char mask[128][CH][CW];
static char letters[NY][NX+1];
/* Capture only character and ink for Rust's compact loop cache. */
static uint32_t captured_cells[NY*NX];
static uint32_t screen[W*H];
// REPERES : Construit en memoire les formes des caracteres que le dessin reutilise.
static void makeFont(void) {
    HDC dc=CreateCompatibleDC(NULL);
    BITMAPINFO bi={0};
    bi.bmiHeader.biSize=sizeof(BITMAPINFOHEADER);
    bi.bmiHeader.biWidth=CW*128;
    bi.bmiHeader.biHeight=-CH;
    bi.bmiHeader.biPlanes=1;
    bi.bmiHeader.biBitCount=32;
    uint32_t *bits;
    HBITMAP map=CreateDIBSection(dc,&bi,DIB_RGB_COLORS,(void**)&bits,NULL,0);
    HFONT font=CreateFontA(-14,8,0,0,FW_BOLD,FALSE,FALSE,FALSE,ANSI_CHARSET,
        OUT_DEFAULT_PRECIS,CLIP_DEFAULT_PRECIS,ANTIALIASED_QUALITY,FIXED_PITCH,"Consolas");
    HGDIOBJ oldMap=SelectObject(dc,map),oldFont=SelectObject(dc,font);
    SetTextColor(dc,RGB(255,255,255));
    SetBkColor(dc,RGB(0,0,0));
    TEXTMETRICA tm;
    GetTextMetricsA(dc,&tm);
    for(char c=32;c<127;c++) TextOutA(dc,CW*c,(CH-tm.tmHeight)/2,&c,1);
    GdiFlush();
    for(int c=32;c<127;c++) for(int y=0;y<CH;y++) for(int x=0;x<CW;x++)
        mask[c][y][x]=bits[y*128*CW+c*CW+x]&255;
    SelectObject(dc,oldMap); SelectObject(dc,oldFont);
    DeleteObject(font); DeleteObject(map); DeleteDC(dc);
}
static void put(int i,int j,char c,Vec ink) {
    letters[j][i]=c;
    if(c==' ') { captured_cells[j*NX+i]=32; return; }
    int r=channel(ink.x),g=channel(ink.y),b=channel(ink.z);
    captured_cells[j*NX+i]=((uint32_t)r<<24)|((uint32_t)g<<16)|((uint32_t)b<<8)|(unsigned char)c;
    for(int y=0;y<CH;y++) {
        uint32_t *out=screen+((H-CH*NY)/2+CH*j+y)*W+CW*i;
        for(int x=0;x<CW;x++) {
            int k=mask[(unsigned char)c][y][x];
            if(k) out[x]=0xff000000u | (((r*k+4*(255-k))/255)<<16)
                         | (((g*k+3*(255-k))/255)<<8) | ((b*k+10*(255-k))/255);
        }
    }
}
/* Resolve each 4 x 7 block of 3D samples to one character and one ink color. */
// REPERES : Convertit le dessin intermediaire en caracteres colores et remplit l'image de sortie.
static void typeset(void) {
    for(int n=0;n<W*H;n++) screen[n]=0xff04030au;
    for(int j=0;j<NY;j++) for(int i=0;i<NX;i++) {
        int sx=4*i-(W/2-CANVAS)/2, sy=7*j;
        Vec sum=vec(0,0,0);
        int hits=0;
        if(sx>=0 && sx+4<=CANVAS) {
            for(int y=0;y<7;y++) for(int x=0;x<4;x++) {
                int k=(sy+y)*CANVAS+sx+x;
                if(depth[k]>-9) {
                    sum=add(sum,unpack(pixels[k]));
                    hits++;
                }
            }
        }
        if(hits>1) {
            Vec sample=mul(sum,1.f/hits);
            float f=sample.x/255;
            float cover=sqrtf(hits/28.f);
            const char ramp[]="..:;!+ixo*azO%#@";
            char ch=ramp[(int)(f*cover*(sizeof ramp-2)+.5f)];
            float layer=sample.z/255.f;
            Vec tint=mix(vec(184,106,255),vec(255,120,124),layer);
            tint.x+=55*sinf(3.14f*layer);
            tint.y-=38*sinf(3.14f*layer);
            Vec ink=mix(vec(90,35,127),tint,ease(.11f,.52f,f));
            ink=mix(ink,vec(255,240,245),ease(.54f,.89f,f));
            if(sample.y>40) {
                float gold=sat((sample.y-78)/147);
                ink=mix(vec(255,98,55),vec(255,240,150),gold);
                ch=gold>.92f?'@':gold>.7f?'*':gold>.42f?'o':'+';
            }
            put(i,j,ch,mul(ink,.55f+.45f*cover));
        } else {
            unsigned seed=j*NX+i;
            float star=noise(seed+17);
            float glow=.52f+.46f*sinf(phase*(1+(seed%3))+seed*.038f);
            char ch=star>.9992f?'+':star>.998f?'*':star>.99f?'.':' ';
            Vec ink=star>.998f?vec(208,148,205):vec(133,116,172);
            put(i,j,ch,mul(ink,.27f+.62f*glow));
        }
    }
}

// REPERES : Pour une image : calcule la phase, vide la profondeur, dessine les petales et le coeur, puis compose l'ASCII.
static void frame(float seconds) {
    preparePetals();
    seconds=fmodf(seconds,PERIOD);
    phase=TAU*seconds/PERIOD;
    bloom=ease(0,5.8f,fminf(seconds,PERIOD-seconds));
    origin=CANVAS*(.559f+.067f*(1-bloom)+.005f*sinf(3*phase));
    for(int n=0;n<CANVAS*CANVAS;n++) depth[n]=-10;
    for(int layer=0;layer<4;layer++) {
        // REPERES : Nombre de petales par couche. Ce nombre sert a la fois a la boucle et a leur espacement.
        int count=layer<2?10:layer==2?8:6;
        for(int i=0;i<count;i++) petal(layer,i,count);
    }
    heart();
    typeset();
}

#ifdef EXPORT
int main(int argc,char **argv) {
    int fps=argc>1?atoi(argv[1]):30;
    float start=argc>2?(float)atof(argv[2]):0;
    int frames=argc>3?atoi(argv[3]):(int)(fps*PERIOD);
    if(fps<1 || frames<1) return 1;
#ifdef _WIN32
    _setmode(_fileno(stdout),_O_BINARY);
#endif
    makeFont();
    for(int i=0;i<frames;i++) {
        frame(start+i/(float)fps);
        if(argc>4 && !strcmp(argv[4],"text")) {
            for(int j=0;j<NY;j++) puts(letters[j]);
        } else if(fwrite(screen,sizeof screen,1,stdout)!=1) return 1;
    }
    return 0;
}
#endif



#ifndef EXPORT
/* Real-time Windows viewer. Keep the simulation clock independent of drawing. */
static LARGE_INTEGER frequency, last;
static double elapsed;
static int paused;

static void advance(void) {
    LARGE_INTEGER now;
    QueryPerformanceCounter(&now);
    if(!paused) elapsed+=(double)(now.QuadPart-last.QuadPart)/frequency.QuadPart;
    last=now;
    elapsed=fmod(elapsed,PERIOD);
}
static LRESULT CALLBACK viewer(HWND window,UINT message,WPARAM key,LPARAM data) {
    switch(message) {
    case WM_KEYDOWN:
        if(data & (1L<<30)) return 0;
        if(key==VK_ESCAPE) { DestroyWindow(window); return 0; }
        advance();
        if(key==VK_SPACE) paused=!paused;
        if(key=='R') { elapsed=0; paused=0; }
        InvalidateRect(window,NULL,FALSE);
        return 0;
    case WM_TIMER:
        if(!paused && !IsIconic(window)) {
            advance();
            InvalidateRect(window,NULL,FALSE);
        }
        return 0;
    case WM_PAINT: {
        PAINTSTRUCT paint;
        RECT rect;
        BITMAPINFO bmp={0};
        HDC dc=BeginPaint(window,&paint);
        GetClientRect(window,&rect);
        int w=rect.right,h=rect.bottom,dw=w*9<h*16?w:h*16/9,dh=dw*9/16;
        int x=(w-dw)/2,y=(h-dh)/2;
        bmp.bmiHeader.biSize=sizeof(BITMAPINFOHEADER);
        bmp.bmiHeader.biWidth=W;
        bmp.bmiHeader.biHeight=-H;
        bmp.bmiHeader.biPlanes=1;
        bmp.bmiHeader.biBitCount=32;
        bmp.bmiHeader.biCompression=BI_RGB;
        frame((float)elapsed);
        SetStretchBltMode(dc,HALFTONE);
        SetBrushOrgEx(dc,0,0,NULL);
        StretchDIBits(dc,x,y,dw,dh,0,0,W,H,screen,&bmp,DIB_RGB_COLORS,SRCCOPY);
        ExcludeClipRect(dc,x,y,x+dw,y+dh);
        FillRect(dc,&rect,(HBRUSH)GetStockObject(BLACK_BRUSH));
        EndPaint(window,&paint);
        return 0;
    }
    case WM_DESTROY:
        KillTimer(window,1);
        PostQuitMessage(0);
        return 0;
    }
    return DefWindowProcW(window,message,key,data);
}
int WINAPI WinMain(HINSTANCE instance,HINSTANCE previous,LPSTR args,int show) {
    (void)previous; (void)args;
    SetProcessDPIAware();
    WNDCLASSW wc={0};
    wc.lpfnWndProc=viewer;
    wc.hInstance=instance;
    wc.hCursor=LoadCursor(NULL,IDC_ARROW);
    wc.lpszClassName=L"AsciiBloom";
    if(!RegisterClassW(&wc)) return 1;
    RECT area;
    SystemParametersInfoW(SPI_GETWORKAREA,0,&area,0);
    int w=area.right-area.left,h=area.bottom-area.top;
    int side=(w*9<h*16?w:h*16/9)*4/5;
    RECT bounds={0,0,side,side*9/16};
    AdjustWindowRect(&bounds,WS_OVERLAPPEDWINDOW,FALSE);
    int width=bounds.right-bounds.left,height=bounds.bottom-bounds.top;
    HWND window=CreateWindowW(wc.lpszClassName,L"ASCII Bloom",WS_OVERLAPPEDWINDOW,
        area.left+(w-width)/2,area.top+(h-height)/2,width,height,NULL,NULL,instance,NULL);
    if(!window) return 1;
    makeFont();
    QueryPerformanceFrequency(&frequency);
    QueryPerformanceCounter(&last);
    ShowWindow(window,show);
    SetTimer(window,1,30,NULL);
    MSG msg;
    while(GetMessageW(&msg,NULL,0,0)>0) {
        TranslateMessage(&msg);
        DispatchMessageW(&msg);
    }
    return 0;
}
#endif
