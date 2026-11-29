/* bench <m> <t> <p_pct...>: Linux lib/bch.c single-thread decode time per block (us) and WER.
 * Pool of 4096 noisy blocks; after 3 warm-up passes, each run copies the pool, then times decode + applying the corrections
 * on the copy; median of 7 runs of the mean time per block (the method of eg_cyclic_bench's latency
 * mode). The code is shortened to whole data bytes, as lib/bch.c requires. */
#include <linux/bch.h> /* pulls in compat.h through the shim linux/types.h */
#include <stdlib.h>
#include <string.h>
#include <stdio.h>
#include <time.h>
#define POOL 4096
static uint64_t rs = 0x9E3779B97F4A7C15ull;
static uint64_t rnd(void) { rs ^= rs >> 12; rs ^= rs << 25; rs ^= rs >> 27; return rs * 0x2545F4914F6CDD1Dull; }
static double now(void) { struct timespec t; clock_gettime(CLOCK_MONOTONIC, &t); return t.tv_sec * 1e6 + t.tv_nsec / 1e3; }
static int cmp(const void *a, const void *b) { double x = *(double *)a, y = *(double *)b; return (x > y) - (x < y); }
int main(int argc, char **argv) {
    int m = atoi(argv[1]), t = atoi(argv[2]);
    struct bch_control *bch = bch_init(m, t, 0, false);
    if (!bch) { fprintf(stderr, "bch_init failed\n"); return 1; }
    unsigned len = ((1u << m) - 1 - bch->ecc_bits) / 8, eb = bch->ecc_bytes, blk = len + eb;
    unsigned nbits = len * 8 + bch->ecc_bits;
    uint8_t *clean = malloc((size_t)POOL * blk), *noisy = malloc((size_t)POOL * blk), *work = malloc((size_t)POOL * blk);
    unsigned errloc[256];
    { /* 0.3 s busy warm-up so the scheduler moves us to a performance core at full clock */
        double t0 = now(); volatile uint64_t sink = 0;
        while (now() - t0 < 3e5) for (int i = 0; i < 100000; i++) sink += rnd();
    }
    for (int a = 3; a < argc; a++) {
        double p = atof(argv[a]) / 100.0;
        for (int i = 0; i < POOL; i++) {
            uint8_t *c = clean + (size_t)i * blk;
            for (unsigned j = 0; j < len; j++) c[j] = rnd();
            memset(c + len, 0, eb);
            bch_encode(bch, c, len, c + len);
            memcpy(noisy + (size_t)i * blk, c, blk);
            uint8_t *nz = noisy + (size_t)i * blk;
            for (unsigned b = 0; b < nbits; b++)  /* data bits, then the ecc_bits used in the ecc bytes */
                if ((rnd() >> 11) * (1.0 / 9007199254740992.0) < p) nz[b >> 3] ^= 0x80 >> (b & 7);
        }
        double runs[7]; long fails = 0, wrong = 0;
        for (int r = 0; r < 3; r++) {  /* warm-up: let the core reach full clock before timing */
            memcpy(work, noisy, (size_t)POOL * blk);
            for (int i = 0; i < POOL; i++) { uint8_t *w = work + (size_t)i * blk; bch_decode(bch, w, len, w + len, NULL, NULL, errloc); }
        }
        for (int r = 0; r < 7; r++) {
            memcpy(work, noisy, (size_t)POOL * blk);
            double t0 = now(), t1;
            for (int i = 0; i < POOL; i++) {
                uint8_t *w = work + (size_t)i * blk;
                int ne = bch_decode(bch, w, len, w + len, NULL, NULL, errloc);
                if (ne > 0) for (int e = 0; e < ne; e++) if (errloc[e] < nbits) w[errloc[e] >> 3] ^= 1 << (errloc[e] & 7);
                if (r == 0) { if (ne < 0) fails++; }
            }
            t1 = now();
            runs[r] = (t1 - t0) / POOL;
            if (r == 0) for (int i = 0; i < POOL; i++) if (memcmp(work + (size_t)i * blk, clean + (size_t)i * blk, len)) wrong++;
        }
        qsort(runs, 7, sizeof(double), cmp);
        printf("BCH(m=%d,t=%d) shortened (%u,%u) p=%.3f%% | %.3f us/block | fails %ld wrong %ld of %d\n",
               m, t, nbits, len * 8, p * 100, runs[3], fails, wrong, POOL);
    }
    return 0;
}
