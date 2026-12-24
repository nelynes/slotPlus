/* A console drawn from a height map, ray-marched. md.py builds and runs this: the Genesis's
 * round top, with its skirt and the necks that run round it, cannot be drawn as flat faces.
 * The script makes the height map, a colour picture seen from above (its alpha is how glossy
 * each place is) and one of the front wall.
 *
 *   relief_render W H SS YAW PITCH SCALE OX OY DIST LX LY LZ WIDE DEEP
 *                 HEIGHT.f32 HW HH PER_MM MARGIN TOP.rgba TW TH FRONT.rgba FW FH FLOOR FOOT TUCK OUT.rgba
 *
 * Millimetres: x across from the left, y front to back, z up. The height map's row 0 is
 * y = -MARGIN; the pictures' row 0 is the back edge (the top) and the wall's top edge.
 * It stands on z = FLOOR, and below FOOT the case is tucked in by TUCK all round.
 */
#include <math.h>
#include <stdio.h>
#include <stdlib.h>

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

static float *map, wide, deep, per, margin, ground, foot, tuck;
static int mw, mh;

static float height(float x, float y) {
    float u = (x + margin) * per - 0.5f, w = (y + margin) * per - 0.5f;
    if (u < 0 || w < 0 || u >= mw - 1 || w >= mh - 1) return -9;
    int i = (int)u, j = (int)w;
    float fu = u - i, fw = w - j;
    const float *p = map + (size_t)j * mw + i;
    return (p[0] * (1 - fu) + p[1] * fu) * (1 - fw) + (p[mw] * (1 - fu) + p[mw + 1] * fu) * fw;
}

static int inside(V p) {
    if (p.z < ground) return 0;
    if (p.z >= foot) return p.z < height(p.x, p.y);
    return p.x > tuck && p.x < wide - tuck && p.y > tuck && p.y < deep - tuck;
}

/* Where a ray first goes in, between `t` and `end`; below zero if it never does. */
static float hit(V o, V d, float t, float end, float step) {
    for (; t < end; t += step)
        if (inside(add(o, mul(d, t)))) {
            float a = t - step, b = t;
            for (int k = 0; k < 9; k++) {
                float m = (a + b) / 2;
                if (inside(add(o, mul(d, m)))) b = m; else a = m;
            }
            return b;
        }
    return -1;
}

static void sample(const unsigned char *img, int w, int h, float u, float y, float *out) {
    u = clampf(u - 0.5f, 0, w - 1.001f);
    y = clampf(y - 0.5f, 0, h - 1.001f);
    int i = (int)u, j = (int)y;
    float fu = u - i, fy = y - j;
    const unsigned char *p = img + ((size_t)j * w + i) * 4, *q = p + (size_t)w * 4;
    for (int c = 0; c < 4; c++)
        out[c] = ((p[c] * (1 - fu) + p[c + 4] * fu) * (1 - fy) + (q[c] * (1 - fu) + q[c + 4] * fu) * fy) / 255.0f;
}

static void *load(const char *path, size_t n) {
    FILE *f = fopen(path, "rb");
    void *p = malloc(n);
    if (!f || !p || fread(p, 1, n, f) != n) { fprintf(stderr, "cannot read %s\n", path); exit(1); }
    fclose(f);
    return p;
}

int main(int argc, char **argv) {
    if (argc != 30) { fprintf(stderr, "29 arguments wanted, %d given\n", argc - 1); return 1; }
    char **a = argv + 1;
    int W = atoi(a[0]) * atoi(a[2]), H = atoi(a[1]) * atoi(a[2]);
    float ss = atof(a[2]), yaw = atof(a[3]) * M_PI / 180, pitch = atof(a[4]) * M_PI / 180;
    float scale = atof(a[5]), ox = atof(a[6]), oy = atof(a[7]), dist = atof(a[8]);
    V light = norm(v(atof(a[9]), atof(a[10]), atof(a[11])));
    wide = atof(a[12]); deep = atof(a[13]);
    mw = atoi(a[15]); mh = atoi(a[16]); per = atof(a[17]); margin = atof(a[18]);
    map = load(a[14], (size_t)mw * mh * 4);
    int tw = atoi(a[20]), th = atoi(a[21]), fw = atoi(a[23]), fh = atoi(a[24]);
    unsigned char *top = load(a[19], (size_t)tw * th * 4), *front = load(a[22], (size_t)fw * fh * 4);
    ground = atof(a[25]); foot = atof(a[26]); tuck = atof(a[27]);
    float wall = (float)fh / fw * wide; /* how tall the wall's picture is */
    float cy = cosf(yaw), sy = sinf(yaw), cp = cosf(pitch), sp = sinf(pitch);
    unsigned char *out = calloc((size_t)W * H, 4);

#pragma omp parallel for schedule(dynamic, 8)
    for (int j = 0; j < H; j++)
        for (int i = 0; i < W; i++) {
            /* The eye is `dist` in front of the middle; the picture's plane goes through it. */
            float px = ((i + 0.5f) / ss - ox) / scale, pz = -((j + 0.5f) / ss - oy) / scale;
            V e = v(0, -dist, 0), q = norm(v(px, dist, pz));
            V eye = v(0, e.y * cp, -e.y * sp), dir = v(q.x, q.y * cp + q.z * sp, q.z * cp - q.y * sp);
            V o = v(eye.x * cy + eye.y * sy + wide / 2, eye.y * cy - eye.x * sy + deep / 2, eye.z);
            V d = v(dir.x * cy + dir.y * sy, dir.y * cy - dir.x * sy, dir.z);
            float t = hit(o, d, dist - 190, dist + 190, 0.35f);
            if (t < 0) continue;
            V p = add(o, mul(d, t));
            const float E = 0.3f;
            float gx = (height(p.x + E, p.y) - height(p.x - E, p.y)) / (2 * E);
            float gy = (height(p.x, p.y + E) - height(p.x, p.y - E)) / (2 * E);
            V n = norm(v(-gx, -gy, 1));
            float c[4];
            int is_wall = (p.y < 4 && p.z < wall) || p.z < foot;
            if (is_wall) {
                sample(front, fw, fh, p.x / wide * fw, (1 - p.z / wall) * fh, c);
                if (p.z < foot) n = v(0, -1, 0);
            } else {
                sample(top, tw, th, p.x / wide * tw, (1 - p.y / deep) * th, c);
            }
            float gloss = c[3];
            /* How much of the sky it sees: less at the foot of anything standing up. */
            float seen = 0;
            for (int k = 0; k < 12; k++) {
                float ang = (k + 0.5f) * (float)M_PI / 6, up = 0;
                for (int s = 1; s <= 5; s++) {
                    float r = s * s * 0.7f;
                    float rise = (height(p.x + cosf(ang) * r + n.x * 0.4f, p.y + sinf(ang) * r + n.y * 0.4f) - p.z - 0.15f) / r;
                    up = fmaxf(up, rise);
                }
                seen += 1 / sqrtf(1 + up * up);
            }
            seen = 0.35f + 0.65f * seen / 12;
            V start = add(p, mul(n, 0.5f));
            float lit = hit(start, light, 0.4f, 60, 0.6f) < 0 ? 1.0f : 0.45f;
            float diff = fmaxf(dot(n, light), 0) * lit;
            float shade = (0.40f + 0.22f * n.z) * seen + 0.62f * diff;
            /* What a glossy place mirrors: a pale room above, with a long soft light in it. */
            V r = add(d, mul(n, -2 * dot(d, n)));
            float room = 0.10f + 0.30f * smooth(-0.1f, 0.9f, r.z);
            room += 0.75f * smooth(0.50f, 0.62f, r.z) * (1 - smooth(0.70f, 0.86f, r.z)) * (0.35f + 0.65f * smooth(-0.5f, 0.4f, r.x));
            /* And a tall one in front, off to the right, down anything that stands up. */
            room += 1.3f * smooth(0.10f, 0.32f, r.x) * (1 - smooth(0.42f, 0.70f, r.x)) * smooth(0.3f, 0.9f, -r.y);
            float fres = 0.05f + 0.6f * powf(1 - clampf(-dot(d, n), 0, 1), 4);
            V h = norm(add(light, mul(d, -1)));
            float spec = powf(fmaxf(dot(n, h), 0), 8 + 70 * gloss) * (0.24f + 0.45f * gloss) * lit;
            float mirror = room * fres * (0.25f + 2.1f * gloss) * seen;
            unsigned char *w = out + ((size_t)j * W + i) * 4;
            for (int k = 0; k < 3; k++) {
                float lin = powf(c[k], 2.2f) * shade * 1.05f + spec * 0.5f + mirror * 0.45f;
                w[k] = (unsigned char)(255 * clampf(powf(lin, 1 / 2.2f), 0, 1) + 0.5f);
            }
            w[3] = 255;
        }
    FILE *f = fopen(a[28], "wb");
    if (!f || fwrite(out, 4, (size_t)W * H, f) != (size_t)W * H) return 1;
    return fclose(f);
}
