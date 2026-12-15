/* The N64's shape, ray-marched (slotPlus, GKD). tools/console_art/n64.py builds and runs
 * this: it cannot be drawn as boxes, as the NES and SNES are, so the case is a signed
 * distance field: a rounded slab under a curved top, the funnel-shaped ridge down its middle,
 * the two round feet at the front, the four controller sockets, POWER's well and RESET.
 * n64.py paints the details (sockets, the plate, vents, the lid, words) as two flat
 * pictures, laid on from above and from the front.
 *
 *   n64_render W H SS YAW PITCH SCALE OX OY DIST LX LY LZ TOP.rgba TW TH FRONT.rgba FW FH OUT.rgba
 *
 * Millimetres: x across from the middle, y from the front to the back, z up.
 * The shared sizes (HUMP_A and the rest) come from n64.py as -D flags.
 */
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define WIDE 260.0f
#define DEEP 190.0f
#define FRONT_Y 6.0f
#define ROUND 12.0f

typedef struct { float x, y, z; } V;
static V v(float x, float y, float z) { V r = {x, y, z}; return r; }
static V add(V a, V b) { return v(a.x + b.x, a.y + b.y, a.z + b.z); }
static V mul(V a, float k) { return v(a.x * k, a.y * k, a.z * k); }
static float dot(V a, V b) { return a.x * b.x + a.y * b.y + a.z * b.z; }
static V norm(V a) { return mul(a, 1.0f / sqrtf(dot(a, a))); }
static float clampf(float x, float a, float b) { return x < a ? a : x > b ? b : x; }
static float smooth(float a, float b, float x) {
    float t = clampf((x - a) / (b - a), 0, 1);
    return t * t * (3 - 2 * t);
}

/* The middle ridge's height along the console: the crest over the plate, a gentle rise
 * past the lid, up to the plateau the cartridge stands in, and down a little at the back. */
static float ridge_h(float y) {
    return 50 + 3 * smooth(20, 80, y) + 12 * smooth(75, 128, y) - 6 * smooth(165, 192, y);
}

/* The top's height. The raised part is a funnel from above: the whole width at the back,
 * drawing in past POWER and RESET to a ridge as wide as the lid, which runs to the front
 * and ends in the plate. The two wings beside it (POWER's and RESET's) are lower and fall
 * away to the front corners. A shallow dish in the plateau holds the vents and the slot. */
static float top_h(float x, float y) {
    float ax = fabsf(x);
    float zc = ridge_h(y);
    float t = ax / 130;
    float zw = zc - 9 * (1 - smooth(40, 128, y)) - 4 * t * t * (1 - smooth(60, 140, y));
    float w = 38 + 100 * smooth(55, 128, y);
    float m = smooth(w + 9, w - 9, ax);
    float h = zw + (zc - zw) * m;
    /* The dish: round at the front, running back to the slot. */
    float dy = fmaxf(DISH_Y - y, 0);
    float e = 1 - sqrtf(x * x / (DISH_A * DISH_A) + dy * dy / (DISH_B * DISH_B));
    float back = smooth(SLOT_Y + SLOT_HY + 5, SLOT_Y + SLOT_HY, y);
    h -= 3.5f * smooth(0, 0.14f, e) * back;
    return h;
}

/* The case from above: a rounded rectangle, rounder at the front. */
static float plan(float x, float y) {
    float r = y < 98 ? 48 : 26;
    float qx = fabsf(x) - 126 + r, qy = fabsf(y - 98) - 92 + r;
    return hypotf(fmaxf(qx, 0), fmaxf(qy, 0)) + fminf(fmaxf(qx, qy), 0) - r;
}

static float rounded(float a, float b, float r) {
    a += r; b += r;
    return fminf(fmaxf(a, b), 0) + hypotf(fmaxf(a, 0), fmaxf(b, 0)) - r;
}

static const float PORTS[4] = {-PORT_OUT, -PORT_IN, PORT_IN, PORT_OUT};

static float sdf(V p) {
    float pl = plan(p.x, p.y);
    float th = top_h(p.x, p.y);
    /* The upper shell, its top edge rounded all the way round. */
    float d = fmaxf(rounded(pl, p.z - th, ROUND), 19.6f - p.z);
    /* The slot's shallow recess in the hump. */
    float slot = fmaxf(fmaxf(fabsf(p.x) - SLOT_HX, fabsf(p.y - SLOT_Y) - SLOT_HY), th - 1.2f - p.z);
    d = fmaxf(d, -slot);
    /* POWER: a round-ended well running front to back, and in it the switch, a rounded
     * block standing proud, pushed to the front. */
    {
        float u = p.x - POWER_X, w = p.y - POWER_Y;
        float well = hypotf(u, fmaxf(fabsf(w) - 9.5f, 0)) - 11.0f;
        d = fmaxf(d, -fmaxf(well, th - 4.0f - p.z));
        float kx = fabsf(u) - 4.5f, ky = fabsf(w + 6.5f) - 5.5f;
        float k2 = hypotf(fmaxf(kx, 0), fmaxf(ky, 0)) + fminf(fmaxf(kx, ky), 0) - 4.0f;
        float ktop = th + 3.0f - 0.035f * u * u - 0.02f * (w + 6.5f) * (w + 6.5f);
        d = fminf(d, rounded(k2, p.z - ktop, 2.2f));
    }
    /* RESET: a wide rounded button, dished a little, in a sunken surround. */
    {
        float u = p.x - RESET_X, w = p.y - RESET_Y;
        float kx = fabsf(u) - 8.5f, ky = fabsf(w) - 4.5f;
        float b2 = hypotf(fmaxf(kx, 0), fmaxf(ky, 0)) + fminf(fmaxf(kx, ky), 0) - 7.0f;
        d = fmaxf(d, -fmaxf(b2 - 2.4f, th - 2.2f - p.z));
        float btop = th + 0.5f + 0.007f * (u * u + w * w);
        d = fminf(d, rounded(b2, p.z - btop, 1.8f));
    }
    /* The base, set in under the shell, and the block that fills the seam between them. */
    d = fminf(d, fmaxf(pl + 3.5f, fmaxf(p.z - 18.6f, 1.0f - p.z)));
    d = fminf(d, fmaxf(pl + 5.0f, fmaxf(p.z - 36.0f, 1.0f - p.z)));
    /* The bay at the back, low down, where the power and picture leads go. */
    {
        float bx = fabsf(p.x - 8.0f) - 62.0f, by = 176.0f - p.y, bz = fabsf(p.z - 15.0f) - 11.0f;
        float bay = hypotf(fmaxf(bx, 0), fmaxf(bz, 0)) + fminf(fmaxf(bx, bz), 0) - 2.0f;
        d = fmaxf(d, -fmaxf(bay, by));
    }
    /* The two round feet at the front, a seam round each. */
    for (int s = -1; s <= 1; s += 2) {
        float rr = hypotf(p.x - s * FOOT_X, p.y - FOOT_Y) - FOOT_R;
        float f = fmaxf(rounded(rr, p.z - 37.0f, 7.0f), -p.z);
        float seam = fmaxf(fabsf(p.z - 19.1f) - 0.5f, -(rr + 1.4f));
        d = fminf(d, fmaxf(f, -seam));
    }
    /* The controller sockets: a ring standing out of the front, hollow at its mouth. */
    for (int i = 0; i < 4; i++) {
        float q = hypotf(p.x - PORTS[i], p.z - PORT_Z);
        float ring = fmaxf(q - PORT_R, fmaxf(FRONT_Y - 2.6f - p.y, p.y - 16.0f));
        ring = fmaxf(ring, -fmaxf(q - PORT_R + 3.0f, p.y - FRONT_Y + 1.2f));
        d = fminf(d, ring);
    }
    return d;
}

static V normal(V p) {
    const float e = 0.12f;
    return norm(v(sdf(v(p.x + e, p.y, p.z)) - sdf(v(p.x - e, p.y, p.z)),
                  sdf(v(p.x, p.y + e, p.z)) - sdf(v(p.x, p.y - e, p.z)),
                  sdf(v(p.x, p.y, p.z + e)) - sdf(v(p.x, p.y, p.z - e))));
}

typedef struct { unsigned char *px; int w, h; } Tex;

static Tex load(const char *path, int w, int h) {
    Tex t = {malloc((size_t)w * h * 4), w, h};
    FILE *f = fopen(path, "rb");
    if (!f || fread(t.px, 4, (size_t)w * h, f) != (size_t)w * h) { fprintf(stderr, "n64_render: %s\n", path); exit(1); }
    fclose(f);
    return t;
}

/* A texture's colour at (u, v) in pixels, between its pixels. */
static void sample(const Tex *t, float u, float w, float out[4]) {
    u = clampf(u - 0.5f, 0, t->w - 1.001f); w = clampf(w - 0.5f, 0, t->h - 1.001f);
    int x = (int)u, y = (int)w;
    float fx = u - x, fy = w - y;
    for (int c = 0; c < 4; c++) {
        const unsigned char *p = t->px + ((size_t)y * t->w + x) * 4 + c;
        float a = p[0] * (1 - fx) + p[4] * fx;
        float b = p[(size_t)t->w * 4] * (1 - fx) + p[(size_t)t->w * 4 + 4] * fx;
        out[c] = (a * (1 - fy) + b * fy) / 255.0f;
    }
}

int main(int argc, char **argv) {
    if (argc != 20) { fprintf(stderr, "n64_render: 19 arguments (see the file's head)\n"); return 2; }
    int W = atoi(argv[1]), H = atoi(argv[2]), SS = atoi(argv[3]);
    float yaw = atof(argv[4]) * (float)M_PI / 180, pitch = atof(argv[5]) * (float)M_PI / 180;
    float scale = atof(argv[6]), ox = atof(argv[7]), oy = atof(argv[8]), dist = atof(argv[9]);
    V L = norm(v(atof(argv[10]), atof(argv[11]), atof(argv[12])));
    Tex top = load(argv[13], atoi(argv[14]), atoi(argv[15]));
    Tex front = load(argv[16], atoi(argv[17]), atoi(argv[18]));
    float tpm = top.w / WIDE, fpm = front.w / WIDE;
    float front_tall = front.h / fpm;
    float cy = cosf(yaw), sy = sinf(yaw), cp = cosf(pitch), sp = sinf(pitch);
    int w = W * SS, h = H * SS;
    unsigned char *out = calloc((size_t)w * h, 4);
    /* nes.py's View, run backwards: a pinhole `dist` in front of the picture plane. */
    #define WORLD(xr, dp, up) ({ float y1 = (dp) * cp + (up) * sp, z1 = -(dp) * sp + (up) * cp; \
        v((xr) * cy + y1 * sy, -(xr) * sy + y1 * cy + DEEP / 2, z1); })
    V eye = WORLD(0.0f, -dist, 0.0f);
    #pragma omp parallel for schedule(dynamic, 8)
    for (int j = 0; j < h; j++) {
        for (int i = 0; i < w; i++) {
            float xr = ((i + 0.5f) / SS - ox) / scale, up = (oy - (j + 0.5f) / SS) / scale;
            V on = WORLD(xr, 0.0f, up);
            V rd = norm(add(on, mul(eye, -1)));
            /* March from just outside the case's box. */
            float t = 0, hit = -1;
            {
                float lo = 0, hi = 1e9f;
                const float bmin[3] = {-136, -8, -1}, bmax[3] = {136, 196, 80};
                const float o[3] = {eye.x, eye.y, eye.z}, dd[3] = {rd.x, rd.y, rd.z};
                for (int a = 0; a < 3; a++) {
                    float t0 = (bmin[a] - o[a]) / dd[a], t1 = (bmax[a] - o[a]) / dd[a];
                    if (t0 > t1) { float s = t0; t0 = t1; t1 = s; }
                    lo = fmaxf(lo, t0); hi = fminf(hi, t1);
                }
                if (lo < hi) {
                    t = lo;
                    for (int k = 0; k < 220 && t < hi; k++) {
                        float d = sdf(add(eye, mul(rd, t)));
                        if (d < 0.02f) { hit = t; break; }
                        t += d * 0.7f;
                    }
                }
            }
            if (hit < 0) continue;
            V p = add(eye, mul(rd, hit));
            V n = normal(p);
            /* The plastic: charcoal, darker under the seam. */
            float col[3] = {0.235f, 0.228f, 0.245f};
            float gloss = 0.10f, shine = 14;
            if (p.z < 18.9f) { col[0] = 0.165f; col[1] = 0.160f; col[2] = 0.175f; }
            /* The moulded plastic's fine grain. */
            unsigned hsh = (unsigned)(int)floorf(p.x * 3.1f) * 73856093u ^ (unsigned)(int)floorf(p.y * 3.1f) * 19349663u
                ^ (unsigned)(int)floorf(p.z * 3.1f) * 83492791u;
            hsh ^= hsh >> 13; hsh *= 0x5bd1e995u; hsh ^= hsh >> 15;
            float grain = (hsh & 1023) / 511.5f - 1;
            for (int c = 0; c < 3; c++) col[c] *= 1 + 0.05f * grain;
            float s[4];
            if (n.z > 0.2f && p.z > 30) {
                sample(&top, (p.x + WIDE / 2) * tpm, (DEEP - p.y) * tpm, s);
                for (int c = 0; c < 3; c++) col[c] = col[c] * (1 - s[3]) + s[c] * s[3];
            }
            if (p.y < 30 && n.y < -0.12f && p.z < front_tall) {
                sample(&front, (p.x + WIDE / 2) * fpm, (front_tall - p.z) * fpm, s);
                for (int c = 0; c < 3; c++) col[c] = col[c] * (1 - s[3]) + s[c] * s[3];
                if (fabsf(p.x) < PLATE_HX && p.z > PLATE_Z0 && p.z < PLATE_Z1 && s[3] > 0.5f) { gloss = 0.55f; shine = 60; }
            }
            /* Light: the key with its shadow, the sky, a little from the other side. */
            float ao = 1;
            for (int k = 1; k <= 4; k++) {
                float hh = 1.6f * k;
                ao -= fmaxf(hh - sdf(add(p, mul(n, hh))), 0) * 0.11f / k;
            }
            ao = clampf(ao, 0.25f, 1);
            float sh = 1;
            for (float st = 1.2f; st < 90; ) {
                float d = sdf(add(p, mul(L, st)));
                if (d < 0.03f) { sh = 0; break; }
                sh = fminf(sh, 9 * d / st);
                st += fmaxf(d, 0.6f);
            }
            sh = 0.25f + 0.75f * clampf(sh, 0, 1);
            float diff = fmaxf(dot(n, L), 0) * sh;
            float sky = 0.5f + 0.5f * n.z;
            float fill = fmaxf(dot(n, norm(v(-L.x, L.y * 0.4f, 0.5f))), 0);
            V hv = norm(add(L, mul(rd, -1)));
            float spec = powf(fmaxf(dot(n, hv), 0), shine) * gloss * sh;
            float rim = powf(1 - fmaxf(dot(n, mul(rd, -1)), 0), 3) * 0.10f;
            unsigned char *o = out + ((size_t)j * w + i) * 4;
            for (int c = 0; c < 3; c++) {
                float lit = col[c] * (0.34f * sky * ao + 0.95f * diff + 0.16f * fill * ao) + spec + rim * ao * 0.5f;
                o[c] = (unsigned char)(255 * powf(clampf(lit, 0, 1), 1 / 1.25f) + 0.5f);
            }
            o[3] = 255;
        }
    }
    FILE *f = fopen(argv[19], "wb");
    fwrite(out, 4, (size_t)w * h, f);
    fclose(f);
    return 0;
}
