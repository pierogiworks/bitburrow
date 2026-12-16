// An SDL2 test fixture for both ABIs. Games can use any engine.
#include <SDL2/SDL.h>
#include <stdbool.h>
#include <stdio.h>

static SDL_Surface *screen;
static const SDL_Point gems[] = {{96,144},{160,80},{256,112},{208,176},{64,96}};
enum { COUNT = sizeof gems / sizeof *gems };

static void rect(int x, int y, int w, int h, unsigned rgb) {
    SDL_Rect box = {x, y, w, h};
    SDL_FillRect(screen, &box, SDL_MapRGB(screen->format, rgb >> 16, rgb >> 8, rgb));
}

static void gem(int x, int y) {
    rect(x-3,y-7,6,14,0xf77622);
    rect(x-6,y-4,12,8,0xfeae34);
    rect(x-4,y-5,8,8,0xfee761);
    rect(x-3,y-4,3,4,0xffffff);
}

static void draw(int x, int y, int score) {
    rect(0,0,320,240,0x181425);
    // Moonlit ridgeline
    for (int i=0; i<48; ++i)
        rect((i*73)%320, (i*i*7)%52, 2, 2, 0x8b9bb4);
    rect(251,12,18,24,0xead4aa);
    rect(248,15,24,18,0xead4aa);
    rect(246,9,18,19,0x181425);
    for (int i=0; i<320; i+=4) {
        int top = 22 + abs(i%80-40)*3/4;
        rect(i,top,4,64-top,0x3a4466);
        rect(i,top+12,4,52-top,0x262b44);
    }
    rect(12,56,296,156,0x265c42);
    rect(12,56,296,4,0x63c74d);
    rect(12,208,296,4,0x193c3e);
    for (int i=0; i<65; ++i)
        rect(17+(i*79)%280,66+(i*i*13)%136,5,2,0x193c3e);

    for (int i=0; i<COUNT; ++i) {
        if (i<score) gem(24+18*i,17);
        else rect(21+18*i,14,6,6,0x3a4466);
    }
    if (score<COUNT) gem(gems[score].x, gems[score].y);
    else for (int i=0; i<12; ++i) gem(28+24*i,228);

    // A pocket-sized mole in goggles
    rect(x-12,y+7,24,5,0x193c3e);
    rect(x-10,y-8,20,16,0x181425);
    rect(x-7,y-11,14,21,0x181425);
    rect(x-6,y+1,12,7,0xead4aa);
    rect(x-3,y,6,4,0xf6757a);
    for (int d=-1; d<=1; d+=2) {
        rect(x+d*5-4,y-8,9,8,0xf77622);
        rect(x+d*5-2,y-6,5,4,0x0099db);
        rect(x+d*5-2,y-6,2,2,0x2ce8f5);
        rect(x+d*8-3,y+5,6,4,0xe8b796);
    }
}

int main(int argc, char **argv) {
    bool test = argc == 2 && !strcmp(argv[1], "--test");
    if (SDL_Init(SDL_INIT_VIDEO)) goto fail;
    SDL_Window *window = SDL_CreateWindow("Gem Run",0,0,320,240,SDL_WINDOW_BORDERLESS);
    if (!window || !(screen = SDL_GetWindowSurface(window))) goto fail;
    SDL_ShowCursor(SDL_DISABLE);
    int x=48, y=144, score=0;
    for (;;) {
        draw(x,y,score);
        if (SDL_UpdateWindowSurface(window)) goto fail;
        if (test && score) {
            printf("PASS %zu-bit ARM, %dx%d, collected a gem via X11 input\n",
                   sizeof(void*)*8,screen->w,screen->h);
            break;
        }
        SDL_Event event;
        if (!SDL_WaitEvent(&event)) goto fail;
        if (event.type == SDL_QUIT) break;
        if (event.type != SDL_KEYDOWN) continue;
        SDL_Keycode key = event.key.keysym.sym;
        if (key == SDLK_ESCAPE) break;
        if (key == SDLK_r) { x=48; y=144; score=0; }
        if (key == SDLK_LEFT  && x>32)  x-=16;
        if (key == SDLK_RIGHT && x<288) x+=16;
        if (key == SDLK_UP    && y>80)  y-=16;
        if (key == SDLK_DOWN  && y<192) y+=16;
        if (score<COUNT && x==gems[score].x && y==gems[score].y) ++score;
    }
    SDL_Quit();
    return test && !score;
fail:
    fprintf(stderr,"SDL error: %s\n",SDL_GetError());
    return 1;
}
