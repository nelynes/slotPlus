/* The N64's shape, ray-marched (slotPlus, GKD). tools/console_art/n64.py builds and runs
 * this: it cannot be drawn as boxes, as the NES and SNES are, so the case is a signed
 * distance field: a rounded slab under a curved top, the dome over its front half,
 * the two round feet at the front, the four controller sockets, POWER's well and RESET.
 * n64.py paints the details (sockets, the plate, vents, the lid, words) as two flat
 * pictures, laid on from above and from the front.
 *
 *   n64_render W H SS YAW PITCH SCALE OX OY DIST LX LY LZ TOP.rgba TW TH FRONT.rgba FW FH OUT.rgba [Y0 YS SPLIT Y1]
 *
 * With the last four, the picture is the cart slot's strip instead (tools/slot_art/n64.py):
 * straight down on the top, the whole width across, rows 0..SPLIT running from Y0 to YS
 * front to back and the rest from YS to Y1, so the slot fills most of it and what is in
 * front of the slot is drawn in closer together.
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
#define STRIP_WIDE 236.0f /* how much of the width the slot's strip shows: the top, inside its edges */
#define ROUND 3.5f   /* where the sides turn into the top: a tight edge */
#define TAPER 0.10f  /* and the sides lean in a little as they rise */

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

/* The dome's height along the console's middle. From the user's photograph from straight
 * in front, 72 mm at its crest and the shoulders 51; from the one from behind, the dome is
 * the front half only: past the lid it falls away to a low, flat deck the height of the
 * shoulders, and the cartridge slot is in that deck. */
static float ridge_h(float y) {
    return 56 + 16 * smooth(0, 66, y) - 6 * smooth(68, 112, y) - (66 - DECK) * smooth(116, 146, y);
}

/* The top's height. A dome stands over the front half, a bell from the front about 135 mm
 * across at its foot: its nose carries the plate, the lid lies on its crown, and POWER and
 * RESET sit low on its flanks either side of the lid. Its back is scooped out in a round
 * arch, the vents on the scoop's slope, running down to the flat deck behind, where the
 * slot is. The shoulders either side are the deck's height, and fall to the pods at the
 * front corners. */
static float top_h(float x, float y) {
    float ax = fabsf(x);
    float zc = ridge_h(y);
    float zs = DECK - 8 * (1 - smooth(18, 70, y)) - 3 * smooth(172, 192, y);
    /* Fuller toward the back, where the arch is cut into it. */
    float flat = 30 * smooth(55, 105, y);
    float u = clampf((ax - flat) / (70 - flat), 0, 1);
    float bell = 0.5f * (1 + cosf((float)M_PI * u));
    float h = zs + (zc - zs) * bell;
    /* The scoop: round at the front, open to the deck at the back. */
    float dy = fmaxf(DISH_Y - y, 0);
    float e = 1 - sqrtf(x * x / (DISH_A * DISH_A) + dy * dy / (DISH_B * DISH_B));
    float floor_ = DECK - 1.0f + 0.24f * dy;
    /* It ends at the deck: nothing is cut behind it. */
    float in = smooth(0, 0.10f, e) * (1 - smooth(DISH_Y - 1, DISH_Y + 3, y));
    h = fminf(h, h + (floor_ - h) * in);
    return h;
}

/* The case from above: a rounded rectangle, rounder at the front. */
static float plan(float x, float y) {
    float r = y < 98 ? 48 : 26;
    float qx = fabsf(x) - 122 + r, qy = fabsf(y - 98) - 92 + r;
    return hypotf(fmaxf(qx, 0), fmaxf(qy, 0)) + fminf(fmaxf(qx, qy), 0) - r;
}

static float rounded(float a, float b, float r) {
    a += r; b += r;
    return fminf(fmaxf(a, b), 0) + hypotf(fmaxf(a, 0), fmaxf(b, 0)) - r;
}

static const float PORTS[4] = {-PORT_OUT, -PORT_IN, PORT_IN, PORT_OUT};

static float sdf(V p) {
    float pl0 = plan(p.x, p.y);
    float pl = pl0 + TAPER * fmaxf(p.z - 20.0f, 0);
    float th = top_h(p.x, p.y);
    /* The upper shell, its top edge rounded all the way round. */
    float d = fmaxf(rounded(pl, p.z - th, ROUND), 19.6f - p.z);
    /* The slot's shallow recess in the hump. */
    float slot = fmaxf(fmaxf(fabsf(p.x) - SLOT_HX, fabsf(p.y - SLOT_Y) - SLOT_HY), th - 1.2f - p.z);
    d = fmaxf(d, -slot);
    /* POWER and RESET: the same oval well, running front to back. POWER's holds a slider,
     * an oval a little shorter than the well and pushed to the front, a bar standing across
     * it for the thumb; RESET's is filled by its button. */
    for (int k = 0; k < 2; k++) {
        /* Drawn at SWITCH of the size they were first measured. */
        float u = (p.x - (k ? RESET_X : POWER_X)) / SWITCH, w = (p.y - (k ? RESET_Y : POWER_Y)) / SWITCH;
        float well = (hypotf(u, fmaxf(fabsf(w) - 9.5f, 0)) - 10.5f) * SWITCH;
        d = fmaxf(d, -fmaxf(well, th - 3.0f - p.z));
        float half = k ? 8.5f : 5.5f, at = k ? 0.0f : -4.0f;
        float k2 = (hypotf(u, fmaxf(fabsf(w - at) - half, 0)) - 9.4f) * SWITCH;
        float ktop = th - 0.5f - 0.012f * u * u;
        float knob = rounded(k2, p.z - ktop, 1.6f);
        if (!k) {
            float bx = fabsf(u) - 6.5f, by = fabsf(w + 1.5f) - 0.6f;
            float bar = (hypotf(fmaxf(bx, 0), fmaxf(by, 0)) + fminf(fmaxf(bx, by), 0) - 1.2f) * SWITCH;
            knob = fminf(knob, rounded(bar, p.z - ktop - 2.0f, 1.0f));
        }
        d = fminf(d, knob);
    }
    /* The base, set in under the shell, and the block that fills the seam between them. */
    d = fminf(d, fmaxf(pl0 + 3.5f, fmaxf(p.z - 18.6f, 1.0f - p.z)));
    d = fminf(d, fmaxf(pl0 + 5.0f, fmaxf(p.z - 40.0f, 1.0f - p.z)));
    /* The bay at the back, low down, where the power and picture leads go. */
    {
        float bx = fabsf(p.x - 8.0f) - 62.0f, by = 176.0f - p.y, bz = fabsf(p.z - 15.0f) - 11.0f;
        float bay = hypotf(fmaxf(bx, 0), fmaxf(bz, 0)) + fminf(fmaxf(bx, bz), 0) - 2.0f;
        d = fmaxf(d, -fmaxf(bay, by));
    }
    /* The two round pods at the front corners, a seam round each high and low. */
    for (int s = -1; s <= 1; s += 2) {
        float rr = hypotf(p.x - s * FOOT_X, p.y - FOOT_Y) - FOOT_R;
        float f = fmaxf(rounded(rr + TAPER * fmaxf(p.z - 30.0f, 0), p.z - 41.5f, 3.0f), -p.z);
        float hi = fmaxf(fabsf(p.z - 30.0f) - 0.5f, -(rr + 1.4f));
        float lo = fmaxf(fabsf(p.z - 10.0f) - 0.5f, -(rr + 1.4f));
        d = fminf(d, fmaxf(f, -fminf(hi, lo)));
    }
    /* The controller sockets: a ring standing out of the front, hollow at its mouth. */
    for (int i = 0; i < 4; i++) {
        float q = hypotf(p.x - PORTS[i], p.z - PORT_Z);
        float ring = fmaxf(q - PORT_R, fmaxf(FRONT_Y - 2.6f - p.y, p.y - 16.0f));
        ring = fmaxf(ring, -fmaxf(q - PORT_R + 2.5f, p.y - FRONT_Y + 1.2f));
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
    if (argc != 20 && argc != 24) { fprintf(stderr, "n64_render: 19 arguments (see the file's head)\n"); return 2; }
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
    V eye0 = WORLD(0.0f, -dist, 0.0f);
    int strip = argc == 24;
    float sy0 = strip ? atof(argv[20]) : 0, sys = strip ? atof(argv[21]) : 0;
    float split = strip ? atof(argv[22]) : 1, sy1 = strip ? atof(argv[23]) : 0;
    #pragma omp parallel for schedule(dynamic, 8)
    for (int j = 0; j < h; j++) {
        for (int i = 0; i < w; i++) {
            float xr = ((i + 0.5f) / SS - ox) / scale, up = (oy - (j + 0.5f) / SS) / scale;
            V on = WORLD(xr, 0.0f, up);
            V eye = eye0;
            V rd = norm(add(on, mul(eye, -1)));
            if (strip) {
                float r = (j + 0.5f) / SS;
                float wy = r < split ? sy0 + (sys - sy0) * r / split : sys + (sy1 - sys) * (r - split) / (H - split);
                eye = v(((i + 0.5f) / SS / W - 0.5f) * STRIP_WIDE, wy, 100.0f);
                rd = v(0, 0.0001f, -1);
            }
            /* March from just outside the case's box. */
            float t = 0, hit = -1;
            {
                float lo = 0, hi = 1e9f;
                const float bmin[3] = {-136, -8, -1}, bmax[3] = {136, 196, 84};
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
                /* Fading out where the face turns up into the top. */
                s[3] *= smooth(0.12f, 0.30f, -n.y);
                for (int c = 0; c < 3; c++) col[c] = col[c] * (1 - s[3]) + s[c] * s[3];
                if (fabsf(p.x) < PLATE_HX && p.z > PLATE_Z0 && p.z < PLATE_Z1 + 3 && s[3] > 0.5f) { gloss = 0.9f; shine = 90; }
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
