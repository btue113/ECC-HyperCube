/* Minimal userspace shims so the kernel's lib/bch.c compiles unmodified (benchmark only; see run.sh). */
#pragma once
#include <stdint.h>
#include <stdbool.h>
#include <stdlib.h>
#include <string.h>
#include <errno.h>
typedef uint8_t u8; typedef uint16_t u16; typedef uint32_t u32; typedef uint64_t u64;
typedef uint32_t __be32;
#define GFP_KERNEL 0
#define kmalloc(n, f) malloc(n)
#define kzalloc(n, f) calloc(1, n)
#define kcalloc(c, n, f) calloc(c, n)
#define kmalloc_array(c, n, f) malloc((c) * (n))
#define kfree(p) free(p)
#define EXPORT_SYMBOL_GPL(x)
#define EXPORT_SYMBOL(x)
#define MODULE_LICENSE(x)
#define MODULE_AUTHOR(x)
#define MODULE_DESCRIPTION(x)
#define __init
#define __exit
#define unlikely(x) __builtin_expect(!!(x), 0)
#define likely(x) __builtin_expect(!!(x), 1)
#define DIV_ROUND_UP(n, d) (((n) + (d) - 1) / (d))
#define ARRAY_SIZE(a) (sizeof(a) / sizeof((a)[0]))
#define BITS_PER_LONG (8 * (int)sizeof(long))
#define BUILD_BUG_ON(c) ((void)sizeof(char[1 - 2 * !!(c)]))
#define min(a, b) ((a) < (b) ? (a) : (b))
#define max(a, b) ((a) > (b) ? (a) : (b))
#include <strings.h>
#define fls(x) linux_fls(x)
static inline int linux_fls(unsigned int x) { return x ? 32 - __builtin_clz(x) : 0; }
static inline int hweight32(unsigned int x) { return __builtin_popcount(x); }
static inline int hweight8(unsigned int x) { return __builtin_popcount(x & 0xff); }
static inline uint8_t bitrev8(uint8_t b) { b = (b >> 4) | (b << 4); b = ((b & 0xcc) >> 2) | ((b & 0x33) << 2); return ((b & 0xaa) >> 1) | ((b & 0x55) << 1); }
static inline uint32_t bitrev32(uint32_t x) { return ((uint32_t)bitrev8(x & 0xff) << 24) | ((uint32_t)bitrev8((x >> 8) & 0xff) << 16) | ((uint32_t)bitrev8((x >> 16) & 0xff) << 8) | bitrev8(x >> 24); }
#define cpu_to_be32(x) __builtin_bswap32(x)
#define be32_to_cpu(x) __builtin_bswap32(x)

#define WARN_ON(c) (!!(c))
#define swap(a, b) do { __typeof__(a) _t = (a); (a) = (b); (b) = _t; } while (0)
