window.BENCHMARK_DATA = {
  "lastUpdate": 1796971258393,
  "repoUrl": "https://github.com/btue113/ECC-HyperCube",
  "entries": {
    "ecc-hypercube decode time": [
      {
        "commit": {
          "author": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "committer": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "distinct": true,
          "id": "a56c800640fa1efb4d172ae53e3444218308ad5e",
          "message": "Rewrite ECC-HyperCube in Rust\n\nPort of the 2013 C++ Reed-Muller hypercube encoder/decoder\n(github.com/bomot113/ECC-HyperCube). Output is bit-for-bit identical\nto the C++ tool; vendored Boost and gtest are no longer needed.",
          "timestamp": "2026-10-06T23:31:12-07:00",
          "tree_id": "9d9ce660c83ea6a708cee221437407cb30a300e2",
          "url": "https://github.com/btue113/ECC-HyperCube/commit/a56c800640fa1efb4d172ae53e3444218308ad5e"
        },
        "date": 1796533250169,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "hard decode (255,163) 7 flips",
            "unit": "us/word",
            "value": 17.373,
            "extra": "181.9% of baseline (raw 28.36 vs 15.60 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips p99",
            "unit": "us/word",
            "value": 18.505,
            "extra": "193.8% of baseline mean (raw 30.23 vs 15.60 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips max",
            "unit": "us/word",
            "value": 19.4,
            "extra": "203.1% of baseline mean (raw 31.59 vs 15.60 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips",
            "unit": "us/word",
            "value": 2966.312,
            "extra": "496.0% of baseline (raw 4745.08 vs 956.11 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips p99",
            "unit": "us/word",
            "value": 3066.704,
            "extra": "512.8% of baseline mean (raw 4899.22 vs 956.11 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips max",
            "unit": "us/word",
            "value": 3090.62,
            "extra": "516.8% of baseline mean (raw 4949.10 vs 956.11 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "committer": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "distinct": true,
          "id": "8f0577c0df9dba301d0ef7043fc6db97ee81d9bd",
          "message": "Add reference test against the original algorithm\n\ntests/reference.rs is a direct port of the 2013 C++ decoder: explicit\ncube element enumeration, Reed's majority vote over 2^(m-r)-1 parallel\ncubes, and level-by-level cancellation. The library is checked against\nit for every (m, p) with m <= 10, on clean codewords, codewords with\nup to half their bits flipped, and uniformly random words.\n\nWords beyond the error bound matter here: within the bound any correct\ndecoder returns the same message, but beyond it only an exact\nreimplementation of the voting order and tie behaviour does. This is\nthe oracle the following performance commits are checked against.\n\nReference: I. S. Reed, \"A class of multiple-error-correcting codes and\nthe decoding scheme\", Trans. IRE PGIT-4, pp. 38-49, 1954.",
          "timestamp": "2026-10-07T19:20:42-07:00",
          "tree_id": "d8cf1e44084864c2d747125ee955b7d09e6b766e",
          "url": "https://github.com/btue113/ECC-HyperCube/commit/8f0577c0df9dba301d0ef7043fc6db97ee81d9bd"
        },
        "date": 1796533485645,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "hard decode (255,163) 7 flips",
            "unit": "us/word",
            "value": 17.368,
            "extra": "181.9% of baseline (raw 28.38 vs 15.58 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips p99",
            "unit": "us/word",
            "value": 18.525,
            "extra": "194.0% of baseline mean (raw 30.24 vs 15.58 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips max",
            "unit": "us/word",
            "value": 19.354,
            "extra": "202.7% of baseline mean (raw 31.62 vs 15.58 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips",
            "unit": "us/word",
            "value": 2966.404,
            "extra": "496.0% of baseline (raw 4741.45 vs 956.91 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips p99",
            "unit": "us/word",
            "value": 3060.837,
            "extra": "511.8% of baseline mean (raw 4895.23 vs 956.91 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips max",
            "unit": "us/word",
            "value": 3092.21,
            "extra": "517.1% of baseline mean (raw 4935.42 vs 956.91 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "committer": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "distinct": true,
          "id": "5c8ff6c04f7c178e61f195ef608ac5583be600ba",
          "message": "Relicense under MIT OR Apache-2.0\n\nThe Rust rewrite moves from GPL-2.0-or-later to the Rust ecosystem's\nusual dual license, MIT OR Apache-2.0, so it can be used in\npermissively licensed and commercial projects.\n\nTue Bui is the sole author of every commit here and of the original\n2013 C++ code (bomot113/ECC-HyperCube), so the relicensing needs no\nother contributor's consent. The original C++ release stays available\nunder GPL-2.0-or-later; relicensing doesn't revoke the terms already\ngranted to copies of it.\n\n- LICENSE (GPL-2.0) replaced by LICENSE-MIT and LICENSE-APACHE, the\n  latter downloaded verbatim from apache.org\n- Cargo.toml: license = \"MIT OR Apache-2.0\"\n- README: license section with the standard contribution clause, and a\n  note on the original C++ release's license",
          "timestamp": "2026-10-08T23:16:54-07:00",
          "tree_id": "c8aa44dcebae56d6b5b33e7c1d5e8f9f0adc58c2",
          "url": "https://github.com/btue113/ECC-HyperCube/commit/5c8ff6c04f7c178e61f195ef608ac5583be600ba"
        },
        "date": 1796533720986,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "hard decode (255,163) 7 flips",
            "unit": "us/word",
            "value": 17.398,
            "extra": "182.2% of baseline (raw 28.36 vs 15.59 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips p99",
            "unit": "us/word",
            "value": 18.521,
            "extra": "193.9% of baseline mean (raw 30.24 vs 15.59 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips max",
            "unit": "us/word",
            "value": 19.302,
            "extra": "202.1% of baseline mean (raw 31.47 vs 15.59 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips",
            "unit": "us/word",
            "value": 2961.586,
            "extra": "495.2% of baseline (raw 4740.10 vs 956.15 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips p99",
            "unit": "us/word",
            "value": 3056.573,
            "extra": "511.1% of baseline mean (raw 4891.71 vs 956.15 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips max",
            "unit": "us/word",
            "value": 3087.853,
            "extra": "516.4% of baseline mean (raw 4935.94 vs 956.15 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "committer": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "distinct": true,
          "id": "e654e83c8e32be992ca5a1b6c31680fcd300d509",
          "message": "README: history of the 2013 original and links to the blog",
          "timestamp": "2026-10-09T23:23:08-07:00",
          "tree_id": "6e8b94035cf732463acedfdcc54fd18dafcc3961",
          "url": "https://github.com/btue113/ECC-HyperCube/commit/e654e83c8e32be992ca5a1b6c31680fcd300d509"
        },
        "date": 1796533956268,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "hard decode (255,163) 7 flips",
            "unit": "us/word",
            "value": 17.329,
            "extra": "181.5% of baseline (raw 28.34 vs 15.61 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips p99",
            "unit": "us/word",
            "value": 18.517,
            "extra": "193.9% of baseline mean (raw 30.25 vs 15.61 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips max",
            "unit": "us/word",
            "value": 19.351,
            "extra": "202.6% of baseline mean (raw 31.59 vs 15.61 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips",
            "unit": "us/word",
            "value": 2970.546,
            "extra": "496.7% of baseline (raw 4745.89 vs 954.39 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips p99",
            "unit": "us/word",
            "value": 3063.243,
            "extra": "512.2% of baseline mean (raw 4888.78 vs 954.39 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips max",
            "unit": "us/word",
            "value": 3096.461,
            "extra": "517.8% of baseline mean (raw 4944.26 vs 954.39 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "committer": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "distinct": true,
          "id": "afb6bb6638c6ad679e96f685a18e1fc93e027c46",
          "message": "README: where to ask questions",
          "timestamp": "2026-10-10T19:42:41-07:00",
          "tree_id": "086fc020274ae056ba1b9cf8bb07f16c7539d388",
          "url": "https://github.com/btue113/ECC-HyperCube/commit/afb6bb6638c6ad679e96f685a18e1fc93e027c46"
        },
        "date": 1796534191552,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "hard decode (255,163) 7 flips",
            "unit": "us/word",
            "value": 17.364,
            "extra": "181.8% of baseline (raw 28.34 vs 15.59 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips p99",
            "unit": "us/word",
            "value": 18.533,
            "extra": "194.1% of baseline mean (raw 30.23 vs 15.59 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips max",
            "unit": "us/word",
            "value": 19.381,
            "extra": "202.9% of baseline mean (raw 31.70 vs 15.59 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips",
            "unit": "us/word",
            "value": 2970.131,
            "extra": "496.7% of baseline (raw 4744.87 vs 955.34 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips p99",
            "unit": "us/word",
            "value": 3064.859,
            "extra": "512.5% of baseline mean (raw 4897.28 vs 955.34 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips max",
            "unit": "us/word",
            "value": 3087.756,
            "extra": "516.3% of baseline mean (raw 4934.26 vs 955.34 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "committer": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "distinct": true,
          "id": "3dd5a553614039914367373be16fab48f864355c",
          "message": "README: contact@tuebui.com",
          "timestamp": "2026-10-10T19:51:24-07:00",
          "tree_id": "69faccc1a061ef8b714f02235ae17c3f2d48186a",
          "url": "https://github.com/btue113/ECC-HyperCube/commit/3dd5a553614039914367373be16fab48f864355c"
        },
        "date": 1796534426987,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "hard decode (255,163) 7 flips",
            "unit": "us/word",
            "value": 17.368,
            "extra": "181.9% of baseline (raw 28.35 vs 15.59 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips p99",
            "unit": "us/word",
            "value": 18.52,
            "extra": "193.9% of baseline mean (raw 30.23 vs 15.59 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips max",
            "unit": "us/word",
            "value": 21.174,
            "extra": "221.7% of baseline mean (raw 34.54 vs 15.59 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips",
            "unit": "us/word",
            "value": 2969.28,
            "extra": "496.5% of baseline (raw 4742.39 vs 955.15 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips p99",
            "unit": "us/word",
            "value": 3062.434,
            "extra": "512.1% of baseline mean (raw 4893.23 vs 955.15 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips max",
            "unit": "us/word",
            "value": 3097.303,
            "extra": "517.9% of baseline mean (raw 4947.43 vs 955.15 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "committer": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "distinct": true,
          "id": "20930b76614f02c90771c53fb4385ab72970daea",
          "message": "README: new blog addresses",
          "timestamp": "2026-10-11T15:17:34-07:00",
          "tree_id": "e302711ab712d035eb0f3f1ce4b01a02b7cc39bf",
          "url": "https://github.com/btue113/ECC-HyperCube/commit/20930b76614f02c90771c53fb4385ab72970daea"
        },
        "date": 1796534662280,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "hard decode (255,163) 7 flips",
            "unit": "us/word",
            "value": 17.386,
            "extra": "182.0% of baseline (raw 28.36 vs 15.58 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips p99",
            "unit": "us/word",
            "value": 18.539,
            "extra": "194.1% of baseline mean (raw 30.23 vs 15.58 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips max",
            "unit": "us/word",
            "value": 19.291,
            "extra": "202.0% of baseline mean (raw 31.53 vs 15.58 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips",
            "unit": "us/word",
            "value": 2965.458,
            "extra": "495.9% of baseline (raw 4740.42 vs 955.71 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips p99",
            "unit": "us/word",
            "value": 3062.804,
            "extra": "512.2% of baseline mean (raw 4894.35 vs 955.71 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips max",
            "unit": "us/word",
            "value": 3083.771,
            "extra": "515.7% of baseline mean (raw 4926.40 vs 955.71 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "committer": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "distinct": true,
          "id": "178cb027701c303011739bb2c1bdba05cfde2cf7",
          "message": "Speed up the 2013 algorithm without changing it\n\nSame unit cubes, parallel-cube votes in the same order, same majority and the\nsame level-by-level cancellation; only the arithmetic is cheaper:\n\n- a superset XOR transform computes all unit-cube parities at once, for\n  encoding, the clean-word check, cancellation and data recovery\n  (O(m 2^m) instead of one cube at a time);\n- voting packs vertices into 64-bit words, so one masked popcount covers a\n  voting cube's lowest six dimensions;\n- voting patterns are stored once per vertex weight, and full voter lists are\n  built only on request.\n\ntests/reference.rs (all m <= 10, words beyond the error bound) and a 1,134-job\ncross-check against v0.2-plain-port (m = 2-15) give identical output. Adds\nbenches/codec.rs.",
          "timestamp": "2026-10-27T22:18:25-07:00",
          "tree_id": "13b3075c782c7be883d3bf561c7b60d72f727723",
          "url": "https://github.com/btue113/ECC-HyperCube/commit/178cb027701c303011739bb2c1bdba05cfde2cf7"
        },
        "date": 1796534776809,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "hard decode (255,163) 7 flips",
            "unit": "us/word",
            "value": 9.038,
            "extra": "94.6% of baseline (raw 14.77 vs 15.60 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips p99",
            "unit": "us/word",
            "value": 9.936,
            "extra": "104.0% of baseline mean (raw 16.23 vs 15.60 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips max",
            "unit": "us/word",
            "value": 10.636,
            "extra": "111.4% of baseline mean (raw 17.40 vs 15.60 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips",
            "unit": "us/word",
            "value": 595.38,
            "extra": "99.6% of baseline (raw 950.53 vs 954.73 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips p99",
            "unit": "us/word",
            "value": 622.98,
            "extra": "104.2% of baseline mean (raw 994.24 vs 954.73 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips max",
            "unit": "us/word",
            "value": 635.666,
            "extra": "106.3% of baseline mean (raw 1014.53 vs 954.73 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "committer": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "distinct": true,
          "id": "2eb213538e5d955f803f8d22c5badc16bc9a231a",
          "message": "Add recursive hypercube SCL soft-decision decoder",
          "timestamp": "2026-10-29T21:11:18-07:00",
          "tree_id": "735df96d31612ed29cc126aa836be3baf7e38b5b",
          "url": "https://github.com/btue113/ECC-HyperCube/commit/2eb213538e5d955f803f8d22c5badc16bc9a231a"
        },
        "date": 1796534958857,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "hard decode (255,163) 7 flips",
            "unit": "us/word",
            "value": 9.169,
            "extra": "96.0% of baseline (raw 14.96 vs 15.59 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips p99",
            "unit": "us/word",
            "value": 10.068,
            "extra": "105.4% of baseline mean (raw 16.44 vs 15.59 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips max",
            "unit": "us/word",
            "value": 10.804,
            "extra": "113.1% of baseline mean (raw 17.62 vs 15.59 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips",
            "unit": "us/word",
            "value": 583.198,
            "extra": "97.5% of baseline (raw 932.02 vs 955.69 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips p99",
            "unit": "us/word",
            "value": 612.377,
            "extra": "102.4% of baseline mean (raw 979.19 vs 955.69 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips max",
            "unit": "us/word",
            "value": 625.22,
            "extra": "104.6% of baseline mean (raw 999.64 vs 955.69 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB",
            "unit": "us/word",
            "value": 201.835,
            "extra": "1249.0% of baseline (raw 305.45 vs 24.66 us/word); 26 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB p99",
            "unit": "us/word",
            "value": 204.44,
            "extra": "1265.1% of baseline mean (raw 310.52 vs 24.66 us/word); 26 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB max",
            "unit": "us/word",
            "value": 209.546,
            "extra": "1296.7% of baseline mean (raw 319.04 vs 24.66 us/word); 26 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "committer": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "distinct": true,
          "id": "78489d007b470b682e067a2a2db5137f6f6fecde",
          "message": "Optimize SCL soft decoder with reusable workspace and min-sum",
          "timestamp": "2026-10-31T13:35:35-07:00",
          "tree_id": "1368d2b35d0869626cc7e581e77add0c8a0db0d4",
          "url": "https://github.com/btue113/ECC-HyperCube/commit/78489d007b470b682e067a2a2db5137f6f6fecde"
        },
        "date": 1796535086985,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "hard decode (255,163) 7 flips",
            "unit": "us/word",
            "value": 9.128,
            "extra": "95.6% of baseline (raw 14.88 vs 15.57 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips p99",
            "unit": "us/word",
            "value": 10.042,
            "extra": "105.2% of baseline mean (raw 16.38 vs 15.57 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips max",
            "unit": "us/word",
            "value": 10.723,
            "extra": "112.3% of baseline mean (raw 17.55 vs 15.57 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips",
            "unit": "us/word",
            "value": 583.09,
            "extra": "97.5% of baseline (raw 930.84 vs 954.89 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips p99",
            "unit": "us/word",
            "value": 612.224,
            "extra": "102.4% of baseline mean (raw 977.28 vs 954.89 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips max",
            "unit": "us/word",
            "value": 625.449,
            "extra": "104.6% of baseline mean (raw 998.70 vs 954.89 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB",
            "unit": "us/word",
            "value": 40.351,
            "extra": "249.7% of baseline (raw 61.41 vs 24.57 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB p99",
            "unit": "us/word",
            "value": 41.602,
            "extra": "257.4% of baseline mean (raw 63.30 vs 24.57 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB max",
            "unit": "us/word",
            "value": 42.446,
            "extra": "262.7% of baseline mean (raw 64.77 vs 24.57 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "committer": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "distinct": true,
          "id": "f3c3da934a97d7372921b6063f491e3d1746bef5",
          "message": "Keep the library to long-published RM techniques\n\nMove the CRC-on-parity-shell (with_crc, beta_weight) and PAC (with_pac)\nconstructions out of the library into benches/polar_5g.rs as comparison\nbaselines (PolarCode5G::rm_crc / rm_pac with a certified PAC decoder and a\nstartup self-check), since they rely on techniques covered by active\npatents. The library keeps RM encoding, the 2013 majority voter, recursive\nlist decoding, the automorphism ensemble and the ML certificate.\n\nExclude the comparison benchmark and the root brainstorming notes and\nfigures from the published package.\n\nBump to 0.4.0 and update CITATION.cff (release date, author email, and the\nSoftware Heritage snapshot of the 2013 repository).\n\nRework the README around why the crate matters: headline results against\n5G NR polar codes with caveats, the geometric teaching angle, and prior art\nfor the automorphism ensemble and ML certificate. Drop the plain-port speed\ntable and unlink blog parts that are not yet published.",
          "timestamp": "2026-11-20T15:41:18-08:00",
          "tree_id": "bdfc6447c39d28299490c09620f98441b9ce04db",
          "url": "https://github.com/btue113/ECC-HyperCube/commit/f3c3da934a97d7372921b6063f491e3d1746bef5"
        },
        "date": 1796535311095,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "hard decode (255,163) 7 flips",
            "unit": "us/word",
            "value": 9.152,
            "extra": "95.8% of baseline (raw 14.97 vs 15.62 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips p99",
            "unit": "us/word",
            "value": 10.098,
            "extra": "105.7% of baseline mean (raw 16.49 vs 15.62 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips max",
            "unit": "us/word",
            "value": 10.792,
            "extra": "113.0% of baseline mean (raw 17.65 vs 15.62 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips",
            "unit": "us/word",
            "value": 596.946,
            "extra": "99.8% of baseline (raw 954.28 vs 955.63 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips p99",
            "unit": "us/word",
            "value": 625.214,
            "extra": "104.5% of baseline mean (raw 999.26 vs 955.63 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips max",
            "unit": "us/word",
            "value": 638.76,
            "extra": "106.8% of baseline mean (raw 1020.65 vs 955.63 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB",
            "unit": "us/word",
            "value": 40.791,
            "extra": "252.4% of baseline (raw 61.90 vs 24.51 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB p99",
            "unit": "us/word",
            "value": 42.068,
            "extra": "260.3% of baseline mean (raw 63.86 vs 24.51 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB max",
            "unit": "us/word",
            "value": 45.053,
            "extra": "278.8% of baseline mean (raw 68.33 vs 24.51 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB",
            "unit": "us/word",
            "value": 49.46,
            "extra": "486.8% of baseline (raw 75.93 vs 15.63 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB p99",
            "unit": "us/word",
            "value": 125.741,
            "extra": "1237.6% of baseline mean (raw 193.73 vs 15.63 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB max",
            "unit": "us/word",
            "value": 291.239,
            "extra": "2866.5% of baseline mean (raw 448.07 vs 15.63 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB",
            "unit": "us/word",
            "value": 155.948,
            "extra": "484.8% of baseline (raw 237.86 vs 49.07 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB p99",
            "unit": "us/word",
            "value": 411.893,
            "extra": "1280.4% of baseline mean (raw 627.82 vs 49.07 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB max",
            "unit": "us/word",
            "value": 845.41,
            "extra": "2627.9% of baseline mean (raw 1285.36 vs 49.07 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB",
            "unit": "us/word",
            "value": 1159.579,
            "extra": "598.7% of baseline (raw 1860.31 vs 310.85 us/word); 2 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB p99",
            "unit": "us/word",
            "value": 1496.032,
            "extra": "772.4% of baseline mean (raw 2397.28 vs 310.85 us/word); 2 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB max",
            "unit": "us/word",
            "value": 1512.952,
            "extra": "781.2% of baseline mean (raw 2428.26 vs 310.85 us/word); 2 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "committer": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "distinct": true,
          "id": "ad4fda7d0ab96d919880f62b1347a5bce963b0a6",
          "message": "Vectorize the soft list decoder in safe Rust\n\nReplace SclDecoder with ListDecoder<L>, which stores the L list paths\nside by side (one [f32; L] per vertex) so every f, g and combine step is\none loop over L values that the compiler vectorizes. No unsafe code and\nno platform intrinsics. List sizes round up to a power of two, at most 256.\n\nSubtrees that are all frozen, a repetition code RM(0, d), or (greedy\nonly) all free RM(d, d) are finished in one step, as in Dumer's\nrecursive decoding of RM codes (2004, 2006).\n\nSingle-thread speedup over the previous decoder: 1.3-1.9x (e.g.\n(256,93) 32x8 ensemble 111 -> 71 us). Decoded words and certificates\nmatch the previous decoder on 51,500 test frames except for two float32\nnear-ties; no new certificates.\n\nAdds benches/simd_bench.rs for single-thread timing.",
          "timestamp": "2026-11-20T15:55:51-08:00",
          "tree_id": "05ab1e9c707df09045cf96e1af6b171d940f8851",
          "url": "https://github.com/btue113/ECC-HyperCube/commit/ad4fda7d0ab96d919880f62b1347a5bce963b0a6"
        },
        "date": 1796535482804,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "hard decode (255,163) 7 flips",
            "unit": "us/word",
            "value": 9.154,
            "extra": "95.8% of baseline (raw 14.94 vs 15.57 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips p99",
            "unit": "us/word",
            "value": 10.067,
            "extra": "105.4% of baseline mean (raw 16.42 vs 15.57 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips max",
            "unit": "us/word",
            "value": 10.81,
            "extra": "113.2% of baseline mean (raw 17.64 vs 15.57 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips",
            "unit": "us/word",
            "value": 583.925,
            "extra": "97.6% of baseline (raw 934.39 vs 956.40 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips p99",
            "unit": "us/word",
            "value": 612.938,
            "extra": "102.5% of baseline mean (raw 980.45 vs 956.40 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips max",
            "unit": "us/word",
            "value": 626.885,
            "extra": "104.8% of baseline mean (raw 1002.34 vs 956.40 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB",
            "unit": "us/word",
            "value": 20.274,
            "extra": "125.5% of baseline (raw 30.78 vs 24.51 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB p99",
            "unit": "us/word",
            "value": 21.461,
            "extra": "132.8% of baseline mean (raw 32.55 vs 24.51 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB max",
            "unit": "us/word",
            "value": 22.365,
            "extra": "138.4% of baseline mean (raw 33.92 vs 24.51 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB",
            "unit": "us/word",
            "value": 24.868,
            "extra": "244.8% of baseline (raw 38.18 vs 15.60 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB p99",
            "unit": "us/word",
            "value": 63.381,
            "extra": "623.8% of baseline mean (raw 97.22 vs 15.60 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB max",
            "unit": "us/word",
            "value": 145.985,
            "extra": "1436.9% of baseline mean (raw 224.24 vs 15.60 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB",
            "unit": "us/word",
            "value": 78.949,
            "extra": "245.4% of baseline (raw 120.33 vs 49.03 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB p99",
            "unit": "us/word",
            "value": 207.932,
            "extra": "646.4% of baseline mean (raw 317.35 vs 49.03 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB max",
            "unit": "us/word",
            "value": 433.929,
            "extra": "1348.9% of baseline mean (raw 662.03 vs 49.03 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB",
            "unit": "us/word",
            "value": 537.241,
            "extra": "277.4% of baseline (raw 862.51 vs 310.94 us/word); 2 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB p99",
            "unit": "us/word",
            "value": 713.475,
            "extra": "368.4% of baseline mean (raw 1145.11 vs 310.94 us/word); 2 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB max",
            "unit": "us/word",
            "value": 747.35,
            "extra": "385.9% of baseline mean (raw 1200.11 vs 310.94 us/word); 2 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "committer": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "distinct": true,
          "id": "0e17bf453dc9e2fa2f232f5a8930ae3d8ff649a2",
          "message": "Add nested Plotkin automorphism-ensemble decoding for n >= 512\n\nFor cw_dims >= 9 (n >= 512) and 2 <= r <= m - 2, decode_soft_ensemble runs copy 0 as plain SCL on the whole cube (preserving the never-worse-than-SCL guarantee and pruned_bound ML certificate), then recurses one Plotkin split deep: RM(r, m) = (c1 ^ u, c1) with inner ensembles on u in RM(r-1, m-1) and c1 in RM(r, m-1) inside each outer GA(m, 2) relabelling.\n\nAt n = 512, pure RM matches or beats AFF3CT 5G polar + CRC11 SCL-32 on WER across (512, 130) and (512, 256) (300k-word runs) at 2-5x the time per word.",
          "timestamp": "2026-11-21T00:52:54-08:00",
          "tree_id": "a3c2fd45bcbcc500905c6aa0e69f09c469dc0eae",
          "url": "https://github.com/btue113/ECC-HyperCube/commit/0e17bf453dc9e2fa2f232f5a8930ae3d8ff649a2"
        },
        "date": 1796535660994,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "hard decode (255,163) 7 flips",
            "unit": "us/word",
            "value": 9.512,
            "extra": "99.6% of baseline (raw 15.54 vs 15.60 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips p99",
            "unit": "us/word",
            "value": 10.453,
            "extra": "109.5% of baseline mean (raw 17.07 vs 15.60 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips max",
            "unit": "us/word",
            "value": 11.251,
            "extra": "117.8% of baseline mean (raw 18.35 vs 15.60 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips",
            "unit": "us/word",
            "value": 597.785,
            "extra": "100.0% of baseline (raw 955.18 vs 955.54 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips p99",
            "unit": "us/word",
            "value": 626.619,
            "extra": "104.8% of baseline mean (raw 1001.25 vs 955.54 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips max",
            "unit": "us/word",
            "value": 640.657,
            "extra": "107.1% of baseline mean (raw 1023.83 vs 955.54 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB",
            "unit": "us/word",
            "value": 20.18,
            "extra": "124.9% of baseline (raw 30.89 vs 24.70 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB p99",
            "unit": "us/word",
            "value": 21.373,
            "extra": "132.3% of baseline mean (raw 32.73 vs 24.70 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB max",
            "unit": "us/word",
            "value": 22.529,
            "extra": "139.4% of baseline mean (raw 34.35 vs 24.70 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB",
            "unit": "us/word",
            "value": 24.873,
            "extra": "244.8% of baseline (raw 38.30 vs 15.58 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB p99",
            "unit": "us/word",
            "value": 63.24,
            "extra": "622.4% of baseline mean (raw 97.52 vs 15.58 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB max",
            "unit": "us/word",
            "value": 145.626,
            "extra": "1433.3% of baseline mean (raw 223.49 vs 15.58 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB",
            "unit": "us/word",
            "value": 79.274,
            "extra": "246.4% of baseline (raw 120.70 vs 48.95 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB p99",
            "unit": "us/word",
            "value": 208.358,
            "extra": "647.7% of baseline mean (raw 317.28 vs 48.95 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB max",
            "unit": "us/word",
            "value": 434.978,
            "extra": "1352.1% of baseline mean (raw 664.48 vs 48.95 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB",
            "unit": "us/word",
            "value": 651.994,
            "extra": "336.6% of baseline (raw 1048.26 vs 311.41 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB p99",
            "unit": "us/word",
            "value": 1084.355,
            "extra": "559.9% of baseline mean (raw 1744.87 vs 311.41 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB max",
            "unit": "us/word",
            "value": 1160.773,
            "extra": "599.3% of baseline mean (raw 1862.54 vs 311.41 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "committer": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "distinct": true,
          "id": "ba1e74881dfcb4e8a89f88f05ad70cf654d92088",
          "message": "Decode first-order RM subtrees in one FWHT step\n\nThe list decoder now finishes RM(1, d) subtrees (d >= 2) with a fast\nWalsh-Hadamard transform (Green 1966; Dumer 2004): one transform scores\nall 2^(d+1) codewords per path, and each path forks once into its best\ncandidates instead of once per information bit. The leaf is exact, so the\npruned bound stays a valid ML certificate, and RM(1, m) decodes as ML.\n\nsimd_bench (single thread, median of 3): 1.00-1.16x faster, never slower;\nsingle-SCL word errors drop 12-18% (e.g. (256,93) L=8: 499 -> 407).\nThe Walsh index is stored as u32 so subtrees up to MAX_DIMS fit; the new\ntest covers RM(1, 15..17).",
          "timestamp": "2026-11-21T01:10:36-08:00",
          "tree_id": "e85377ffd387d03f7de74467374c0a12e89adc36",
          "url": "https://github.com/btue113/ECC-HyperCube/commit/ba1e74881dfcb4e8a89f88f05ad70cf654d92088"
        },
        "date": 1796535830261,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "hard decode (255,163) 7 flips",
            "unit": "us/word",
            "value": 9.239,
            "extra": "96.7% of baseline (raw 15.07 vs 15.60 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips p99",
            "unit": "us/word",
            "value": 10.167,
            "extra": "106.5% of baseline mean (raw 16.60 vs 15.60 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips max",
            "unit": "us/word",
            "value": 10.937,
            "extra": "114.5% of baseline mean (raw 17.87 vs 15.60 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips",
            "unit": "us/word",
            "value": 592.449,
            "extra": "99.1% of baseline (raw 945.88 vs 955.13 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips p99",
            "unit": "us/word",
            "value": 622.322,
            "extra": "104.1% of baseline mean (raw 993.66 vs 955.13 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips max",
            "unit": "us/word",
            "value": 635.323,
            "extra": "106.2% of baseline mean (raw 1014.72 vs 955.13 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB",
            "unit": "us/word",
            "value": 16.111,
            "extra": "99.7% of baseline (raw 24.43 vs 24.52 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB p99",
            "unit": "us/word",
            "value": 17.015,
            "extra": "105.3% of baseline mean (raw 25.82 vs 24.52 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB max",
            "unit": "us/word",
            "value": 17.731,
            "extra": "109.7% of baseline mean (raw 26.89 vs 24.52 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB",
            "unit": "us/word",
            "value": 19.935,
            "extra": "196.2% of baseline (raw 30.57 vs 15.58 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB p99",
            "unit": "us/word",
            "value": 50.47,
            "extra": "496.8% of baseline mean (raw 77.24 vs 15.58 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB max",
            "unit": "us/word",
            "value": 116.275,
            "extra": "1144.4% of baseline mean (raw 178.18 vs 15.58 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB",
            "unit": "us/word",
            "value": 65.638,
            "extra": "204.0% of baseline (raw 100.43 vs 49.22 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB p99",
            "unit": "us/word",
            "value": 171.767,
            "extra": "533.9% of baseline mean (raw 262.80 vs 49.22 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB max",
            "unit": "us/word",
            "value": 360.425,
            "extra": "1120.4% of baseline mean (raw 552.23 vs 49.22 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB",
            "unit": "us/word",
            "value": 530.565,
            "extra": "273.9% of baseline (raw 849.82 vs 310.83 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB p99",
            "unit": "us/word",
            "value": 882.878,
            "extra": "455.8% of baseline mean (raw 1415.19 vs 310.83 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB max",
            "unit": "us/word",
            "value": 964.682,
            "extra": "498.1% of baseline mean (raw 1544.11 vs 310.83 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "committer": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "distinct": true,
          "id": "70a02380f53a814eda4254b70a44870a16d8f82e",
          "message": "Stop ensemble early when runner-up costs > 1.8x best\n\nAdds EARLY_STOP_COST_RATIO = 1.8 for list_size >= 4 in flat and nested ensemble decoding: when runner_up_cost > 1.8 * best_cost, exit early without running more copies.\n\nScale-invariant (no SNR estimate, no CRC, no extra compute). Across 1.25M test frames spanning n = 128..1024 (L = 4 and L = 8), 1.8 added zero extra errors while cutting decode time by 1.1-1.85x (e.g. (256,93) 2.5 dB 8x32: 100 -> 73 us; (512,256) 3.0 dB 4x16: 299 -> 174 us, 8x32: 419 -> 226 us).",
          "timestamp": "2026-11-21T22:03:06-08:00",
          "tree_id": "d9826fc651c269947e9b9bfa3e512ae0f712a4d4",
          "url": "https://github.com/btue113/ECC-HyperCube/commit/70a02380f53a814eda4254b70a44870a16d8f82e"
        },
        "date": 1796535984912,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "hard decode (255,163) 7 flips",
            "unit": "us/word",
            "value": 9.279,
            "extra": "97.2% of baseline (raw 15.14 vs 15.58 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips p99",
            "unit": "us/word",
            "value": 10.219,
            "extra": "107.0% of baseline mean (raw 16.69 vs 15.58 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips max",
            "unit": "us/word",
            "value": 11.061,
            "extra": "115.8% of baseline mean (raw 18.02 vs 15.58 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips",
            "unit": "us/word",
            "value": 593.176,
            "extra": "99.2% of baseline (raw 947.38 vs 955.28 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips p99",
            "unit": "us/word",
            "value": 621.988,
            "extra": "104.0% of baseline mean (raw 993.86 vs 955.28 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips max",
            "unit": "us/word",
            "value": 635.488,
            "extra": "106.3% of baseline mean (raw 1014.96 vs 955.28 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB",
            "unit": "us/word",
            "value": 16.231,
            "extra": "100.4% of baseline (raw 24.60 vs 24.50 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB p99",
            "unit": "us/word",
            "value": 17.231,
            "extra": "106.6% of baseline mean (raw 26.09 vs 24.50 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB max",
            "unit": "us/word",
            "value": 17.863,
            "extra": "110.5% of baseline mean (raw 27.06 vs 24.50 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB",
            "unit": "us/word",
            "value": 19.403,
            "extra": "191.0% of baseline (raw 29.79 vs 15.58 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB p99",
            "unit": "us/word",
            "value": 50.862,
            "extra": "500.6% of baseline mean (raw 78.02 vs 15.58 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB max",
            "unit": "us/word",
            "value": 117.76,
            "extra": "1159.1% of baseline mean (raw 180.59 vs 15.58 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB",
            "unit": "us/word",
            "value": 47.865,
            "extra": "148.8% of baseline (raw 72.84 vs 49.06 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB p99",
            "unit": "us/word",
            "value": 132.236,
            "extra": "411.1% of baseline mean (raw 201.68 vs 49.06 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB max",
            "unit": "us/word",
            "value": 369.045,
            "extra": "1147.2% of baseline mean (raw 561.79 vs 49.06 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB",
            "unit": "us/word",
            "value": 266.83,
            "extra": "137.8% of baseline (raw 428.38 vs 311.00 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB p99",
            "unit": "us/word",
            "value": 887.286,
            "extra": "458.1% of baseline mean (raw 1426.65 vs 311.00 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB max",
            "unit": "us/word",
            "value": 969.252,
            "extra": "500.4% of baseline mean (raw 1556.95 vs 311.00 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "committer": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "distinct": true,
          "id": "884e60daf6225c64b13b90bf4f76bb8ac6cfc40a",
          "message": "Step 1: Add Hypercube GLDPC (Rate 3/8) with pure tanh-domain HR-FWHT SISO",
          "timestamp": "2026-11-22T01:02:43-08:00",
          "tree_id": "63537bc94ed7b4250e1c02cb540361d58f167227",
          "url": "https://github.com/btue113/ECC-HyperCube/commit/884e60daf6225c64b13b90bf4f76bb8ac6cfc40a"
        },
        "date": 1796536139954,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "hard decode (255,163) 7 flips",
            "unit": "us/word",
            "value": 9.276,
            "extra": "97.1% of baseline (raw 15.14 vs 15.59 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips p99",
            "unit": "us/word",
            "value": 10.216,
            "extra": "107.0% of baseline mean (raw 16.68 vs 15.59 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips max",
            "unit": "us/word",
            "value": 10.964,
            "extra": "114.8% of baseline mean (raw 17.93 vs 15.59 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips",
            "unit": "us/word",
            "value": 593.661,
            "extra": "99.3% of baseline (raw 948.74 vs 956.62 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips p99",
            "unit": "us/word",
            "value": 621.31,
            "extra": "103.9% of baseline mean (raw 993.55 vs 956.62 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips max",
            "unit": "us/word",
            "value": 635.647,
            "extra": "106.3% of baseline mean (raw 1015.15 vs 956.62 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB",
            "unit": "us/word",
            "value": 16.237,
            "extra": "100.5% of baseline (raw 24.61 vs 24.55 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB p99",
            "unit": "us/word",
            "value": 17.19,
            "extra": "106.4% of baseline mean (raw 26.08 vs 24.55 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB max",
            "unit": "us/word",
            "value": 17.974,
            "extra": "111.2% of baseline mean (raw 27.26 vs 24.55 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB",
            "unit": "us/word",
            "value": 19.387,
            "extra": "190.8% of baseline (raw 29.71 vs 15.58 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB p99",
            "unit": "us/word",
            "value": 50.816,
            "extra": "500.2% of baseline mean (raw 77.97 vs 15.58 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB max",
            "unit": "us/word",
            "value": 117.4,
            "extra": "1155.5% of baseline mean (raw 180.37 vs 15.58 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB",
            "unit": "us/word",
            "value": 48.089,
            "extra": "149.5% of baseline (raw 73.03 vs 48.91 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB p99",
            "unit": "us/word",
            "value": 133.786,
            "extra": "415.9% of baseline mean (raw 203.91 vs 48.91 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB max",
            "unit": "us/word",
            "value": 370.395,
            "extra": "1151.4% of baseline mean (raw 563.05 vs 48.91 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB",
            "unit": "us/word",
            "value": 266.219,
            "extra": "137.5% of baseline (raw 427.86 vs 311.84 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB p99",
            "unit": "us/word",
            "value": 889.048,
            "extra": "459.0% of baseline mean (raw 1431.45 vs 311.84 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB max",
            "unit": "us/word",
            "value": 968.423,
            "extra": "500.0% of baseline mean (raw 1558.88 vs 311.84 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "committer": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "distinct": true,
          "id": "629b0dae7f56f065b893fbf3eac016088db37769",
          "message": "Step 2: Add tanh-domain momentum damping (0.75/0.25) for iter >= 1",
          "timestamp": "2026-11-22T01:03:06-08:00",
          "tree_id": "67b87c03fba7f66c35a261265ab0a61493c6683b",
          "url": "https://github.com/btue113/ECC-HyperCube/commit/629b0dae7f56f065b893fbf3eac016088db37769"
        },
        "date": 1796536294808,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "hard decode (255,163) 7 flips",
            "unit": "us/word",
            "value": 9.272,
            "extra": "97.1% of baseline (raw 15.14 vs 15.56 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips p99",
            "unit": "us/word",
            "value": 10.22,
            "extra": "107.0% of baseline mean (raw 16.71 vs 15.56 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips max",
            "unit": "us/word",
            "value": 11.023,
            "extra": "115.4% of baseline mean (raw 17.96 vs 15.56 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips",
            "unit": "us/word",
            "value": 592.573,
            "extra": "99.1% of baseline (raw 945.77 vs 954.80 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips p99",
            "unit": "us/word",
            "value": 622.352,
            "extra": "104.1% of baseline mean (raw 993.92 vs 954.80 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips max",
            "unit": "us/word",
            "value": 635.813,
            "extra": "106.3% of baseline mean (raw 1015.16 vs 954.80 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB",
            "unit": "us/word",
            "value": 16.213,
            "extra": "100.3% of baseline (raw 24.59 vs 24.52 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB p99",
            "unit": "us/word",
            "value": 17.222,
            "extra": "106.6% of baseline mean (raw 26.09 vs 24.52 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB max",
            "unit": "us/word",
            "value": 17.784,
            "extra": "110.0% of baseline mean (raw 27.07 vs 24.52 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB",
            "unit": "us/word",
            "value": 19.353,
            "extra": "190.5% of baseline (raw 29.76 vs 15.63 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB p99",
            "unit": "us/word",
            "value": 50.769,
            "extra": "499.7% of baseline mean (raw 78.00 vs 15.63 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB max",
            "unit": "us/word",
            "value": 117.674,
            "extra": "1158.2% of baseline mean (raw 180.18 vs 15.63 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB",
            "unit": "us/word",
            "value": 47.614,
            "extra": "148.0% of baseline (raw 72.86 vs 49.20 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB p99",
            "unit": "us/word",
            "value": 132.386,
            "extra": "411.5% of baseline mean (raw 202.41 vs 49.20 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB max",
            "unit": "us/word",
            "value": 367.098,
            "extra": "1141.1% of baseline mean (raw 559.09 vs 49.20 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB",
            "unit": "us/word",
            "value": 265.895,
            "extra": "137.3% of baseline (raw 426.39 vs 311.00 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB p99",
            "unit": "us/word",
            "value": 886.663,
            "extra": "457.8% of baseline mean (raw 1424.16 vs 311.00 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB max",
            "unit": "us/word",
            "value": 964.688,
            "extra": "498.1% of baseline mean (raw 1548.53 vs 311.00 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "committer": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "distinct": true,
          "id": "5438572b68d91723ecce3609e96977317b087e7e",
          "message": "Step 3: Replace scalar f32::tanh init with Pade [5/4] + half-angle doubling",
          "timestamp": "2026-11-22T01:03:29-08:00",
          "tree_id": "9a127c56f8fd453d6b089eacbe65eeffb1b8c62c",
          "url": "https://github.com/btue113/ECC-HyperCube/commit/5438572b68d91723ecce3609e96977317b087e7e"
        },
        "date": 1796536449543,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "hard decode (255,163) 7 flips",
            "unit": "us/word",
            "value": 9.248,
            "extra": "96.8% of baseline (raw 15.12 vs 15.61 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips p99",
            "unit": "us/word",
            "value": 10.2,
            "extra": "106.8% of baseline mean (raw 16.67 vs 15.61 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips max",
            "unit": "us/word",
            "value": 10.977,
            "extra": "114.9% of baseline mean (raw 17.95 vs 15.61 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips",
            "unit": "us/word",
            "value": 592.375,
            "extra": "99.1% of baseline (raw 946.03 vs 956.68 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips p99",
            "unit": "us/word",
            "value": 621.074,
            "extra": "103.9% of baseline mean (raw 993.58 vs 956.68 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips max",
            "unit": "us/word",
            "value": 635.494,
            "extra": "106.3% of baseline mean (raw 1015.60 vs 956.68 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB",
            "unit": "us/word",
            "value": 16.223,
            "extra": "100.4% of baseline (raw 24.61 vs 24.55 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB p99",
            "unit": "us/word",
            "value": 17.218,
            "extra": "106.5% of baseline mean (raw 26.13 vs 24.55 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB max",
            "unit": "us/word",
            "value": 17.933,
            "extra": "111.0% of baseline mean (raw 27.20 vs 24.55 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB",
            "unit": "us/word",
            "value": 19.448,
            "extra": "191.4% of baseline (raw 29.76 vs 15.55 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB p99",
            "unit": "us/word",
            "value": 50.739,
            "extra": "499.4% of baseline mean (raw 77.78 vs 15.55 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB max",
            "unit": "us/word",
            "value": 117.776,
            "extra": "1159.2% of baseline mean (raw 180.60 vs 15.55 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB",
            "unit": "us/word",
            "value": 47.846,
            "extra": "148.7% of baseline (raw 72.77 vs 48.96 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB p99",
            "unit": "us/word",
            "value": 133.111,
            "extra": "413.8% of baseline mean (raw 202.94 vs 48.96 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB max",
            "unit": "us/word",
            "value": 368.141,
            "extra": "1144.4% of baseline mean (raw 559.20 vs 48.96 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB",
            "unit": "us/word",
            "value": 266.826,
            "extra": "137.8% of baseline (raw 427.63 vs 310.92 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB p99",
            "unit": "us/word",
            "value": 891.021,
            "extra": "460.0% of baseline mean (raw 1426.19 vs 310.92 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB max",
            "unit": "us/word",
            "value": 970.96,
            "extra": "501.3% of baseline mean (raw 1561.43 vs 310.92 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "committer": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "distinct": true,
          "id": "e0f39622e332292b01a084f347d83404218fb17a",
          "message": "Step 4b: Raise max_iters from 12 to 24 (5.5x lower WER, 0 undetected)",
          "timestamp": "2026-11-22T01:03:55-08:00",
          "tree_id": "af45976b4b2b59125a3f66d7f28531d01e6de866",
          "url": "https://github.com/btue113/ECC-HyperCube/commit/e0f39622e332292b01a084f347d83404218fb17a"
        },
        "date": 1796536604121,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "hard decode (255,163) 7 flips",
            "unit": "us/word",
            "value": 9.27,
            "extra": "97.1% of baseline (raw 15.12 vs 15.58 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips p99",
            "unit": "us/word",
            "value": 10.225,
            "extra": "107.1% of baseline mean (raw 16.68 vs 15.58 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips max",
            "unit": "us/word",
            "value": 10.99,
            "extra": "115.1% of baseline mean (raw 17.95 vs 15.58 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips",
            "unit": "us/word",
            "value": 591.639,
            "extra": "98.9% of baseline (raw 945.15 vs 955.57 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips p99",
            "unit": "us/word",
            "value": 621.408,
            "extra": "103.9% of baseline mean (raw 992.90 vs 955.57 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips max",
            "unit": "us/word",
            "value": 635.577,
            "extra": "106.3% of baseline mean (raw 1015.34 vs 955.57 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB",
            "unit": "us/word",
            "value": 16.234,
            "extra": "100.5% of baseline (raw 24.67 vs 24.50 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB p99",
            "unit": "us/word",
            "value": 17.249,
            "extra": "106.7% of baseline mean (raw 26.18 vs 24.50 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB max",
            "unit": "us/word",
            "value": 18.007,
            "extra": "111.4% of baseline mean (raw 27.30 vs 24.50 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB",
            "unit": "us/word",
            "value": 19.454,
            "extra": "191.5% of baseline (raw 29.78 vs 15.57 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB p99",
            "unit": "us/word",
            "value": 50.803,
            "extra": "500.0% of baseline mean (raw 77.96 vs 15.57 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB max",
            "unit": "us/word",
            "value": 118.243,
            "extra": "1163.8% of baseline mean (raw 181.23 vs 15.57 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB",
            "unit": "us/word",
            "value": 47.867,
            "extra": "148.8% of baseline (raw 72.94 vs 48.97 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB p99",
            "unit": "us/word",
            "value": 132.513,
            "extra": "411.9% of baseline mean (raw 201.93 vs 48.97 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB max",
            "unit": "us/word",
            "value": 368.222,
            "extra": "1144.6% of baseline mean (raw 561.47 vs 48.97 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB",
            "unit": "us/word",
            "value": 265.939,
            "extra": "137.3% of baseline (raw 427.58 vs 311.58 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB p99",
            "unit": "us/word",
            "value": 888.19,
            "extra": "458.6% of baseline mean (raw 1429.74 vs 311.58 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB max",
            "unit": "us/word",
            "value": 966.733,
            "extra": "499.1% of baseline mean (raw 1556.16 vs 311.58 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "committer": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "distinct": true,
          "id": "f6f1961ebd2aea99f95cb6bb82c06ff034c2a47d",
          "message": "Step 5a/5b: Branchless syndrome & clamp_t, SIMD x-outer gather/scatter, skip iter-0 div",
          "timestamp": "2026-11-22T01:04:45-08:00",
          "tree_id": "2dadab26931fcac209e79a45f8610a86acf93673",
          "url": "https://github.com/btue113/ECC-HyperCube/commit/f6f1961ebd2aea99f95cb6bb82c06ff034c2a47d"
        },
        "date": 1796536759082,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "hard decode (255,163) 7 flips",
            "unit": "us/word",
            "value": 9.287,
            "extra": "97.2% of baseline (raw 15.13 vs 15.56 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips p99",
            "unit": "us/word",
            "value": 10.231,
            "extra": "107.1% of baseline mean (raw 16.68 vs 15.56 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips max",
            "unit": "us/word",
            "value": 10.968,
            "extra": "114.8% of baseline mean (raw 17.92 vs 15.56 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips",
            "unit": "us/word",
            "value": 592.242,
            "extra": "99.0% of baseline (raw 945.95 vs 955.47 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips p99",
            "unit": "us/word",
            "value": 621.784,
            "extra": "104.0% of baseline mean (raw 992.97 vs 955.47 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips max",
            "unit": "us/word",
            "value": 635.352,
            "extra": "106.2% of baseline mean (raw 1014.89 vs 955.47 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB",
            "unit": "us/word",
            "value": 16.211,
            "extra": "100.3% of baseline (raw 24.57 vs 24.56 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB p99",
            "unit": "us/word",
            "value": 17.165,
            "extra": "106.2% of baseline mean (raw 26.07 vs 24.56 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB max",
            "unit": "us/word",
            "value": 17.816,
            "extra": "110.2% of baseline mean (raw 27.17 vs 24.56 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB",
            "unit": "us/word",
            "value": 19.369,
            "extra": "190.6% of baseline (raw 29.75 vs 15.58 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB p99",
            "unit": "us/word",
            "value": 50.955,
            "extra": "501.5% of baseline mean (raw 78.15 vs 15.58 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB max",
            "unit": "us/word",
            "value": 117.141,
            "extra": "1153.0% of baseline mean (raw 180.26 vs 15.58 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB",
            "unit": "us/word",
            "value": 47.726,
            "extra": "148.4% of baseline (raw 72.78 vs 49.10 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB p99",
            "unit": "us/word",
            "value": 131.884,
            "extra": "410.0% of baseline mean (raw 201.17 vs 49.10 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB max",
            "unit": "us/word",
            "value": 369.604,
            "extra": "1148.9% of baseline mean (raw 564.15 vs 49.10 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB",
            "unit": "us/word",
            "value": 266.192,
            "extra": "137.4% of baseline (raw 426.42 vs 310.83 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB p99",
            "unit": "us/word",
            "value": 889.715,
            "extra": "459.4% of baseline mean (raw 1428.58 vs 310.83 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB max",
            "unit": "us/word",
            "value": 968.85,
            "extra": "500.2% of baseline mean (raw 1555.77 vs 310.83 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "committer": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "distinct": true,
          "id": "e54500805e85c5157d11383b78ac367bafb4f7bb",
          "message": "Step 6: Add exact Rate-1/2 GLDPC via RM(2,4) + RM(3,5) HR-FWHT",
          "timestamp": "2026-11-22T04:02:41-08:00",
          "tree_id": "d0b796c545bc95818de8bb1b4fa6ce6ff2023693",
          "url": "https://github.com/btue113/ECC-HyperCube/commit/e54500805e85c5157d11383b78ac367bafb4f7bb"
        },
        "date": 1796536916840,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "hard decode (255,163) 7 flips",
            "unit": "us/word",
            "value": 9.527,
            "extra": "99.8% of baseline (raw 15.56 vs 15.59 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips p99",
            "unit": "us/word",
            "value": 10.484,
            "extra": "109.8% of baseline mean (raw 17.12 vs 15.59 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips max",
            "unit": "us/word",
            "value": 11.322,
            "extra": "118.6% of baseline mean (raw 18.46 vs 15.59 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips",
            "unit": "us/word",
            "value": 599.021,
            "extra": "100.2% of baseline (raw 956.93 vs 955.31 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips p99",
            "unit": "us/word",
            "value": 627.088,
            "extra": "104.9% of baseline mean (raw 1001.19 vs 955.31 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips max",
            "unit": "us/word",
            "value": 641.623,
            "extra": "107.3% of baseline mean (raw 1025.20 vs 955.31 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB",
            "unit": "us/word",
            "value": 16.154,
            "extra": "100.0% of baseline (raw 24.60 vs 24.55 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB p99",
            "unit": "us/word",
            "value": 17.091,
            "extra": "105.8% of baseline mean (raw 26.06 vs 24.55 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB max",
            "unit": "us/word",
            "value": 17.684,
            "extra": "109.4% of baseline mean (raw 26.99 vs 24.55 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB",
            "unit": "us/word",
            "value": 19.398,
            "extra": "190.9% of baseline (raw 29.65 vs 15.57 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB p99",
            "unit": "us/word",
            "value": 50.647,
            "extra": "498.5% of baseline mean (raw 77.37 vs 15.57 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB max",
            "unit": "us/word",
            "value": 116.675,
            "extra": "1148.4% of baseline mean (raw 178.77 vs 15.57 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB",
            "unit": "us/word",
            "value": 47.793,
            "extra": "148.6% of baseline (raw 72.83 vs 49.07 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB p99",
            "unit": "us/word",
            "value": 132.482,
            "extra": "411.8% of baseline mean (raw 202.38 vs 49.07 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB max",
            "unit": "us/word",
            "value": 366.728,
            "extra": "1140.0% of baseline mean (raw 558.21 vs 49.07 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB",
            "unit": "us/word",
            "value": 267.218,
            "extra": "138.0% of baseline (raw 429.26 vs 311.16 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB p99",
            "unit": "us/word",
            "value": 893.584,
            "extra": "461.4% of baseline mean (raw 1433.38 vs 311.16 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB max",
            "unit": "us/word",
            "value": 973.554,
            "extra": "502.7% of baseline mean (raw 1561.66 vs 311.16 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB",
            "unit": "us/word",
            "value": 22.207,
            "extra": "100.2% of baseline (raw 37.44 vs 38.08 us/word); 8 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB p99",
            "unit": "us/word",
            "value": 228.934,
            "extra": "1033.1% of baseline mean (raw 385.07 vs 38.08 us/word); 8 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB max",
            "unit": "us/word",
            "value": 235.063,
            "extra": "1060.8% of baseline mean (raw 396.84 vs 38.08 us/word); 8 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "committer": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "distinct": true,
          "id": "cf55a58a387da5a2c049e31ef18e2179e0891668",
          "message": "Step 7: Raise max_iters from 24 to 50 (1.5-4x lower WER, zero avg time cost)",
          "timestamp": "2026-11-22T04:03:00-08:00",
          "tree_id": "35a5fb47ba15ce87c714b7d0556d496d4066318f",
          "url": "https://github.com/btue113/ECC-HyperCube/commit/cf55a58a387da5a2c049e31ef18e2179e0891668"
        },
        "date": 1796537073986,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "hard decode (255,163) 7 flips",
            "unit": "us/word",
            "value": 9.524,
            "extra": "99.7% of baseline (raw 15.55 vs 15.59 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips p99",
            "unit": "us/word",
            "value": 10.473,
            "extra": "109.7% of baseline mean (raw 17.10 vs 15.59 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips max",
            "unit": "us/word",
            "value": 11.312,
            "extra": "118.4% of baseline mean (raw 18.47 vs 15.59 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips",
            "unit": "us/word",
            "value": 598.167,
            "extra": "100.0% of baseline (raw 954.97 vs 954.54 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips p99",
            "unit": "us/word",
            "value": 627.635,
            "extra": "105.0% of baseline mean (raw 1001.83 vs 954.54 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips max",
            "unit": "us/word",
            "value": 641.856,
            "extra": "107.3% of baseline mean (raw 1024.53 vs 954.54 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB",
            "unit": "us/word",
            "value": 16.198,
            "extra": "100.2% of baseline (raw 24.50 vs 24.63 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB p99",
            "unit": "us/word",
            "value": 17.125,
            "extra": "106.0% of baseline mean (raw 26.03 vs 24.63 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB max",
            "unit": "us/word",
            "value": 17.649,
            "extra": "109.2% of baseline mean (raw 26.99 vs 24.63 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB",
            "unit": "us/word",
            "value": 19.348,
            "extra": "190.4% of baseline (raw 29.64 vs 15.55 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB p99",
            "unit": "us/word",
            "value": 50.594,
            "extra": "498.0% of baseline mean (raw 77.47 vs 15.55 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB max",
            "unit": "us/word",
            "value": 116.703,
            "extra": "1148.7% of baseline mean (raw 178.39 vs 15.55 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB",
            "unit": "us/word",
            "value": 47.991,
            "extra": "149.2% of baseline (raw 72.85 vs 48.91 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB p99",
            "unit": "us/word",
            "value": 132.734,
            "extra": "412.6% of baseline mean (raw 201.67 vs 48.91 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB max",
            "unit": "us/word",
            "value": 366.882,
            "extra": "1140.4% of baseline mean (raw 559.86 vs 48.91 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB",
            "unit": "us/word",
            "value": 266.587,
            "extra": "137.6% of baseline (raw 427.12 vs 310.93 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB p99",
            "unit": "us/word",
            "value": 890.036,
            "extra": "459.5% of baseline mean (raw 1432.01 vs 310.93 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB max",
            "unit": "us/word",
            "value": 972.055,
            "extra": "501.9% of baseline mean (raw 1560.15 vs 310.93 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB",
            "unit": "us/word",
            "value": 22.095,
            "extra": "99.7% of baseline (raw 37.54 vs 37.87 us/word); 8 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB p99",
            "unit": "us/word",
            "value": 227.254,
            "extra": "1025.5% of baseline mean (raw 388.04 vs 37.87 us/word); 8 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB max",
            "unit": "us/word",
            "value": 232.887,
            "extra": "1050.9% of baseline mean (raw 398.61 vs 37.87 us/word); 8 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "committer": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "distinct": true,
          "id": "0192d390b1cf0712131795b80b4edc8221f1aad0",
          "message": "Add n=256/2048 and random-codeword AWGN unit tests for HypercubeGldpc",
          "timestamp": "2026-11-22T15:02:35-08:00",
          "tree_id": "64a7fb681c982f4ee78209d8166bf492fbbd0d53",
          "url": "https://github.com/btue113/ECC-HyperCube/commit/0192d390b1cf0712131795b80b4edc8221f1aad0"
        },
        "date": 1796537231246,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "hard decode (255,163) 7 flips",
            "unit": "us/word",
            "value": 9.554,
            "extra": "100.0% of baseline (raw 15.57 vs 15.58 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips p99",
            "unit": "us/word",
            "value": 10.496,
            "extra": "109.9% of baseline mean (raw 17.10 vs 15.58 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips max",
            "unit": "us/word",
            "value": 11.251,
            "extra": "117.8% of baseline mean (raw 18.36 vs 15.58 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips",
            "unit": "us/word",
            "value": 598.523,
            "extra": "100.1% of baseline (raw 954.76 vs 954.94 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips p99",
            "unit": "us/word",
            "value": 627.084,
            "extra": "104.9% of baseline mean (raw 1001.49 vs 954.94 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips max",
            "unit": "us/word",
            "value": 642.233,
            "extra": "107.4% of baseline mean (raw 1024.11 vs 954.94 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB",
            "unit": "us/word",
            "value": 16.172,
            "extra": "100.1% of baseline (raw 24.51 vs 24.53 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB p99",
            "unit": "us/word",
            "value": 17.131,
            "extra": "106.0% of baseline mean (raw 26.05 vs 24.53 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB max",
            "unit": "us/word",
            "value": 17.833,
            "extra": "110.4% of baseline mean (raw 27.10 vs 24.53 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB",
            "unit": "us/word",
            "value": 19.361,
            "extra": "190.6% of baseline (raw 29.64 vs 15.56 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB p99",
            "unit": "us/word",
            "value": 50.636,
            "extra": "498.4% of baseline mean (raw 77.38 vs 15.56 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB max",
            "unit": "us/word",
            "value": 117.168,
            "extra": "1153.2% of baseline mean (raw 179.40 vs 15.56 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB",
            "unit": "us/word",
            "value": 47.807,
            "extra": "148.6% of baseline (raw 72.80 vs 49.00 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB p99",
            "unit": "us/word",
            "value": 132.124,
            "extra": "410.7% of baseline mean (raw 201.53 vs 49.00 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB max",
            "unit": "us/word",
            "value": 366.562,
            "extra": "1139.5% of baseline mean (raw 558.33 vs 49.00 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB",
            "unit": "us/word",
            "value": 266.106,
            "extra": "137.4% of baseline (raw 428.14 vs 310.55 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB p99",
            "unit": "us/word",
            "value": 889.307,
            "extra": "459.2% of baseline mean (raw 1429.38 vs 310.55 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB max",
            "unit": "us/word",
            "value": 974.654,
            "extra": "503.2% of baseline mean (raw 1565.46 vs 310.55 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB",
            "unit": "us/word",
            "value": 21.787,
            "extra": "98.3% of baseline (raw 37.47 vs 37.96 us/word); 8 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB p99",
            "unit": "us/word",
            "value": 222.385,
            "extra": "1003.5% of baseline mean (raw 382.57 vs 37.96 us/word); 8 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB max",
            "unit": "us/word",
            "value": 227.337,
            "extra": "1025.9% of baseline mean (raw 391.85 vs 37.96 us/word); 8 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "committer": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "distinct": true,
          "id": "ee1fc752b01f22dbc22c97378c129440f90c8185",
          "message": "Update README with RM + Hypercube GLDPC results and reproducible wer example",
          "timestamp": "2026-11-22T21:11:31-08:00",
          "tree_id": "32a48029857310f3d49cbc649d48b3e094d972f0",
          "url": "https://github.com/btue113/ECC-HyperCube/commit/ee1fc752b01f22dbc22c97378c129440f90c8185"
        },
        "date": 1796537388641,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "hard decode (255,163) 7 flips",
            "unit": "us/word",
            "value": 9.547,
            "extra": "100.0% of baseline (raw 15.56 vs 15.55 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips p99",
            "unit": "us/word",
            "value": 10.488,
            "extra": "109.8% of baseline mean (raw 17.09 vs 15.55 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips max",
            "unit": "us/word",
            "value": 11.285,
            "extra": "118.2% of baseline mean (raw 18.38 vs 15.55 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips",
            "unit": "us/word",
            "value": 598.785,
            "extra": "100.1% of baseline (raw 955.83 vs 954.42 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips p99",
            "unit": "us/word",
            "value": 627.875,
            "extra": "105.0% of baseline mean (raw 1002.60 vs 954.42 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips max",
            "unit": "us/word",
            "value": 641.302,
            "extra": "107.2% of baseline mean (raw 1023.79 vs 954.42 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB",
            "unit": "us/word",
            "value": 16.009,
            "extra": "99.1% of baseline (raw 24.51 vs 24.74 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB p99",
            "unit": "us/word",
            "value": 16.969,
            "extra": "105.0% of baseline mean (raw 25.98 vs 24.74 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB max",
            "unit": "us/word",
            "value": 17.557,
            "extra": "108.6% of baseline mean (raw 26.97 vs 24.74 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB",
            "unit": "us/word",
            "value": 19.389,
            "extra": "190.8% of baseline (raw 29.67 vs 15.56 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB p99",
            "unit": "us/word",
            "value": 50.575,
            "extra": "497.8% of baseline mean (raw 77.45 vs 15.56 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB max",
            "unit": "us/word",
            "value": 117.628,
            "extra": "1157.8% of baseline mean (raw 180.10 vs 15.56 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB",
            "unit": "us/word",
            "value": 47.715,
            "extra": "148.3% of baseline (raw 72.81 vs 49.09 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB p99",
            "unit": "us/word",
            "value": 131.965,
            "extra": "410.2% of baseline mean (raw 201.00 vs 49.09 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB max",
            "unit": "us/word",
            "value": 366.008,
            "extra": "1137.7% of baseline mean (raw 558.88 vs 49.09 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB",
            "unit": "us/word",
            "value": 266.508,
            "extra": "137.6% of baseline (raw 427.52 vs 310.82 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB p99",
            "unit": "us/word",
            "value": 895.924,
            "extra": "462.6% of baseline mean (raw 1437.79 vs 310.82 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB max",
            "unit": "us/word",
            "value": 973.078,
            "extra": "502.4% of baseline mean (raw 1559.47 vs 310.82 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB",
            "unit": "us/word",
            "value": 21.56,
            "extra": "97.3% of baseline (raw 37.61 vs 37.96 us/word); 8 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB p99",
            "unit": "us/word",
            "value": 219.666,
            "extra": "991.3% of baseline mean (raw 386.62 vs 37.96 us/word); 8 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB max",
            "unit": "us/word",
            "value": 224.202,
            "extra": "1011.7% of baseline mean (raw 398.25 vs 37.96 us/word); 8 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "committer": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "distinct": true,
          "id": "bc6d297f72a00945fa0a01af278f0a77202a0420",
          "message": "Highlight hypercube teaching progression in README",
          "timestamp": "2026-11-22T21:16:20-08:00",
          "tree_id": "11af06a4d0e17002785d907ab4e6ea6ddc3902a8",
          "url": "https://github.com/btue113/ECC-HyperCube/commit/bc6d297f72a00945fa0a01af278f0a77202a0420"
        },
        "date": 1796537545815,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "hard decode (255,163) 7 flips",
            "unit": "us/word",
            "value": 9.549,
            "extra": "100.0% of baseline (raw 15.56 vs 15.56 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips p99",
            "unit": "us/word",
            "value": 10.502,
            "extra": "110.0% of baseline mean (raw 17.11 vs 15.56 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips max",
            "unit": "us/word",
            "value": 11.296,
            "extra": "118.3% of baseline mean (raw 18.44 vs 15.56 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips",
            "unit": "us/word",
            "value": 598.342,
            "extra": "100.1% of baseline (raw 955.33 vs 955.09 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips p99",
            "unit": "us/word",
            "value": 627.15,
            "extra": "104.9% of baseline mean (raw 1001.63 vs 955.09 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips max",
            "unit": "us/word",
            "value": 640.946,
            "extra": "107.2% of baseline mean (raw 1023.42 vs 955.09 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB",
            "unit": "us/word",
            "value": 16.159,
            "extra": "100.0% of baseline (raw 24.49 vs 24.51 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB p99",
            "unit": "us/word",
            "value": 17.14,
            "extra": "106.1% of baseline mean (raw 26.02 vs 24.51 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB max",
            "unit": "us/word",
            "value": 17.803,
            "extra": "110.2% of baseline mean (raw 27.02 vs 24.51 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB",
            "unit": "us/word",
            "value": 19.368,
            "extra": "190.6% of baseline (raw 29.63 vs 15.55 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB p99",
            "unit": "us/word",
            "value": 50.648,
            "extra": "498.5% of baseline mean (raw 77.72 vs 15.55 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB max",
            "unit": "us/word",
            "value": 117.093,
            "extra": "1152.5% of baseline mean (raw 179.69 vs 15.55 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB",
            "unit": "us/word",
            "value": 47.854,
            "extra": "148.8% of baseline (raw 72.82 vs 49.00 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB p99",
            "unit": "us/word",
            "value": 132.177,
            "extra": "410.9% of baseline mean (raw 201.32 vs 49.00 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB max",
            "unit": "us/word",
            "value": 367.816,
            "extra": "1143.4% of baseline mean (raw 559.67 vs 49.00 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB",
            "unit": "us/word",
            "value": 265.716,
            "extra": "137.2% of baseline (raw 427.32 vs 311.44 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB p99",
            "unit": "us/word",
            "value": 890.595,
            "extra": "459.8% of baseline mean (raw 1436.64 vs 311.44 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB max",
            "unit": "us/word",
            "value": 974.207,
            "extra": "503.0% of baseline mean (raw 1564.75 vs 311.44 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB",
            "unit": "us/word",
            "value": 22.078,
            "extra": "99.6% of baseline (raw 37.59 vs 37.76 us/word); 8 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB p99",
            "unit": "us/word",
            "value": 226.306,
            "extra": "1021.2% of baseline mean (raw 384.98 vs 37.76 us/word); 8 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB max",
            "unit": "us/word",
            "value": 230.695,
            "extra": "1041.0% of baseline mean (raw 393.12 vs 37.76 us/word); 8 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "committer": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "distinct": true,
          "id": "ac136a19733dd448b30ded2ae2458faf8519c6cb",
          "message": "Define GLDPC on first use in README",
          "timestamp": "2026-11-22T21:18:34-08:00",
          "tree_id": "375709e9a18e81e1d471d479d77c014b54dfac33",
          "url": "https://github.com/btue113/ECC-HyperCube/commit/ac136a19733dd448b30ded2ae2458faf8519c6cb"
        },
        "date": 1796537703309,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "hard decode (255,163) 7 flips",
            "unit": "us/word",
            "value": 9.557,
            "extra": "100.1% of baseline (raw 15.60 vs 15.56 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips p99",
            "unit": "us/word",
            "value": 10.491,
            "extra": "109.8% of baseline mean (raw 17.12 vs 15.56 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips max",
            "unit": "us/word",
            "value": 11.303,
            "extra": "118.4% of baseline mean (raw 18.42 vs 15.56 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips",
            "unit": "us/word",
            "value": 598.488,
            "extra": "100.1% of baseline (raw 956.54 vs 954.75 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips p99",
            "unit": "us/word",
            "value": 627.982,
            "extra": "105.0% of baseline mean (raw 1002.60 vs 954.75 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips max",
            "unit": "us/word",
            "value": 641.368,
            "extra": "107.3% of baseline mean (raw 1023.83 vs 954.75 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB",
            "unit": "us/word",
            "value": 16.179,
            "extra": "100.1% of baseline (raw 24.57 vs 24.53 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB p99",
            "unit": "us/word",
            "value": 17.165,
            "extra": "106.2% of baseline mean (raw 26.06 vs 24.53 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB max",
            "unit": "us/word",
            "value": 17.708,
            "extra": "109.6% of baseline mean (raw 27.12 vs 24.53 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB",
            "unit": "us/word",
            "value": 19.346,
            "extra": "190.4% of baseline (raw 29.67 vs 15.57 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB p99",
            "unit": "us/word",
            "value": 50.58,
            "extra": "497.8% of baseline mean (raw 77.57 vs 15.57 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB max",
            "unit": "us/word",
            "value": 116.617,
            "extra": "1147.8% of baseline mean (raw 178.77 vs 15.57 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB",
            "unit": "us/word",
            "value": 47.815,
            "extra": "148.6% of baseline (raw 72.72 vs 49.04 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB p99",
            "unit": "us/word",
            "value": 132.298,
            "extra": "411.2% of baseline mean (raw 202.06 vs 49.04 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB max",
            "unit": "us/word",
            "value": 366.573,
            "extra": "1139.5% of baseline mean (raw 560.27 vs 49.04 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB",
            "unit": "us/word",
            "value": 265.922,
            "extra": "137.3% of baseline (raw 427.09 vs 310.95 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB p99",
            "unit": "us/word",
            "value": 888.625,
            "extra": "458.8% of baseline mean (raw 1426.10 vs 310.95 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB max",
            "unit": "us/word",
            "value": 972.942,
            "extra": "502.3% of baseline mean (raw 1561.42 vs 310.95 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB",
            "unit": "us/word",
            "value": 22.507,
            "extra": "101.6% of baseline (raw 37.68 vs 37.12 us/word); 8 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB p99",
            "unit": "us/word",
            "value": 230.337,
            "extra": "1039.4% of baseline mean (raw 385.57 vs 37.12 us/word); 8 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB max",
            "unit": "us/word",
            "value": 235.008,
            "extra": "1060.5% of baseline mean (raw 393.39 vs 37.12 us/word); 8 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "committer": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "distinct": true,
          "id": "245d527c2f97002a4c5fff5a917f7cedb3131890",
          "message": "Credit AI agents (Gemini and Claude) in README subtitle",
          "timestamp": "2026-11-22T21:22:15-08:00",
          "tree_id": "e6d59c86453ea1cab11d074dcf593b1d69bfedbc",
          "url": "https://github.com/btue113/ECC-HyperCube/commit/245d527c2f97002a4c5fff5a917f7cedb3131890"
        },
        "date": 1796537860684,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "hard decode (255,163) 7 flips",
            "unit": "us/word",
            "value": 9.551,
            "extra": "100.0% of baseline (raw 15.60 vs 15.57 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips p99",
            "unit": "us/word",
            "value": 10.498,
            "extra": "109.9% of baseline mean (raw 17.11 vs 15.57 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips max",
            "unit": "us/word",
            "value": 11.233,
            "extra": "117.6% of baseline mean (raw 18.35 vs 15.57 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips",
            "unit": "us/word",
            "value": 599.033,
            "extra": "100.2% of baseline (raw 956.64 vs 955.52 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips p99",
            "unit": "us/word",
            "value": 627.104,
            "extra": "104.9% of baseline mean (raw 1001.12 vs 955.52 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips max",
            "unit": "us/word",
            "value": 641.743,
            "extra": "107.3% of baseline mean (raw 1024.56 vs 955.52 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB",
            "unit": "us/word",
            "value": 16.169,
            "extra": "100.1% of baseline (raw 24.57 vs 24.54 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB p99",
            "unit": "us/word",
            "value": 17.132,
            "extra": "106.0% of baseline mean (raw 26.06 vs 24.54 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB max",
            "unit": "us/word",
            "value": 18.052,
            "extra": "111.7% of baseline mean (raw 27.42 vs 24.54 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB",
            "unit": "us/word",
            "value": 19.346,
            "extra": "190.4% of baseline (raw 29.65 vs 15.56 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB p99",
            "unit": "us/word",
            "value": 50.599,
            "extra": "498.0% of baseline mean (raw 77.61 vs 15.56 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB max",
            "unit": "us/word",
            "value": 117.893,
            "extra": "1160.4% of baseline mean (raw 180.47 vs 15.56 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB",
            "unit": "us/word",
            "value": 47.73,
            "extra": "148.4% of baseline (raw 72.94 vs 49.01 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB p99",
            "unit": "us/word",
            "value": 132.218,
            "extra": "411.0% of baseline mean (raw 201.45 vs 49.01 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB max",
            "unit": "us/word",
            "value": 368.922,
            "extra": "1146.8% of baseline mean (raw 561.51 vs 49.01 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB",
            "unit": "us/word",
            "value": 265.752,
            "extra": "137.2% of baseline (raw 427.30 vs 311.28 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB p99",
            "unit": "us/word",
            "value": 889.329,
            "extra": "459.2% of baseline mean (raw 1430.78 vs 311.28 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB max",
            "unit": "us/word",
            "value": 968.718,
            "extra": "500.2% of baseline mean (raw 1556.25 vs 311.28 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB",
            "unit": "us/word",
            "value": 22.019,
            "extra": "99.4% of baseline (raw 37.73 vs 37.78 us/word); 8 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB p99",
            "unit": "us/word",
            "value": 224.906,
            "extra": "1014.9% of baseline mean (raw 385.65 vs 37.78 us/word); 8 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB max",
            "unit": "us/word",
            "value": 232.945,
            "extra": "1051.2% of baseline mean (raw 394.79 vs 37.78 us/word); 8 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "committer": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "distinct": true,
          "id": "1b23b507dfcf2242b4a71edae1e66d8e40cc09f2",
          "message": "Add BibTeX Citation block to README",
          "timestamp": "2026-11-22T21:26:49-08:00",
          "tree_id": "674b92f74f4c211330685990ba0d012c30d5c158",
          "url": "https://github.com/btue113/ECC-HyperCube/commit/1b23b507dfcf2242b4a71edae1e66d8e40cc09f2"
        },
        "date": 1796538018224,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "hard decode (255,163) 7 flips",
            "unit": "us/word",
            "value": 9.523,
            "extra": "99.7% of baseline (raw 15.55 vs 15.57 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips p99",
            "unit": "us/word",
            "value": 10.47,
            "extra": "109.6% of baseline mean (raw 17.12 vs 15.57 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips max",
            "unit": "us/word",
            "value": 11.296,
            "extra": "118.3% of baseline mean (raw 18.41 vs 15.57 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips",
            "unit": "us/word",
            "value": 597.316,
            "extra": "99.9% of baseline (raw 956.31 vs 956.13 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips p99",
            "unit": "us/word",
            "value": 626.489,
            "extra": "104.8% of baseline mean (raw 1002.05 vs 956.13 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips max",
            "unit": "us/word",
            "value": 641.088,
            "extra": "107.2% of baseline mean (raw 1023.99 vs 956.13 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB",
            "unit": "us/word",
            "value": 16.148,
            "extra": "99.9% of baseline (raw 24.55 vs 24.53 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB p99",
            "unit": "us/word",
            "value": 17.104,
            "extra": "105.8% of baseline mean (raw 26.01 vs 24.53 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB max",
            "unit": "us/word",
            "value": 17.817,
            "extra": "110.3% of baseline mean (raw 27.02 vs 24.53 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB",
            "unit": "us/word",
            "value": 19.358,
            "extra": "190.5% of baseline (raw 29.65 vs 15.56 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB p99",
            "unit": "us/word",
            "value": 50.68,
            "extra": "498.8% of baseline mean (raw 77.83 vs 15.56 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB max",
            "unit": "us/word",
            "value": 116.903,
            "extra": "1150.6% of baseline mean (raw 179.06 vs 15.56 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB",
            "unit": "us/word",
            "value": 47.933,
            "extra": "149.0% of baseline (raw 72.78 vs 48.88 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB p99",
            "unit": "us/word",
            "value": 132.666,
            "extra": "412.4% of baseline mean (raw 202.25 vs 48.88 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB max",
            "unit": "us/word",
            "value": 368.663,
            "extra": "1146.0% of baseline mean (raw 560.20 vs 48.88 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB",
            "unit": "us/word",
            "value": 265.964,
            "extra": "137.3% of baseline (raw 426.92 vs 311.07 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB p99",
            "unit": "us/word",
            "value": 890.726,
            "extra": "459.9% of baseline mean (raw 1434.09 vs 311.07 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB max",
            "unit": "us/word",
            "value": 971.28,
            "extra": "501.5% of baseline mean (raw 1559.55 vs 311.07 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB",
            "unit": "us/word",
            "value": 22.184,
            "extra": "100.1% of baseline (raw 37.25 vs 37.58 us/word); 8 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB p99",
            "unit": "us/word",
            "value": 227.332,
            "extra": "1025.9% of baseline mean (raw 381.75 vs 37.58 us/word); 8 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB max",
            "unit": "us/word",
            "value": 232.628,
            "extra": "1049.8% of baseline mean (raw 390.64 vs 37.58 us/word); 8 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "committer": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "distinct": true,
          "id": "7bd3b6d46ebdedb48e3b1ae0e1cf870c886c5aef",
          "message": "Polish README prior art/citations and bump version to 0.5.0",
          "timestamp": "2026-11-22T21:34:09-08:00",
          "tree_id": "49dd4f28f80a7dc2a77e029942214cd5027a45a2",
          "url": "https://github.com/btue113/ECC-HyperCube/commit/7bd3b6d46ebdedb48e3b1ae0e1cf870c886c5aef"
        },
        "date": 1796538176016,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "hard decode (255,163) 7 flips",
            "unit": "us/word",
            "value": 9.603,
            "extra": "100.6% of baseline (raw 15.64 vs 15.57 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips p99",
            "unit": "us/word",
            "value": 10.531,
            "extra": "110.3% of baseline mean (raw 17.18 vs 15.57 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips max",
            "unit": "us/word",
            "value": 11.306,
            "extra": "118.4% of baseline mean (raw 18.43 vs 15.57 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips",
            "unit": "us/word",
            "value": 598.031,
            "extra": "100.0% of baseline (raw 956.81 vs 956.90 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips p99",
            "unit": "us/word",
            "value": 627.099,
            "extra": "104.9% of baseline mean (raw 1003.03 vs 956.90 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips max",
            "unit": "us/word",
            "value": 640.661,
            "extra": "107.1% of baseline mean (raw 1024.95 vs 956.90 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB",
            "unit": "us/word",
            "value": 16.171,
            "extra": "100.1% of baseline (raw 24.48 vs 24.46 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB p99",
            "unit": "us/word",
            "value": 17.134,
            "extra": "106.0% of baseline mean (raw 26.00 vs 24.46 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB max",
            "unit": "us/word",
            "value": 17.704,
            "extra": "109.6% of baseline mean (raw 27.00 vs 24.46 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB",
            "unit": "us/word",
            "value": 19.333,
            "extra": "190.3% of baseline (raw 29.66 vs 15.56 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB p99",
            "unit": "us/word",
            "value": 50.605,
            "extra": "498.1% of baseline mean (raw 77.43 vs 15.56 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB max",
            "unit": "us/word",
            "value": 116.699,
            "extra": "1148.6% of baseline mean (raw 178.76 vs 15.56 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB",
            "unit": "us/word",
            "value": 47.818,
            "extra": "148.6% of baseline (raw 72.84 vs 49.00 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB p99",
            "unit": "us/word",
            "value": 132.152,
            "extra": "410.8% of baseline mean (raw 201.35 vs 49.00 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB max",
            "unit": "us/word",
            "value": 365.74,
            "extra": "1136.9% of baseline mean (raw 557.12 vs 49.00 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB",
            "unit": "us/word",
            "value": 266.361,
            "extra": "137.5% of baseline (raw 428.10 vs 310.67 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB p99",
            "unit": "us/word",
            "value": 890.96,
            "extra": "460.0% of baseline mean (raw 1429.82 vs 310.67 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB max",
            "unit": "us/word",
            "value": 973.811,
            "extra": "502.8% of baseline mean (raw 1562.01 vs 310.67 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB",
            "unit": "us/word",
            "value": 22.314,
            "extra": "100.7% of baseline (raw 37.98 vs 38.01 us/word); 8 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB p99",
            "unit": "us/word",
            "value": 228.867,
            "extra": "1032.8% of baseline mean (raw 388.31 vs 38.01 us/word); 8 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB max",
            "unit": "us/word",
            "value": 233.48,
            "extra": "1053.6% of baseline mean (raw 396.89 vs 38.01 us/word); 8 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "committer": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "distinct": true,
          "id": "2b6e14a4cd7d9539992fa52114d6a13b0fbf6538",
          "message": "Describe GLDPC in crate metadata and fix README ensemble and patent wording",
          "timestamp": "2026-11-22T21:45:00-08:00",
          "tree_id": "5f88c88c280ef80c49764eaf43e88b00f15c841c",
          "url": "https://github.com/btue113/ECC-HyperCube/commit/2b6e14a4cd7d9539992fa52114d6a13b0fbf6538"
        },
        "date": 1796538333738,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "hard decode (255,163) 7 flips",
            "unit": "us/word",
            "value": 9.586,
            "extra": "100.4% of baseline (raw 15.68 vs 15.60 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips p99",
            "unit": "us/word",
            "value": 10.52,
            "extra": "110.2% of baseline mean (raw 17.18 vs 15.60 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips max",
            "unit": "us/word",
            "value": 11.274,
            "extra": "118.1% of baseline mean (raw 18.41 vs 15.60 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips",
            "unit": "us/word",
            "value": 599.252,
            "extra": "100.2% of baseline (raw 956.87 vs 956.29 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips p99",
            "unit": "us/word",
            "value": 627.471,
            "extra": "104.9% of baseline mean (raw 1003.74 vs 956.29 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips max",
            "unit": "us/word",
            "value": 641.243,
            "extra": "107.2% of baseline mean (raw 1024.99 vs 956.29 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB",
            "unit": "us/word",
            "value": 16.126,
            "extra": "99.8% of baseline (raw 24.48 vs 24.51 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB p99",
            "unit": "us/word",
            "value": 17.118,
            "extra": "105.9% of baseline mean (raw 25.98 vs 24.51 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB max",
            "unit": "us/word",
            "value": 17.739,
            "extra": "109.8% of baseline mean (raw 26.95 vs 24.51 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB",
            "unit": "us/word",
            "value": 19.323,
            "extra": "190.2% of baseline (raw 29.65 vs 15.60 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB p99",
            "unit": "us/word",
            "value": 50.461,
            "extra": "496.7% of baseline mean (raw 77.55 vs 15.60 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB max",
            "unit": "us/word",
            "value": 117.398,
            "extra": "1155.5% of baseline mean (raw 179.88 vs 15.60 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB",
            "unit": "us/word",
            "value": 47.926,
            "extra": "149.0% of baseline (raw 72.94 vs 48.92 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB p99",
            "unit": "us/word",
            "value": 133.187,
            "extra": "414.0% of baseline mean (raw 202.60 vs 48.92 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB max",
            "unit": "us/word",
            "value": 367.161,
            "extra": "1141.3% of baseline mean (raw 558.58 vs 48.92 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB",
            "unit": "us/word",
            "value": 266.285,
            "extra": "137.5% of baseline (raw 427.67 vs 311.42 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB p99",
            "unit": "us/word",
            "value": 892.292,
            "extra": "460.7% of baseline mean (raw 1433.64 vs 311.42 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB max",
            "unit": "us/word",
            "value": 972.086,
            "extra": "501.9% of baseline mean (raw 1566.72 vs 311.42 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB",
            "unit": "us/word",
            "value": 22.226,
            "extra": "100.3% of baseline (raw 37.80 vs 37.43 us/word); 8 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB p99",
            "unit": "us/word",
            "value": 225.885,
            "extra": "1019.3% of baseline mean (raw 385.49 vs 37.43 us/word); 8 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB max",
            "unit": "us/word",
            "value": 230.948,
            "extra": "1042.2% of baseline mean (raw 399.38 vs 37.43 us/word); 8 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "committer": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "distinct": true,
          "id": "ed9e24012801e4cecd67de47b95e222574661b47",
          "message": "Add Zenodo metadata and release 0.5.1",
          "timestamp": "2026-11-22T21:59:57-08:00",
          "tree_id": "dc198f61a13616c1c4397c6d6cd192f4bf4ba554",
          "url": "https://github.com/btue113/ECC-HyperCube/commit/ed9e24012801e4cecd67de47b95e222574661b47"
        },
        "date": 1796538491512,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "hard decode (255,163) 7 flips",
            "unit": "us/word",
            "value": 9.542,
            "extra": "99.9% of baseline (raw 15.59 vs 15.59 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips p99",
            "unit": "us/word",
            "value": 10.497,
            "extra": "109.9% of baseline mean (raw 17.14 vs 15.59 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips max",
            "unit": "us/word",
            "value": 11.266,
            "extra": "118.0% of baseline mean (raw 18.39 vs 15.59 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips",
            "unit": "us/word",
            "value": 598.056,
            "extra": "100.0% of baseline (raw 955.63 vs 955.56 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips p99",
            "unit": "us/word",
            "value": 626.451,
            "extra": "104.8% of baseline mean (raw 1003.05 vs 955.56 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips max",
            "unit": "us/word",
            "value": 642.547,
            "extra": "107.4% of baseline mean (raw 1026.43 vs 955.56 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB",
            "unit": "us/word",
            "value": 16.057,
            "extra": "99.4% of baseline (raw 24.61 vs 24.64 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB p99",
            "unit": "us/word",
            "value": 17.024,
            "extra": "105.3% of baseline mean (raw 26.06 vs 24.64 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB max",
            "unit": "us/word",
            "value": 17.768,
            "extra": "109.9% of baseline mean (raw 27.09 vs 24.64 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB",
            "unit": "us/word",
            "value": 19.275,
            "extra": "189.7% of baseline (raw 29.62 vs 15.59 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB p99",
            "unit": "us/word",
            "value": 50.405,
            "extra": "496.1% of baseline mean (raw 77.23 vs 15.59 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB max",
            "unit": "us/word",
            "value": 117.315,
            "extra": "1154.7% of baseline mean (raw 179.96 vs 15.59 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB",
            "unit": "us/word",
            "value": 47.487,
            "extra": "147.6% of baseline (raw 72.88 vs 49.37 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB p99",
            "unit": "us/word",
            "value": 133.03,
            "extra": "413.5% of baseline mean (raw 202.62 vs 49.37 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB max",
            "unit": "us/word",
            "value": 365.394,
            "extra": "1135.8% of baseline mean (raw 558.70 vs 49.37 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB",
            "unit": "us/word",
            "value": 266.546,
            "extra": "137.6% of baseline (raw 427.79 vs 310.61 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB p99",
            "unit": "us/word",
            "value": 890.908,
            "extra": "460.0% of baseline mean (raw 1429.21 vs 310.61 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB max",
            "unit": "us/word",
            "value": 974.851,
            "extra": "503.3% of baseline mean (raw 1563.38 vs 310.61 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB",
            "unit": "us/word",
            "value": 22.018,
            "extra": "99.4% of baseline (raw 37.81 vs 37.83 us/word); 8 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB p99",
            "unit": "us/word",
            "value": 224.408,
            "extra": "1012.7% of baseline mean (raw 386.89 vs 37.83 us/word); 8 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB max",
            "unit": "us/word",
            "value": 229.597,
            "extra": "1036.1% of baseline mean (raw 394.24 vs 37.83 us/word); 8 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "committer": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "distinct": true,
          "id": "f7bd72b1a960a10206271e017520953e7fbbbf98",
          "message": "Add Zenodo concept DOI to citation metadata and README",
          "timestamp": "2026-11-22T22:01:06-08:00",
          "tree_id": "b4f1cdb060c4d4583d96451a30ae79d6e81e6e43",
          "url": "https://github.com/btue113/ECC-HyperCube/commit/f7bd72b1a960a10206271e017520953e7fbbbf98"
        },
        "date": 1796538649184,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "hard decode (255,163) 7 flips",
            "unit": "us/word",
            "value": 9.559,
            "extra": "100.1% of baseline (raw 15.57 vs 15.60 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips p99",
            "unit": "us/word",
            "value": 10.48,
            "extra": "109.7% of baseline mean (raw 17.11 vs 15.60 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips max",
            "unit": "us/word",
            "value": 11.286,
            "extra": "118.2% of baseline mean (raw 18.37 vs 15.60 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips",
            "unit": "us/word",
            "value": 598.243,
            "extra": "100.0% of baseline (raw 955.38 vs 955.04 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips p99",
            "unit": "us/word",
            "value": 627.036,
            "extra": "104.9% of baseline mean (raw 1001.52 vs 955.04 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips max",
            "unit": "us/word",
            "value": 640.215,
            "extra": "107.1% of baseline mean (raw 1022.92 vs 955.04 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB",
            "unit": "us/word",
            "value": 16.142,
            "extra": "99.9% of baseline (raw 24.56 vs 24.52 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB p99",
            "unit": "us/word",
            "value": 17.134,
            "extra": "106.0% of baseline mean (raw 26.02 vs 24.52 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB max",
            "unit": "us/word",
            "value": 17.837,
            "extra": "110.4% of baseline mean (raw 27.05 vs 24.52 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB",
            "unit": "us/word",
            "value": 19.277,
            "extra": "189.7% of baseline (raw 29.63 vs 15.63 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB p99",
            "unit": "us/word",
            "value": 50.431,
            "extra": "496.4% of baseline mean (raw 77.54 vs 15.63 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB max",
            "unit": "us/word",
            "value": 116.255,
            "extra": "1144.2% of baseline mean (raw 178.59 vs 15.63 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB",
            "unit": "us/word",
            "value": 47.695,
            "extra": "148.3% of baseline (raw 72.78 vs 49.13 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB p99",
            "unit": "us/word",
            "value": 132.115,
            "extra": "410.7% of baseline mean (raw 201.60 vs 49.13 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB max",
            "unit": "us/word",
            "value": 364.708,
            "extra": "1133.7% of baseline mean (raw 558.50 vs 49.13 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB",
            "unit": "us/word",
            "value": 265.795,
            "extra": "137.2% of baseline (raw 426.93 vs 311.21 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB p99",
            "unit": "us/word",
            "value": 889.037,
            "extra": "459.0% of baseline mean (raw 1429.19 vs 311.21 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB max",
            "unit": "us/word",
            "value": 973.113,
            "extra": "502.4% of baseline mean (raw 1561.75 vs 311.21 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB",
            "unit": "us/word",
            "value": 22.221,
            "extra": "100.3% of baseline (raw 37.46 vs 36.98 us/word); 8 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB p99",
            "unit": "us/word",
            "value": 225.68,
            "extra": "1018.4% of baseline mean (raw 383.26 vs 36.98 us/word); 8 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB max",
            "unit": "us/word",
            "value": 232.024,
            "extra": "1047.0% of baseline mean (raw 391.76 vs 36.98 us/word); 8 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "committer": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "distinct": true,
          "id": "4c8ecf38ca7e88147031580e39a3d0306ee77c01",
          "message": "Add GitHub Actions CI, CONTRIBUTING.md, and native CPU build note",
          "timestamp": "2026-11-25T17:21:16-08:00",
          "tree_id": "4f57ba92fb0243e049c9d4c40ba17f895186a366",
          "url": "https://github.com/btue113/ECC-HyperCube/commit/4c8ecf38ca7e88147031580e39a3d0306ee77c01"
        },
        "date": 1796538806863,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "hard decode (255,163) 7 flips",
            "unit": "us/word",
            "value": 9.491,
            "extra": "99.4% of baseline (raw 15.57 vs 15.63 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips p99",
            "unit": "us/word",
            "value": 10.431,
            "extra": "109.2% of baseline mean (raw 17.10 vs 15.63 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips max",
            "unit": "us/word",
            "value": 11.251,
            "extra": "117.8% of baseline mean (raw 18.34 vs 15.63 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips",
            "unit": "us/word",
            "value": 597.067,
            "extra": "99.8% of baseline (raw 955.05 vs 956.86 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips p99",
            "unit": "us/word",
            "value": 626.189,
            "extra": "104.7% of baseline mean (raw 1001.42 vs 956.86 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips max",
            "unit": "us/word",
            "value": 639.735,
            "extra": "107.0% of baseline mean (raw 1023.66 vs 956.86 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB",
            "unit": "us/word",
            "value": 16.219,
            "extra": "100.4% of baseline (raw 24.56 vs 24.54 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB p99",
            "unit": "us/word",
            "value": 17.163,
            "extra": "106.2% of baseline mean (raw 26.04 vs 24.54 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB max",
            "unit": "us/word",
            "value": 17.751,
            "extra": "109.8% of baseline mean (raw 26.98 vs 24.54 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB",
            "unit": "us/word",
            "value": 19.281,
            "extra": "189.8% of baseline (raw 29.64 vs 15.64 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB p99",
            "unit": "us/word",
            "value": 50.411,
            "extra": "496.2% of baseline mean (raw 77.58 vs 15.64 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB max",
            "unit": "us/word",
            "value": 116.259,
            "extra": "1144.3% of baseline mean (raw 178.95 vs 15.64 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB",
            "unit": "us/word",
            "value": 47.697,
            "extra": "148.3% of baseline (raw 72.71 vs 49.22 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB p99",
            "unit": "us/word",
            "value": 131.766,
            "extra": "409.6% of baseline mean (raw 201.48 vs 49.22 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB max",
            "unit": "us/word",
            "value": 363.902,
            "extra": "1131.2% of baseline mean (raw 554.66 vs 49.22 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB",
            "unit": "us/word",
            "value": 265.844,
            "extra": "137.3% of baseline (raw 427.27 vs 311.28 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB p99",
            "unit": "us/word",
            "value": 886.878,
            "extra": "457.9% of baseline mean (raw 1424.87 vs 311.28 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB max",
            "unit": "us/word",
            "value": 970.946,
            "extra": "501.3% of baseline mean (raw 1560.51 vs 311.28 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB",
            "unit": "us/word",
            "value": 21.964,
            "extra": "99.1% of baseline (raw 37.80 vs 38.00 us/word); 8 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB p99",
            "unit": "us/word",
            "value": 224.711,
            "extra": "1014.0% of baseline mean (raw 386.75 vs 38.00 us/word); 8 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB max",
            "unit": "us/word",
            "value": 229.415,
            "extra": "1035.3% of baseline mean (raw 394.85 vs 38.00 us/word); 8 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "committer": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "distinct": true,
          "id": "77397a7375e7841959a72bb05c15535c4907b126",
          "message": "Add cheap first pass for RM ensemble and lock-free RmScratch\n\nEnsemble decoding first tries a small list (L = 1, then L = 4 for lists of 16 or\nmore) on the identity cube and returns early when the decision clears copy 0's\nbar: the distance test or cost <= pruned bound (both prove maximum likelihood), or\nthe ensemble's existing heuristics (fewer than d/2 flips, runner-up ratio at\nL >= 4). Paired over 1.4M AWGN frames (RM(3,7), RM(4,8), RM(2,8), 8x8), 2 decisions\ndiffer from the full ensemble; decoding is 1.4-2.9x faster at medium and high SNR.\n\nRmScratch holds the cached list decoders, keyed by dimension and list width, so\ncallers can decode lock-free from many threads through the *_with_scratch methods;\nthe existing methods keep using the internal Mutex.",
          "timestamp": "2026-11-25T21:30:43-08:00",
          "tree_id": "e1283b23e7b6365230c3d9018d553bcc5b8ef6bb",
          "url": "https://github.com/btue113/ECC-HyperCube/commit/77397a7375e7841959a72bb05c15535c4907b126"
        },
        "date": 1796538955557,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "hard decode (255,163) 7 flips",
            "unit": "us/word",
            "value": 9.561,
            "extra": "100.1% of baseline (raw 15.61 vs 15.58 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips p99",
            "unit": "us/word",
            "value": 10.497,
            "extra": "109.9% of baseline mean (raw 17.12 vs 15.58 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips max",
            "unit": "us/word",
            "value": 11.32,
            "extra": "118.5% of baseline mean (raw 18.48 vs 15.58 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips",
            "unit": "us/word",
            "value": 596.922,
            "extra": "99.8% of baseline (raw 954.82 vs 956.66 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips p99",
            "unit": "us/word",
            "value": 626.288,
            "extra": "104.7% of baseline mean (raw 1001.98 vs 956.66 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips max",
            "unit": "us/word",
            "value": 639.793,
            "extra": "107.0% of baseline mean (raw 1023.56 vs 956.66 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB",
            "unit": "us/word",
            "value": 16.206,
            "extra": "100.3% of baseline (raw 24.61 vs 24.54 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB p99",
            "unit": "us/word",
            "value": 17.118,
            "extra": "105.9% of baseline mean (raw 25.99 vs 24.54 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB max",
            "unit": "us/word",
            "value": 17.891,
            "extra": "110.7% of baseline mean (raw 27.14 vs 24.54 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB",
            "unit": "us/word",
            "value": 10.178,
            "extra": "100.2% of baseline (raw 15.61 vs 15.59 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB p99",
            "unit": "us/word",
            "value": 52.594,
            "extra": "517.7% of baseline mean (raw 80.69 vs 15.59 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB max",
            "unit": "us/word",
            "value": 118.609,
            "extra": "1167.4% of baseline mean (raw 181.74 vs 15.59 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB",
            "unit": "us/word",
            "value": 32.133,
            "extra": "99.9% of baseline (raw 48.99 vs 49.08 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB p99",
            "unit": "us/word",
            "value": 136.535,
            "extra": "424.4% of baseline mean (raw 207.37 vs 49.08 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB max",
            "unit": "us/word",
            "value": 371.964,
            "extra": "1156.2% of baseline mean (raw 568.23 vs 49.08 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB",
            "unit": "us/word",
            "value": 193.651,
            "extra": "100.0% of baseline (raw 311.26 vs 311.15 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB p99",
            "unit": "us/word",
            "value": 988.928,
            "extra": "510.6% of baseline mean (raw 1586.71 vs 311.15 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB max",
            "unit": "us/word",
            "value": 1112.241,
            "extra": "574.3% of baseline mean (raw 1788.89 vs 311.15 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB",
            "unit": "us/word",
            "value": 22.193,
            "extra": "100.1% of baseline (raw 37.81 vs 37.76 us/word); 8 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB p99",
            "unit": "us/word",
            "value": 228.191,
            "extra": "1029.7% of baseline mean (raw 389.19 vs 37.76 us/word); 8 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB max",
            "unit": "us/word",
            "value": 232.926,
            "extra": "1051.1% of baseline mean (raw 397.33 vs 37.76 us/word); 8 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "committer": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "distinct": true,
          "id": "606b78af367a97cd386820ffc5010c3fbab02126",
          "message": "Add per-commit perf tracking: fixed decode workloads charted on GitHub Pages\n\nexamples/perf_ci.rs times fixed single-thread decode workloads (hard, SCL, ensemble, GLDPC) and writes customSmallerIsBetter JSON; .github/workflows/perf.yml runs it on every push to main and appends the results to a chart on gh-pages (/dev/bench/).",
          "timestamp": "2026-11-25T21:46:49-08:00",
          "tree_id": "6d849e1639ff39648ece4695a7edcf0dc8d0cb2d",
          "url": "https://github.com/btue113/ECC-HyperCube/commit/606b78af367a97cd386820ffc5010c3fbab02126"
        },
        "date": 1796539104422,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "hard decode (255,163) 7 flips",
            "unit": "us/word",
            "value": 9.567,
            "extra": "100.2% of baseline (raw 15.60 vs 15.58 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips p99",
            "unit": "us/word",
            "value": 10.501,
            "extra": "110.0% of baseline mean (raw 17.14 vs 15.58 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips max",
            "unit": "us/word",
            "value": 11.285,
            "extra": "118.2% of baseline mean (raw 18.41 vs 15.58 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips",
            "unit": "us/word",
            "value": 598.527,
            "extra": "100.1% of baseline (raw 956.91 vs 955.76 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips p99",
            "unit": "us/word",
            "value": 626.957,
            "extra": "104.8% of baseline mean (raw 1001.75 vs 955.76 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips max",
            "unit": "us/word",
            "value": 639.871,
            "extra": "107.0% of baseline mean (raw 1023.01 vs 955.76 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB",
            "unit": "us/word",
            "value": 16.012,
            "extra": "99.1% of baseline (raw 24.55 vs 24.71 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB p99",
            "unit": "us/word",
            "value": 17.025,
            "extra": "105.4% of baseline mean (raw 26.03 vs 24.71 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB max",
            "unit": "us/word",
            "value": 17.644,
            "extra": "109.2% of baseline mean (raw 27.01 vs 24.71 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB",
            "unit": "us/word",
            "value": 10.159,
            "extra": "100.0% of baseline (raw 15.58 vs 15.59 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB p99",
            "unit": "us/word",
            "value": 52.678,
            "extra": "518.5% of baseline mean (raw 80.60 vs 15.59 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB max",
            "unit": "us/word",
            "value": 118.629,
            "extra": "1167.6% of baseline mean (raw 182.05 vs 15.59 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB",
            "unit": "us/word",
            "value": 32.186,
            "extra": "100.1% of baseline (raw 49.03 vs 49.05 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB p99",
            "unit": "us/word",
            "value": 136.598,
            "extra": "424.6% of baseline mean (raw 208.58 vs 49.05 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB max",
            "unit": "us/word",
            "value": 373.496,
            "extra": "1161.0% of baseline mean (raw 568.86 vs 49.05 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB",
            "unit": "us/word",
            "value": 193.481,
            "extra": "99.9% of baseline (raw 310.50 vs 310.81 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB p99",
            "unit": "us/word",
            "value": 985.387,
            "extra": "508.8% of baseline mean (raw 1580.68 vs 310.81 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB max",
            "unit": "us/word",
            "value": 1116.767,
            "extra": "576.6% of baseline mean (raw 1792.22 vs 310.81 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB",
            "unit": "us/word",
            "value": 22.174,
            "extra": "100.1% of baseline (raw 37.27 vs 37.99 us/word); 8 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB p99",
            "unit": "us/word",
            "value": 226.706,
            "extra": "1023.0% of baseline mean (raw 380.08 vs 37.99 us/word); 8 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB max",
            "unit": "us/word",
            "value": 232.865,
            "extra": "1050.8% of baseline mean (raw 390.41 vs 37.99 us/word); 8 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "committer": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "distinct": true,
          "id": "179e6b2045ed92e0083cef39068e0972f93ec365",
          "message": "Add perf backfill: measure every past commit with today's workloads\n\nexamples/perf_ci.rs now skips a workload that panics and tags workloads by the API they need (perf-group). ci/perf_backfill.py exports each first-parent commit, strips the groups that commit lacks, builds it in a fresh target dir and runs it; the manual Perf backfill workflow does this on one runner and replaces the chart history on gh-pages.",
          "timestamp": "2026-11-25T22:16:20-08:00",
          "tree_id": "6c8ee5be698cfcf3b807114649d8efc88ed6624e",
          "url": "https://github.com/btue113/ECC-HyperCube/commit/179e6b2045ed92e0083cef39068e0972f93ec365"
        },
        "date": 1796539253275,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "hard decode (255,163) 7 flips",
            "unit": "us/word",
            "value": 9.573,
            "extra": "100.2% of baseline (raw 15.63 vs 15.60 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips p99",
            "unit": "us/word",
            "value": 10.508,
            "extra": "110.0% of baseline mean (raw 17.14 vs 15.60 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips max",
            "unit": "us/word",
            "value": 11.302,
            "extra": "118.3% of baseline mean (raw 18.52 vs 15.60 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips",
            "unit": "us/word",
            "value": 599.517,
            "extra": "100.3% of baseline (raw 957.30 vs 955.65 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips p99",
            "unit": "us/word",
            "value": 627.147,
            "extra": "104.9% of baseline mean (raw 1001.85 vs 955.65 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips max",
            "unit": "us/word",
            "value": 640.744,
            "extra": "107.1% of baseline mean (raw 1024.44 vs 955.65 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB",
            "unit": "us/word",
            "value": 16.141,
            "extra": "99.9% of baseline (raw 24.56 vs 24.55 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB p99",
            "unit": "us/word",
            "value": 17.094,
            "extra": "105.8% of baseline mean (raw 26.00 vs 24.55 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB max",
            "unit": "us/word",
            "value": 17.781,
            "extra": "110.0% of baseline mean (raw 26.98 vs 24.55 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB",
            "unit": "us/word",
            "value": 10.149,
            "extra": "99.9% of baseline (raw 15.59 vs 15.59 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB p99",
            "unit": "us/word",
            "value": 52.469,
            "extra": "516.4% of baseline mean (raw 80.54 vs 15.59 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB max",
            "unit": "us/word",
            "value": 118.775,
            "extra": "1169.0% of baseline mean (raw 182.18 vs 15.59 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB",
            "unit": "us/word",
            "value": 32.074,
            "extra": "99.7% of baseline (raw 48.98 vs 49.18 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB p99",
            "unit": "us/word",
            "value": 135.949,
            "extra": "422.6% of baseline mean (raw 207.61 vs 49.18 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB max",
            "unit": "us/word",
            "value": 370.232,
            "extra": "1150.9% of baseline mean (raw 566.14 vs 49.18 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB",
            "unit": "us/word",
            "value": 193.877,
            "extra": "100.1% of baseline (raw 311.07 vs 310.86 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB p99",
            "unit": "us/word",
            "value": 986.767,
            "extra": "509.5% of baseline mean (raw 1584.91 vs 310.86 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB max",
            "unit": "us/word",
            "value": 1111.518,
            "extra": "573.9% of baseline mean (raw 1787.64 vs 310.86 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB",
            "unit": "us/word",
            "value": 22.436,
            "extra": "101.2% of baseline (raw 37.89 vs 37.37 us/word); 8 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB p99",
            "unit": "us/word",
            "value": 229.49,
            "extra": "1035.6% of baseline mean (raw 387.50 vs 37.37 us/word); 8 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB max",
            "unit": "us/word",
            "value": 237.085,
            "extra": "1069.9% of baseline mean (raw 401.12 vs 37.37 us/word); 8 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "committer": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "distinct": true,
          "id": "194c5c454e5aea79099f94235b3c747ff9fdf1c0",
          "message": "Refresh RM ensemble timings and add WER curve figure\n\nRemeasured the RM ensemble decode times after the cheap first pass (M3 Pro, 8 threads, same method as before): (128,64) 8x4 is now 2.3x faster than software SCL8 and (512,256) 32x8 17x slower (was 25x). WER results are unchanged.\n\ndocs/wer/wer_curves.svg plots WER vs Eb/N0 at n = 128, 256, 512 and 1024 for the RM ensemble, GLDPC and AFF3CT polar SCL8/ASCL128 + CRC-11, from 72 fresh points in docs/wer/wer.csv. scripts/wer_curves.py measures and plots them. docs/, scripts/ and ci/ are excluded from the published crate.",
          "timestamp": "2026-11-25T22:37:06-08:00",
          "tree_id": "2b8a5b6ff57f55315eaff5d3e44726f41eec8954",
          "url": "https://github.com/btue113/ECC-HyperCube/commit/194c5c454e5aea79099f94235b3c747ff9fdf1c0"
        },
        "date": 1796539402048,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "hard decode (255,163) 7 flips",
            "unit": "us/word",
            "value": 9.543,
            "extra": "99.9% of baseline (raw 15.56 vs 15.59 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips p99",
            "unit": "us/word",
            "value": 10.508,
            "extra": "110.0% of baseline mean (raw 17.12 vs 15.59 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips max",
            "unit": "us/word",
            "value": 11.171,
            "extra": "117.0% of baseline mean (raw 18.25 vs 15.59 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips",
            "unit": "us/word",
            "value": 597.895,
            "extra": "100.0% of baseline (raw 955.19 vs 955.42 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips p99",
            "unit": "us/word",
            "value": 626.963,
            "extra": "104.8% of baseline mean (raw 1001.99 vs 955.42 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips max",
            "unit": "us/word",
            "value": 639.727,
            "extra": "107.0% of baseline mean (raw 1023.30 vs 955.42 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB",
            "unit": "us/word",
            "value": 16.3,
            "extra": "100.9% of baseline (raw 24.68 vs 24.50 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB p99",
            "unit": "us/word",
            "value": 17.172,
            "extra": "106.3% of baseline mean (raw 26.03 vs 24.50 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB max",
            "unit": "us/word",
            "value": 17.937,
            "extra": "111.0% of baseline mean (raw 27.19 vs 24.50 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB",
            "unit": "us/word",
            "value": 10.168,
            "extra": "100.1% of baseline (raw 15.60 vs 15.58 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB p99",
            "unit": "us/word",
            "value": 52.606,
            "extra": "517.8% of baseline mean (raw 80.67 vs 15.58 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB max",
            "unit": "us/word",
            "value": 119.343,
            "extra": "1174.6% of baseline mean (raw 183.01 vs 15.58 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB",
            "unit": "us/word",
            "value": 32.161,
            "extra": "100.0% of baseline (raw 48.99 vs 48.98 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB p99",
            "unit": "us/word",
            "value": 137.074,
            "extra": "426.1% of baseline mean (raw 208.48 vs 48.98 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB max",
            "unit": "us/word",
            "value": 371.142,
            "extra": "1153.7% of baseline mean (raw 566.96 vs 48.98 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB",
            "unit": "us/word",
            "value": 193.563,
            "extra": "99.9% of baseline (raw 310.86 vs 310.86 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB p99",
            "unit": "us/word",
            "value": 987.774,
            "extra": "510.0% of baseline mean (raw 1584.75 vs 310.86 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB max",
            "unit": "us/word",
            "value": 1115.781,
            "extra": "576.1% of baseline mean (raw 1794.04 vs 310.86 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB",
            "unit": "us/word",
            "value": 22.261,
            "extra": "100.5% of baseline (raw 37.96 vs 37.79 us/word); 8 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB p99",
            "unit": "us/word",
            "value": 228.444,
            "extra": "1030.9% of baseline mean (raw 389.81 vs 37.79 us/word); 8 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB max",
            "unit": "us/word",
            "value": 232.563,
            "extra": "1049.5% of baseline mean (raw 402.04 vs 37.79 us/word); 8 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "committer": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "distinct": true,
          "id": "fee9cfbfb1ba5016178f9e068d3bb31dec8511a7",
          "message": "Perf: measure every commit against a pinned baseline on the same runner [skip ci]\n\nubuntu-latest runners come in CPUs 1.3-1.6x apart, which raised a false 1.54x alert on a docs-only commit. ci/perf.py (was perf_backfill.py) now builds the commit and baseline 179e6b2 from today's perf_ci.rs, runs them alternately three times on the same runner, and reports the commit's time as a percentage of the baseline's, with absolute us/word, word errors and the runner CPU in extra. The alert threshold drops from 150% to 115%. The backfill uses the same method.",
          "timestamp": "2026-11-26T00:36:24-08:00",
          "tree_id": "6a04c91592717a5a4824e6eb7246c08d82b169d8",
          "url": "https://github.com/btue113/ECC-HyperCube/commit/fee9cfbfb1ba5016178f9e068d3bb31dec8511a7"
        },
        "date": 1796539550792,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "hard decode (255,163) 7 flips",
            "unit": "us/word",
            "value": 9.581,
            "extra": "100.3% of baseline (raw 15.62 vs 15.57 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips p99",
            "unit": "us/word",
            "value": 10.518,
            "extra": "110.1% of baseline mean (raw 17.16 vs 15.57 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips max",
            "unit": "us/word",
            "value": 11.249,
            "extra": "117.8% of baseline mean (raw 18.35 vs 15.57 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips",
            "unit": "us/word",
            "value": 598.335,
            "extra": "100.1% of baseline (raw 955.34 vs 954.78 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips p99",
            "unit": "us/word",
            "value": 627.593,
            "extra": "104.9% of baseline mean (raw 1001.49 vs 954.78 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips max",
            "unit": "us/word",
            "value": 640.753,
            "extra": "107.1% of baseline mean (raw 1023.62 vs 954.78 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB",
            "unit": "us/word",
            "value": 16.112,
            "extra": "99.7% of baseline (raw 24.49 vs 24.54 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB p99",
            "unit": "us/word",
            "value": 17.119,
            "extra": "105.9% of baseline mean (raw 26.00 vs 24.54 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB max",
            "unit": "us/word",
            "value": 17.768,
            "extra": "110.0% of baseline mean (raw 26.99 vs 24.54 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB",
            "unit": "us/word",
            "value": 10.138,
            "extra": "99.8% of baseline (raw 15.56 vs 15.58 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB p99",
            "unit": "us/word",
            "value": 52.53,
            "extra": "517.0% of baseline mean (raw 80.59 vs 15.58 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB max",
            "unit": "us/word",
            "value": 118.673,
            "extra": "1168.0% of baseline mean (raw 181.97 vs 15.58 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB",
            "unit": "us/word",
            "value": 32.199,
            "extra": "100.1% of baseline (raw 48.95 vs 49.08 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB p99",
            "unit": "us/word",
            "value": 136.265,
            "extra": "423.6% of baseline mean (raw 207.50 vs 49.08 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB max",
            "unit": "us/word",
            "value": 373.376,
            "extra": "1160.6% of baseline mean (raw 568.78 vs 49.08 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB",
            "unit": "us/word",
            "value": 194.08,
            "extra": "100.2% of baseline (raw 311.43 vs 311.05 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB p99",
            "unit": "us/word",
            "value": 989.279,
            "extra": "510.8% of baseline mean (raw 1585.79 vs 311.05 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB max",
            "unit": "us/word",
            "value": 1117.719,
            "extra": "577.1% of baseline mean (raw 1791.68 vs 311.05 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB",
            "unit": "us/word",
            "value": 22.077,
            "extra": "99.6% of baseline (raw 37.55 vs 37.79 us/word); 8 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB p99",
            "unit": "us/word",
            "value": 226.373,
            "extra": "1021.5% of baseline mean (raw 384.55 vs 37.79 us/word); 8 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB max",
            "unit": "us/word",
            "value": 231.964,
            "extra": "1046.8% of baseline mean (raw 395.28 vs 37.79 us/word); 8 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "committer": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "distinct": true,
          "id": "faf74730677ad62a4a54ea4310f05e2eb3809eba",
          "message": "Polish README badges, scratch methods, cheap first pass, and contributing link",
          "timestamp": "2026-11-26T15:59:44-08:00",
          "tree_id": "57820459e3592c3ae12a19dc24aea53fcf5a8cdf",
          "url": "https://github.com/btue113/ECC-HyperCube/commit/faf74730677ad62a4a54ea4310f05e2eb3809eba"
        },
        "date": 1796539699871,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "hard decode (255,163) 7 flips",
            "unit": "us/word",
            "value": 9.552,
            "extra": "100.0% of baseline (raw 15.62 vs 15.62 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips p99",
            "unit": "us/word",
            "value": 10.497,
            "extra": "109.9% of baseline mean (raw 17.17 vs 15.62 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips max",
            "unit": "us/word",
            "value": 11.254,
            "extra": "117.8% of baseline mean (raw 18.42 vs 15.62 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips",
            "unit": "us/word",
            "value": 597.666,
            "extra": "99.9% of baseline (raw 956.96 vs 958.83 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips p99",
            "unit": "us/word",
            "value": 625.536,
            "extra": "104.6% of baseline mean (raw 1002.32 vs 958.83 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips max",
            "unit": "us/word",
            "value": 637.821,
            "extra": "106.7% of baseline mean (raw 1022.25 vs 958.83 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB",
            "unit": "us/word",
            "value": 16.254,
            "extra": "100.6% of baseline (raw 24.67 vs 24.53 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB p99",
            "unit": "us/word",
            "value": 17.213,
            "extra": "106.5% of baseline mean (raw 26.23 vs 24.53 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB max",
            "unit": "us/word",
            "value": 17.756,
            "extra": "109.9% of baseline mean (raw 27.09 vs 24.53 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB",
            "unit": "us/word",
            "value": 10.156,
            "extra": "100.0% of baseline (raw 15.57 vs 15.57 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB p99",
            "unit": "us/word",
            "value": 52.517,
            "extra": "516.9% of baseline mean (raw 80.54 vs 15.57 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB max",
            "unit": "us/word",
            "value": 119.318,
            "extra": "1174.4% of baseline mean (raw 183.42 vs 15.57 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB",
            "unit": "us/word",
            "value": 32.15,
            "extra": "99.9% of baseline (raw 49.04 vs 49.07 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB p99",
            "unit": "us/word",
            "value": 136.059,
            "extra": "422.9% of baseline mean (raw 207.41 vs 49.07 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB max",
            "unit": "us/word",
            "value": 371.515,
            "extra": "1154.8% of baseline mean (raw 565.21 vs 49.07 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB",
            "unit": "us/word",
            "value": 193.633,
            "extra": "100.0% of baseline (raw 310.87 vs 311.14 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB p99",
            "unit": "us/word",
            "value": 986.764,
            "extra": "509.5% of baseline mean (raw 1587.27 vs 311.14 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB max",
            "unit": "us/word",
            "value": 1113.818,
            "extra": "575.1% of baseline mean (raw 1797.49 vs 311.14 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB",
            "unit": "us/word",
            "value": 22.378,
            "extra": "101.0% of baseline (raw 38.25 vs 37.60 us/word); 8 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB p99",
            "unit": "us/word",
            "value": 230.788,
            "extra": "1041.5% of baseline mean (raw 392.07 vs 37.60 us/word); 8 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB max",
            "unit": "us/word",
            "value": 238.418,
            "extra": "1075.9% of baseline mean (raw 405.00 vs 37.60 us/word); 8 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "committer": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "distinct": true,
          "id": "25ceb05ec1653eeb422ec02dd01c7f80fecc1798",
          "message": "Perf: chart normalized us/word and stabilize CI benchmark runs",
          "timestamp": "2026-11-26T15:59:44-08:00",
          "tree_id": "aa3f277968da078cb04c73c170c2a773c453f58b",
          "url": "https://github.com/btue113/ECC-HyperCube/commit/25ceb05ec1653eeb422ec02dd01c7f80fecc1798"
        },
        "date": 1796539848712,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "hard decode (255,163) 7 flips",
            "unit": "us/word",
            "value": 9.575,
            "extra": "100.3% of baseline (raw 15.59 vs 15.57 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips p99",
            "unit": "us/word",
            "value": 10.512,
            "extra": "110.1% of baseline mean (raw 17.13 vs 15.57 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips max",
            "unit": "us/word",
            "value": 11.222,
            "extra": "117.5% of baseline mean (raw 18.31 vs 15.57 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips",
            "unit": "us/word",
            "value": 598.576,
            "extra": "100.1% of baseline (raw 956.84 vs 955.56 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips p99",
            "unit": "us/word",
            "value": 626.712,
            "extra": "104.8% of baseline mean (raw 1001.72 vs 955.56 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips max",
            "unit": "us/word",
            "value": 640.342,
            "extra": "107.1% of baseline mean (raw 1023.95 vs 955.56 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB",
            "unit": "us/word",
            "value": 16.169,
            "extra": "100.1% of baseline (raw 24.61 vs 24.58 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB p99",
            "unit": "us/word",
            "value": 17.087,
            "extra": "105.7% of baseline mean (raw 25.99 vs 24.58 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB max",
            "unit": "us/word",
            "value": 17.763,
            "extra": "109.9% of baseline mean (raw 26.88 vs 24.58 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB",
            "unit": "us/word",
            "value": 10.194,
            "extra": "100.3% of baseline (raw 15.61 vs 15.55 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB p99",
            "unit": "us/word",
            "value": 52.759,
            "extra": "519.3% of baseline mean (raw 80.82 vs 15.55 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB max",
            "unit": "us/word",
            "value": 119.461,
            "extra": "1175.8% of baseline mean (raw 182.82 vs 15.55 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB",
            "unit": "us/word",
            "value": 32.238,
            "extra": "100.2% of baseline (raw 49.02 vs 48.91 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB p99",
            "unit": "us/word",
            "value": 136.672,
            "extra": "424.8% of baseline mean (raw 207.74 vs 48.91 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB max",
            "unit": "us/word",
            "value": 371.567,
            "extra": "1155.0% of baseline mean (raw 564.93 vs 48.91 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB",
            "unit": "us/word",
            "value": 193.76,
            "extra": "100.0% of baseline (raw 311.11 vs 310.83 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB p99",
            "unit": "us/word",
            "value": 985.04,
            "extra": "508.6% of baseline mean (raw 1583.30 vs 310.83 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB max",
            "unit": "us/word",
            "value": 1119.087,
            "extra": "577.8% of baseline mean (raw 1795.71 vs 310.83 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB",
            "unit": "us/word",
            "value": 22.501,
            "extra": "101.5% of baseline (raw 37.85 vs 37.67 us/word); 8 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB p99",
            "unit": "us/word",
            "value": 231.456,
            "extra": "1044.5% of baseline mean (raw 388.19 vs 37.67 us/word); 8 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB max",
            "unit": "us/word",
            "value": 237.652,
            "extra": "1072.4% of baseline mean (raw 398.70 vs 37.67 us/word); 8 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "committer": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "distinct": true,
          "id": "75acfd4a31720444655bf033951bfbb56fa7468a",
          "message": "Perf: pin runs to core 1, note REF_BASE_US next to PERF_BASELINE\n\nCore 0 handles most interrupts on Linux runners, so pin perf_ci to core 1 (core 0\non a single-core machine). Changing PERF_BASELINE also requires updating\nREF_BASE_US; say so in perf.yml. Ignore ci/__pycache__/.",
          "timestamp": "2026-11-27T01:25:07-08:00",
          "tree_id": "040bd2e8212258b16c1b88f100fc395a6c3d5d98",
          "url": "https://github.com/btue113/ECC-HyperCube/commit/75acfd4a31720444655bf033951bfbb56fa7468a"
        },
        "date": 1796539997266,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "hard decode (255,163) 7 flips",
            "unit": "us/word",
            "value": 9.533,
            "extra": "99.8% of baseline (raw 15.57 vs 15.62 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips p99",
            "unit": "us/word",
            "value": 10.486,
            "extra": "109.8% of baseline mean (raw 17.13 vs 15.62 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips max",
            "unit": "us/word",
            "value": 11.288,
            "extra": "118.2% of baseline mean (raw 18.45 vs 15.62 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips",
            "unit": "us/word",
            "value": 597.609,
            "extra": "99.9% of baseline (raw 954.85 vs 954.92 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips p99",
            "unit": "us/word",
            "value": 627.108,
            "extra": "104.9% of baseline mean (raw 1001.78 vs 954.92 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips max",
            "unit": "us/word",
            "value": 641.367,
            "extra": "107.3% of baseline mean (raw 1024.08 vs 954.92 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB",
            "unit": "us/word",
            "value": 16.155,
            "extra": "100.0% of baseline (raw 24.51 vs 24.50 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB p99",
            "unit": "us/word",
            "value": 17.154,
            "extra": "106.1% of baseline mean (raw 26.00 vs 24.50 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB max",
            "unit": "us/word",
            "value": 17.821,
            "extra": "110.3% of baseline mean (raw 27.01 vs 24.50 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB",
            "unit": "us/word",
            "value": 10.17,
            "extra": "100.1% of baseline (raw 15.64 vs 15.59 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB p99",
            "unit": "us/word",
            "value": 52.567,
            "extra": "517.4% of baseline mean (raw 80.95 vs 15.59 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB max",
            "unit": "us/word",
            "value": 119.087,
            "extra": "1172.1% of baseline mean (raw 182.85 vs 15.59 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB",
            "unit": "us/word",
            "value": 32.088,
            "extra": "99.7% of baseline (raw 49.06 vs 49.06 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB p99",
            "unit": "us/word",
            "value": 135.674,
            "extra": "421.7% of baseline mean (raw 207.87 vs 49.06 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB max",
            "unit": "us/word",
            "value": 370.263,
            "extra": "1151.0% of baseline mean (raw 566.83 vs 49.06 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB",
            "unit": "us/word",
            "value": 193.612,
            "extra": "100.0% of baseline (raw 310.67 vs 311.46 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB p99",
            "unit": "us/word",
            "value": 987.342,
            "extra": "509.8% of baseline mean (raw 1584.49 vs 311.46 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB max",
            "unit": "us/word",
            "value": 1110.203,
            "extra": "573.2% of baseline mean (raw 1787.63 vs 311.46 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB",
            "unit": "us/word",
            "value": 22.143,
            "extra": "99.9% of baseline (raw 37.68 vs 37.74 us/word); 8 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB p99",
            "unit": "us/word",
            "value": 227.334,
            "extra": "1025.9% of baseline mean (raw 385.02 vs 37.74 us/word); 8 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB max",
            "unit": "us/word",
            "value": 231.565,
            "extra": "1045.0% of baseline mean (raw 394.33 vs 37.74 us/word); 8 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "committer": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "distinct": true,
          "id": "6b6f8793a9618d11c988b3ef95133ebf68a37197",
          "message": "Add cyclic single-block EG(2, 2^s) hard-decision codec (EgCyclic)",
          "timestamp": "2026-11-27T10:55:46-08:00",
          "tree_id": "306f06af755a6b56407d9a7041958ab75d6485d9",
          "url": "https://github.com/btue113/ECC-HyperCube/commit/6b6f8793a9618d11c988b3ef95133ebf68a37197"
        },
        "date": 1796540146507,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "hard decode (255,163) 7 flips",
            "unit": "us/word",
            "value": 9.567,
            "extra": "100.2% of baseline (raw 15.59 vs 15.61 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips p99",
            "unit": "us/word",
            "value": 10.507,
            "extra": "110.0% of baseline mean (raw 17.13 vs 15.61 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips max",
            "unit": "us/word",
            "value": 11.232,
            "extra": "117.6% of baseline mean (raw 18.31 vs 15.61 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips",
            "unit": "us/word",
            "value": 596.689,
            "extra": "99.8% of baseline (raw 955.65 vs 956.26 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips p99",
            "unit": "us/word",
            "value": 626.111,
            "extra": "104.7% of baseline mean (raw 1002.19 vs 956.26 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips max",
            "unit": "us/word",
            "value": 640.225,
            "extra": "107.1% of baseline mean (raw 1023.81 vs 956.26 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB",
            "unit": "us/word",
            "value": 16.089,
            "extra": "99.6% of baseline (raw 24.54 vs 24.65 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB p99",
            "unit": "us/word",
            "value": 17.012,
            "extra": "105.3% of baseline mean (raw 26.06 vs 24.65 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB max",
            "unit": "us/word",
            "value": 17.781,
            "extra": "110.0% of baseline mean (raw 27.10 vs 24.65 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB",
            "unit": "us/word",
            "value": 10.216,
            "extra": "100.6% of baseline (raw 15.64 vs 15.58 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB p99",
            "unit": "us/word",
            "value": 52.509,
            "extra": "516.8% of baseline mean (raw 80.68 vs 15.58 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB max",
            "unit": "us/word",
            "value": 117.852,
            "extra": "1160.0% of baseline mean (raw 181.31 vs 15.58 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB",
            "unit": "us/word",
            "value": 32.099,
            "extra": "99.8% of baseline (raw 49.01 vs 49.07 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB p99",
            "unit": "us/word",
            "value": 136.512,
            "extra": "424.3% of baseline mean (raw 207.96 vs 49.07 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB max",
            "unit": "us/word",
            "value": 372.822,
            "extra": "1158.9% of baseline mean (raw 568.69 vs 49.07 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB",
            "unit": "us/word",
            "value": 194.018,
            "extra": "100.2% of baseline (raw 311.02 vs 310.81 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB p99",
            "unit": "us/word",
            "value": 986.588,
            "extra": "509.4% of baseline mean (raw 1581.77 vs 310.81 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB max",
            "unit": "us/word",
            "value": 1119.641,
            "extra": "578.1% of baseline mean (raw 1798.03 vs 310.81 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB",
            "unit": "us/word",
            "value": 22.274,
            "extra": "100.5% of baseline (raw 37.88 vs 37.46 us/word); 8 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB p99",
            "unit": "us/word",
            "value": 227.894,
            "extra": "1028.4% of baseline mean (raw 387.53 vs 37.46 us/word); 8 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB max",
            "unit": "us/word",
            "value": 233.004,
            "extra": "1051.5% of baseline mean (raw 396.22 vs 37.46 us/word); 8 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "committer": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "distinct": true,
          "id": "caa630463e931ee0c5fc91d7b9bf24813b2a4918",
          "message": "Document EgCyclic in README and add hard-decision WER curves vs. BCH",
          "timestamp": "2026-11-27T19:44:23-08:00",
          "tree_id": "0ce8deb5aee74c84e5e0e5de9f2d2e8b3136f89e",
          "url": "https://github.com/btue113/ECC-HyperCube/commit/caa630463e931ee0c5fc91d7b9bf24813b2a4918"
        },
        "date": 1796540295591,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "hard decode (255,163) 7 flips",
            "unit": "us/word",
            "value": 9.575,
            "extra": "100.3% of baseline (raw 15.60 vs 15.58 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips p99",
            "unit": "us/word",
            "value": 10.513,
            "extra": "110.1% of baseline mean (raw 17.14 vs 15.58 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips max",
            "unit": "us/word",
            "value": 11.273,
            "extra": "118.0% of baseline mean (raw 18.35 vs 15.58 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips",
            "unit": "us/word",
            "value": 595.817,
            "extra": "99.6% of baseline (raw 954.17 vs 958.09 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips p99",
            "unit": "us/word",
            "value": 625.626,
            "extra": "104.6% of baseline mean (raw 1001.02 vs 958.09 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips max",
            "unit": "us/word",
            "value": 639.15,
            "extra": "106.9% of baseline mean (raw 1023.13 vs 958.09 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB",
            "unit": "us/word",
            "value": 16.164,
            "extra": "100.0% of baseline (raw 24.62 vs 24.57 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB p99",
            "unit": "us/word",
            "value": 17.096,
            "extra": "105.8% of baseline mean (raw 26.04 vs 24.57 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB max",
            "unit": "us/word",
            "value": 17.805,
            "extra": "110.2% of baseline mean (raw 27.07 vs 24.57 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB",
            "unit": "us/word",
            "value": 10.145,
            "extra": "99.9% of baseline (raw 15.59 vs 15.58 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB p99",
            "unit": "us/word",
            "value": 52.486,
            "extra": "516.6% of baseline mean (raw 80.51 vs 15.58 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB max",
            "unit": "us/word",
            "value": 118.94,
            "extra": "1170.7% of baseline mean (raw 182.49 vs 15.58 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB",
            "unit": "us/word",
            "value": 32.176,
            "extra": "100.0% of baseline (raw 49.06 vs 49.09 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB p99",
            "unit": "us/word",
            "value": 135.831,
            "extra": "422.2% of baseline mean (raw 207.37 vs 49.09 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB max",
            "unit": "us/word",
            "value": 370.019,
            "extra": "1150.2% of baseline mean (raw 567.70 vs 49.09 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB",
            "unit": "us/word",
            "value": 194.144,
            "extra": "100.2% of baseline (raw 310.81 vs 310.23 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB p99",
            "unit": "us/word",
            "value": 989.249,
            "extra": "510.8% of baseline mean (raw 1583.71 vs 310.23 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB max",
            "unit": "us/word",
            "value": 1114.933,
            "extra": "575.7% of baseline mean (raw 1785.98 vs 310.23 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB",
            "unit": "us/word",
            "value": 22.39,
            "extra": "101.0% of baseline (raw 37.96 vs 37.57 us/word); 8 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB p99",
            "unit": "us/word",
            "value": 230.402,
            "extra": "1039.7% of baseline mean (raw 390.64 vs 37.57 us/word); 8 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB max",
            "unit": "us/word",
            "value": 235.88,
            "extra": "1064.4% of baseline mean (raw 399.93 vs 37.57 us/word); 8 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "committer": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "distinct": true,
          "id": "af182cf30ce62f494085dd20bc277c5b8d83971d",
          "message": "Add Ag3LineCode and a field-inversion GLDPC interleaver\n\nMerges experiment/eg-lines and experiment/gldpc-geom.\n\n- Ag3LineCode (512, 223): nine Frobenius-orbit bundles of 8-point lines\n  on the 8x8x8 cube over GF(8), decoded by flooding normalized + offset\n  min-sum with per-edge damped messages and a correlation accept test.\n  WER 1e-4 at 2.45 dB, 0.90 dB from the normal approximation; 0 of 1M\n  pure-noise words accepted.\n- HypercubeGldpc: the Group-B interleaver is now closed form (GF(16) /\n  GF(32) inversion plus an inversion step across subcubes) instead of a\n  seeded XorShift64 shuffle. WER and decode time are unchanged within\n  noise, but codewords differ from earlier releases.\n- examples/wer.rs: ag3 / ag3-noise modes, undetected-error counts and\n  WER_THREADS for single-thread timing.",
          "timestamp": "2026-11-29T00:18:14-08:00",
          "tree_id": "9203385cec6dcdbd9706386218931509e1236c6f",
          "url": "https://github.com/btue113/ECC-HyperCube/commit/af182cf30ce62f494085dd20bc277c5b8d83971d"
        },
        "date": 1796540443666,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "hard decode (255,163) 7 flips",
            "unit": "us/word",
            "value": 9.217,
            "extra": "96.5% of baseline (raw 15.01 vs 15.59 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips p99",
            "unit": "us/word",
            "value": 10.124,
            "extra": "106.0% of baseline mean (raw 16.50 vs 15.59 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips max",
            "unit": "us/word",
            "value": 10.793,
            "extra": "113.0% of baseline mean (raw 17.59 vs 15.59 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips",
            "unit": "us/word",
            "value": 596.653,
            "extra": "99.8% of baseline (raw 952.98 vs 954.86 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips p99",
            "unit": "us/word",
            "value": 623.816,
            "extra": "104.3% of baseline mean (raw 996.66 vs 954.86 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips max",
            "unit": "us/word",
            "value": 638.448,
            "extra": "106.8% of baseline mean (raw 1019.76 vs 954.86 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB",
            "unit": "us/word",
            "value": 15.997,
            "extra": "99.0% of baseline (raw 24.35 vs 24.61 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB p99",
            "unit": "us/word",
            "value": 16.945,
            "extra": "104.9% of baseline mean (raw 25.78 vs 24.61 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB max",
            "unit": "us/word",
            "value": 17.58,
            "extra": "108.8% of baseline mean (raw 26.78 vs 24.61 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB",
            "unit": "us/word",
            "value": 10.203,
            "extra": "100.4% of baseline (raw 15.66 vs 15.59 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB p99",
            "unit": "us/word",
            "value": 52.748,
            "extra": "519.2% of baseline mean (raw 80.90 vs 15.59 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB max",
            "unit": "us/word",
            "value": 118.118,
            "extra": "1162.6% of baseline mean (raw 181.13 vs 15.59 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB",
            "unit": "us/word",
            "value": 32.163,
            "extra": "100.0% of baseline (raw 49.15 vs 49.16 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB p99",
            "unit": "us/word",
            "value": 135.572,
            "extra": "421.4% of baseline mean (raw 207.70 vs 49.16 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB max",
            "unit": "us/word",
            "value": 368.307,
            "extra": "1144.9% of baseline mean (raw 564.25 vs 49.16 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB",
            "unit": "us/word",
            "value": 193.283,
            "extra": "99.8% of baseline (raw 309.83 vs 310.59 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB p99",
            "unit": "us/word",
            "value": 983.412,
            "extra": "507.8% of baseline mean (raw 1576.09 vs 310.59 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB max",
            "unit": "us/word",
            "value": 1109.447,
            "extra": "572.8% of baseline mean (raw 1778.08 vs 310.59 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB",
            "unit": "us/word",
            "value": 21.283,
            "extra": "96.0% of baseline (raw 35.56 vs 37.03 us/word); 6 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB p99",
            "unit": "us/word",
            "value": 223.245,
            "extra": "1007.4% of baseline mean (raw 374.68 vs 37.03 us/word); 6 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB max",
            "unit": "us/word",
            "value": 233.262,
            "extra": "1052.6% of baseline mean (raw 390.03 vs 37.03 us/word); 6 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "committer": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "distinct": true,
          "id": "b12b2710298db4f2c2018945994b1daf32bc11f3",
          "message": "Chart README results with Plotly and add finite-length limits\n\n- scripts/charts.py builds all four README charts from docs/wer/*.csv as\n  interactive pages (served from gh-pages under /wer/) and static SVG\n  previews. Every WER panel draws the normal-approximation limit for its\n  (n, k): BPSK/AWGN for soft decoding, BSC for EgCyclic.\n- scripts/wer_curves.py and scripts/eg_curves.py keep measurement only;\n  wer_curves.py measures Ag3 (512, 223) in the n = 512 panel and no\n  longer measures past a series' stopping point when resuming.\n- scripts/normal_approx.py: Eb/N0 needed at a target WER for (n, k).\n- examples/eg_cyclic_bench.rs: single-thread latency mode.\n- docs/wer: GLDPC re-measured with the new interleaver, Ag3 points,\n  single-thread latency data, regenerated charts.\n- README: charts link to their interactive pages; hard-decision section\n  before soft; latency charts; gap-to-bound column; GLDPC interleaver\n  description updated.",
          "timestamp": "2026-11-29T00:18:14-08:00",
          "tree_id": "707d086f563311147643d6ec04c068728d946bcd",
          "url": "https://github.com/btue113/ECC-HyperCube/commit/b12b2710298db4f2c2018945994b1daf32bc11f3"
        },
        "date": 1796540591964,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "hard decode (255,163) 7 flips",
            "unit": "us/word",
            "value": 9.211,
            "extra": "96.5% of baseline (raw 15.03 vs 15.56 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips p99",
            "unit": "us/word",
            "value": 10.138,
            "extra": "106.2% of baseline mean (raw 16.52 vs 15.56 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips max",
            "unit": "us/word",
            "value": 10.834,
            "extra": "113.4% of baseline mean (raw 17.65 vs 15.56 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips",
            "unit": "us/word",
            "value": 596.513,
            "extra": "99.7% of baseline (raw 952.92 vs 957.01 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips p99",
            "unit": "us/word",
            "value": 623.424,
            "extra": "104.2% of baseline mean (raw 997.68 vs 957.01 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips max",
            "unit": "us/word",
            "value": 637.336,
            "extra": "106.6% of baseline mean (raw 1019.98 vs 957.01 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB",
            "unit": "us/word",
            "value": 16.05,
            "extra": "99.3% of baseline (raw 24.42 vs 24.54 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB p99",
            "unit": "us/word",
            "value": 16.964,
            "extra": "105.0% of baseline mean (raw 25.82 vs 24.54 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB max",
            "unit": "us/word",
            "value": 17.6,
            "extra": "108.9% of baseline mean (raw 26.69 vs 24.54 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB",
            "unit": "us/word",
            "value": 10.196,
            "extra": "100.4% of baseline (raw 15.65 vs 15.60 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB p99",
            "unit": "us/word",
            "value": 52.546,
            "extra": "517.2% of baseline mean (raw 80.74 vs 15.60 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB max",
            "unit": "us/word",
            "value": 119.021,
            "extra": "1171.5% of baseline mean (raw 182.56 vs 15.60 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB",
            "unit": "us/word",
            "value": 32.228,
            "extra": "100.2% of baseline (raw 49.09 vs 49.02 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB p99",
            "unit": "us/word",
            "value": 135.748,
            "extra": "422.0% of baseline mean (raw 207.45 vs 49.02 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB max",
            "unit": "us/word",
            "value": 370.002,
            "extra": "1150.1% of baseline mean (raw 562.39 vs 49.02 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB",
            "unit": "us/word",
            "value": 192.96,
            "extra": "99.6% of baseline (raw 309.41 vs 310.69 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB p99",
            "unit": "us/word",
            "value": 979.264,
            "extra": "505.6% of baseline mean (raw 1573.09 vs 310.69 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB max",
            "unit": "us/word",
            "value": 1107.324,
            "extra": "571.7% of baseline mean (raw 1773.89 vs 310.69 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB",
            "unit": "us/word",
            "value": 21.132,
            "extra": "95.4% of baseline (raw 36.16 vs 37.87 us/word); 6 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB p99",
            "unit": "us/word",
            "value": 223.423,
            "extra": "1008.2% of baseline mean (raw 381.82 vs 37.87 us/word); 6 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB max",
            "unit": "us/word",
            "value": 231.733,
            "extra": "1045.7% of baseline mean (raw 397.35 vs 37.87 us/word); 6 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "committer": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "distinct": true,
          "id": "9ef847475bb18e8b747e76748e4d24d7fb23b536",
          "message": "Benchmark EgCyclic and Ag3 against standard tools; document Ag3 in README\n\n- BCH timing now uses the Linux kernel's lib/bch.c (scripts/linux_bch/run.sh downloads,\n  builds and deletes it; only the MIT/Apache harness and shims are in the repo), wired in as\n  `eg_curves.py linux-bch-latency`. EgCyclic is 1.1-2.6x faster on noisy blocks; the kernel\n  decoder wins on error-free blocks and at n = 4095 above 1.25% flips. The README previously\n  compared against a slower in-file BCH and overstated the lead (1.25-6.9x).\n- AFF3CT v3.0.2 reference on the same EG parity-check matrices (scripts/eg_alist.py,\n  scripts/aff3ct_eg.sh, docs/wer/aff3ct_eg.csv): its SPA is 1.0-1.7x lower WER at n = 255;\n  at n = 1023 and 4095 EgCyclic has the lower WER below about 1e-2 (SPA is slightly lower at\n  the highest flip rates) and is 40-700x faster.\n- Very low WER by error weight (Xiao & Banihashemi 2007): examples/eg_weight.rs,\n  scripts/eg_lowwer.py, docs/wer/eg_weight.csv. Lower-rate BCH overtakes EgCyclic below\n  WER ~7e-7 at n = 255. At n = 1023, on 95% bounds, EgCyclic stays ahead of the lower-rate\n  BCH (t = 25) down to ~1e-13 and of the higher-rate BCH (t = 24) down to ~3e-15.\n- README: Ag3LineCode in the intro, stage table, decoder guide, results (with an AFF3CT\n  normalized min-sum cross-check: 10^-4 at ~2.49 dB vs. our 2.45 dB), library example, prior\n  art and tests; GLDPC interleaver provenance note; blog Part 3.\n- GLDPC (512, 257) rows in wer.csv / latency.csv now record k = 257 (they said 256); charts\n  draw one limit curve for codes whose k differs by 2 or less. linux_bch/run.sh picks\n  -mcpu=native on ARM and -march=native elsewhere.",
          "timestamp": "2026-11-29T15:45:21-08:00",
          "tree_id": "94c9796376db8ed8a271300c4773b057d5e716ea",
          "url": "https://github.com/btue113/ECC-HyperCube/commit/9ef847475bb18e8b747e76748e4d24d7fb23b536"
        },
        "date": 1796540740640,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "hard decode (255,163) 7 flips",
            "unit": "us/word",
            "value": 9.204,
            "extra": "96.4% of baseline (raw 15.02 vs 15.60 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips p99",
            "unit": "us/word",
            "value": 10.118,
            "extra": "106.0% of baseline mean (raw 16.52 vs 15.60 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips max",
            "unit": "us/word",
            "value": 10.83,
            "extra": "113.4% of baseline mean (raw 17.75 vs 15.60 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips",
            "unit": "us/word",
            "value": 596.766,
            "extra": "99.8% of baseline (raw 955.61 vs 955.75 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips p99",
            "unit": "us/word",
            "value": 625.497,
            "extra": "104.6% of baseline mean (raw 999.06 vs 955.75 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips max",
            "unit": "us/word",
            "value": 639.347,
            "extra": "106.9% of baseline mean (raw 1021.89 vs 955.75 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB",
            "unit": "us/word",
            "value": 16.001,
            "extra": "99.0% of baseline (raw 24.38 vs 24.58 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB p99",
            "unit": "us/word",
            "value": 16.946,
            "extra": "104.9% of baseline mean (raw 25.75 vs 24.58 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB max",
            "unit": "us/word",
            "value": 17.543,
            "extra": "108.6% of baseline mean (raw 26.67 vs 24.58 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB",
            "unit": "us/word",
            "value": 10.211,
            "extra": "100.5% of baseline (raw 15.66 vs 15.58 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB p99",
            "unit": "us/word",
            "value": 52.511,
            "extra": "516.8% of baseline mean (raw 80.64 vs 15.58 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB max",
            "unit": "us/word",
            "value": 119.243,
            "extra": "1173.7% of baseline mean (raw 182.82 vs 15.58 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB",
            "unit": "us/word",
            "value": 32.272,
            "extra": "100.3% of baseline (raw 49.15 vs 49.03 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB p99",
            "unit": "us/word",
            "value": 136.066,
            "extra": "423.0% of baseline mean (raw 206.82 vs 49.03 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB max",
            "unit": "us/word",
            "value": 370.314,
            "extra": "1151.1% of baseline mean (raw 563.55 vs 49.03 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB",
            "unit": "us/word",
            "value": 192.702,
            "extra": "99.5% of baseline (raw 309.21 vs 310.78 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB p99",
            "unit": "us/word",
            "value": 977.872,
            "extra": "504.9% of baseline mean (raw 1569.50 vs 310.78 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB max",
            "unit": "us/word",
            "value": 1109.496,
            "extra": "572.8% of baseline mean (raw 1778.09 vs 310.78 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB",
            "unit": "us/word",
            "value": 20.912,
            "extra": "94.4% of baseline (raw 35.55 vs 38.12 us/word); 6 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB p99",
            "unit": "us/word",
            "value": 220.246,
            "extra": "993.9% of baseline mean (raw 373.87 vs 38.12 us/word); 6 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB max",
            "unit": "us/word",
            "value": 228.867,
            "extra": "1032.8% of baseline mean (raw 388.41 vs 38.12 us/word); 6 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "committer": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "distinct": true,
          "id": "8155e13eed0277a8d9180bc5aa6fc3af492b1bac",
          "message": "Document the testing and benchmarking process and external tool licences\n\nCONTRIBUTING.md gains a Testing and benchmarking section: the correctness suite, which\nscript produces each README number and where its CSV lives, the measurement rules (error\ncounts, single-thread decode time, AFF3CT decode_siho timing, warm-up, same-session\ncomparisons, standard tools over custom baselines), and a licence table for AFF3CT (MIT),\nthe Linux kernel's lib/bch.c (GPL-2.0-only, fetched at run time into a temp dir and\ndeleted, never committed) and the optional plotly/kaleido chart tools. The README's\nReproduce section links to it.",
          "timestamp": "2026-11-29T15:49:41-08:00",
          "tree_id": "5e175ccc5ca851f4963b8485d6ab91e40a13ba93",
          "url": "https://github.com/btue113/ECC-HyperCube/commit/8155e13eed0277a8d9180bc5aa6fc3af492b1bac"
        },
        "date": 1796540889117,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "hard decode (255,163) 7 flips",
            "unit": "us/word",
            "value": 9.175,
            "extra": "96.1% of baseline (raw 15.01 vs 15.62 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips p99",
            "unit": "us/word",
            "value": 10.104,
            "extra": "105.8% of baseline mean (raw 16.52 vs 15.62 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips max",
            "unit": "us/word",
            "value": 11.061,
            "extra": "115.8% of baseline mean (raw 18.00 vs 15.62 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips",
            "unit": "us/word",
            "value": 596.649,
            "extra": "99.8% of baseline (raw 953.17 vs 956.60 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips p99",
            "unit": "us/word",
            "value": 624.805,
            "extra": "104.5% of baseline mean (raw 999.46 vs 956.60 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips max",
            "unit": "us/word",
            "value": 637.204,
            "extra": "106.6% of baseline mean (raw 1019.30 vs 956.60 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB",
            "unit": "us/word",
            "value": 16.096,
            "extra": "99.6% of baseline (raw 24.45 vs 24.57 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB p99",
            "unit": "us/word",
            "value": 16.999,
            "extra": "105.2% of baseline mean (raw 25.84 vs 24.57 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB max",
            "unit": "us/word",
            "value": 17.588,
            "extra": "108.8% of baseline mean (raw 26.84 vs 24.57 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB",
            "unit": "us/word",
            "value": 10.21,
            "extra": "100.5% of baseline (raw 15.67 vs 15.58 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB p99",
            "unit": "us/word",
            "value": 52.601,
            "extra": "517.7% of baseline mean (raw 80.83 vs 15.58 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB max",
            "unit": "us/word",
            "value": 119.431,
            "extra": "1175.5% of baseline mean (raw 182.94 vs 15.58 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB",
            "unit": "us/word",
            "value": 32.28,
            "extra": "100.3% of baseline (raw 49.09 vs 48.91 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB p99",
            "unit": "us/word",
            "value": 135.857,
            "extra": "422.3% of baseline mean (raw 206.74 vs 48.91 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB max",
            "unit": "us/word",
            "value": 369.761,
            "extra": "1149.4% of baseline mean (raw 562.43 vs 48.91 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB",
            "unit": "us/word",
            "value": 193.226,
            "extra": "99.8% of baseline (raw 309.96 vs 310.69 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB p99",
            "unit": "us/word",
            "value": 979.845,
            "extra": "505.9% of baseline mean (raw 1571.80 vs 310.69 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB max",
            "unit": "us/word",
            "value": 1103.863,
            "extra": "569.9% of baseline mean (raw 1772.46 vs 310.69 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB",
            "unit": "us/word",
            "value": 21.256,
            "extra": "95.9% of baseline (raw 36.35 vs 37.98 us/word); 6 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB p99",
            "unit": "us/word",
            "value": 223.876,
            "extra": "1010.3% of baseline mean (raw 382.98 vs 37.98 us/word); 6 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB max",
            "unit": "us/word",
            "value": 233.403,
            "extra": "1053.3% of baseline mean (raw 399.98 vs 37.98 us/word); 6 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "committer": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "distinct": true,
          "id": "8527e500127a268fcb2f4c422971ba731fe60aa1",
          "message": "CONTRIBUTING: say which timings are 1-thread vs. 8-thread; spell out threads · K / Mbps",
          "timestamp": "2026-11-29T16:29:40-08:00",
          "tree_id": "045f38bfb5befe019255c386bcf8e5215ee827f0",
          "url": "https://github.com/btue113/ECC-HyperCube/commit/8527e500127a268fcb2f4c422971ba731fe60aa1"
        },
        "date": 1796541037623,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "hard decode (255,163) 7 flips",
            "unit": "us/word",
            "value": 9.195,
            "extra": "96.3% of baseline (raw 15.02 vs 15.58 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips p99",
            "unit": "us/word",
            "value": 10.115,
            "extra": "105.9% of baseline mean (raw 16.52 vs 15.58 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips max",
            "unit": "us/word",
            "value": 10.911,
            "extra": "114.3% of baseline mean (raw 17.79 vs 15.58 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips",
            "unit": "us/word",
            "value": 595.809,
            "extra": "99.6% of baseline (raw 952.59 vs 956.08 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips p99",
            "unit": "us/word",
            "value": 624.22,
            "extra": "104.4% of baseline mean (raw 997.84 vs 956.08 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips max",
            "unit": "us/word",
            "value": 636.162,
            "extra": "106.4% of baseline mean (raw 1018.14 vs 956.08 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB",
            "unit": "us/word",
            "value": 16.011,
            "extra": "99.1% of baseline (raw 24.36 vs 24.59 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB p99",
            "unit": "us/word",
            "value": 16.914,
            "extra": "104.7% of baseline mean (raw 25.77 vs 24.59 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB max",
            "unit": "us/word",
            "value": 17.562,
            "extra": "108.7% of baseline mean (raw 26.82 vs 24.59 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB",
            "unit": "us/word",
            "value": 10.22,
            "extra": "100.6% of baseline (raw 15.68 vs 15.59 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB p99",
            "unit": "us/word",
            "value": 52.475,
            "extra": "516.5% of baseline mean (raw 80.58 vs 15.59 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB max",
            "unit": "us/word",
            "value": 119.747,
            "extra": "1178.6% of baseline mean (raw 183.69 vs 15.59 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB",
            "unit": "us/word",
            "value": 32.215,
            "extra": "100.1% of baseline (raw 49.19 vs 49.09 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB p99",
            "unit": "us/word",
            "value": 136.422,
            "extra": "424.1% of baseline mean (raw 207.80 vs 49.09 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB max",
            "unit": "us/word",
            "value": 369.531,
            "extra": "1148.7% of baseline mean (raw 563.90 vs 49.09 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB",
            "unit": "us/word",
            "value": 192.478,
            "extra": "99.4% of baseline (raw 310.05 vs 311.16 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB p99",
            "unit": "us/word",
            "value": 982.398,
            "extra": "507.2% of baseline mean (raw 1578.28 vs 311.16 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB max",
            "unit": "us/word",
            "value": 1107.164,
            "extra": "571.6% of baseline mean (raw 1785.90 vs 311.16 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB",
            "unit": "us/word",
            "value": 21.23,
            "extra": "95.8% of baseline (raw 36.34 vs 38.12 us/word); 6 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB p99",
            "unit": "us/word",
            "value": 224.218,
            "extra": "1011.8% of baseline mean (raw 385.69 vs 38.12 us/word); 6 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB max",
            "unit": "us/word",
            "value": 232.349,
            "extra": "1048.5% of baseline mean (raw 399.68 vs 38.12 us/word); 6 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "committer": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "distinct": true,
          "id": "487167f21689de71f611acea06c245da9be241ba",
          "message": "Slim the README to one section per code; move full results to docs/RESULTS.md\n\nREADME now opens with a three-row \"which code for which job\" table, then one short section\neach for EgCyclic, the RM ensemble and HypercubeGldpc: where it fits in practice, one\nfocused chart linked to its interactive page, four headline numbers (including where it\nloses) and a code snippet. Everything else moves to docs/RESULTS.md: full tables, latency\ncharts, AFF3CT and Linux lib/bch.c comparisons, low-WER analysis, Ag3, the library tour,\ntests, reproduction, prior art and the CLI.\n\n- scripts/charts.py: soft charts take a panel/series subset; new rm_overview (n = 128/256)\n  and gldpc_overview (n = 512/1024/2048) charts; full soft charts gain an n = 2048 panel.\n- scripts/wer_curves.py: n = 2048 panel (GLDPC, SCL8, ASCL128); AFF3CT polar uses the\n  Gaussian-approximation construction above n = 1024. At WER 1e-4: GLDPC 2.08 dB,\n  SCL8 2.11 dB, ASCL128 2.02 dB.\n- CONTRIBUTING.md and aff3ct_eg.sh point to the results page for reproduction.",
          "timestamp": "2026-11-29T17:12:17-08:00",
          "tree_id": "9e04d8a92fa14011e9fd45e68ef934566a9d5b1b",
          "url": "https://github.com/btue113/ECC-HyperCube/commit/487167f21689de71f611acea06c245da9be241ba"
        },
        "date": 1796541186176,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "hard decode (255,163) 7 flips",
            "unit": "us/word",
            "value": 9.221,
            "extra": "96.6% of baseline (raw 15.06 vs 15.60 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips p99",
            "unit": "us/word",
            "value": 10.103,
            "extra": "105.8% of baseline mean (raw 16.52 vs 15.60 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips max",
            "unit": "us/word",
            "value": 10.849,
            "extra": "113.6% of baseline mean (raw 17.72 vs 15.60 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips",
            "unit": "us/word",
            "value": 597.599,
            "extra": "99.9% of baseline (raw 953.97 vs 955.76 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips p99",
            "unit": "us/word",
            "value": 624.875,
            "extra": "104.5% of baseline mean (raw 998.89 vs 955.76 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips max",
            "unit": "us/word",
            "value": 639.134,
            "extra": "106.9% of baseline mean (raw 1019.97 vs 955.76 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB",
            "unit": "us/word",
            "value": 16.066,
            "extra": "99.4% of baseline (raw 24.36 vs 24.50 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB p99",
            "unit": "us/word",
            "value": 16.993,
            "extra": "105.2% of baseline mean (raw 25.79 vs 24.50 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB max",
            "unit": "us/word",
            "value": 17.679,
            "extra": "109.4% of baseline mean (raw 26.84 vs 24.50 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB",
            "unit": "us/word",
            "value": 10.226,
            "extra": "100.6% of baseline (raw 15.67 vs 15.58 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB p99",
            "unit": "us/word",
            "value": 52.547,
            "extra": "517.2% of baseline mean (raw 80.64 vs 15.58 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB max",
            "unit": "us/word",
            "value": 118.913,
            "extra": "1170.4% of baseline mean (raw 182.10 vs 15.58 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB",
            "unit": "us/word",
            "value": 32.346,
            "extra": "100.5% of baseline (raw 49.17 vs 48.96 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB p99",
            "unit": "us/word",
            "value": 135.895,
            "extra": "422.4% of baseline mean (raw 206.94 vs 48.96 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB max",
            "unit": "us/word",
            "value": 370.877,
            "extra": "1152.9% of baseline mean (raw 563.43 vs 48.96 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB",
            "unit": "us/word",
            "value": 192.728,
            "extra": "99.5% of baseline (raw 310.05 vs 311.12 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB p99",
            "unit": "us/word",
            "value": 981.038,
            "extra": "506.5% of baseline mean (raw 1575.36 vs 311.12 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB max",
            "unit": "us/word",
            "value": 1108.914,
            "extra": "572.5% of baseline mean (raw 1780.70 vs 311.12 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB",
            "unit": "us/word",
            "value": 20.894,
            "extra": "94.3% of baseline (raw 36.57 vs 38.44 us/word); 6 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB p99",
            "unit": "us/word",
            "value": 220.908,
            "extra": "996.9% of baseline mean (raw 385.00 vs 38.44 us/word); 6 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB max",
            "unit": "us/word",
            "value": 230.303,
            "extra": "1039.3% of baseline mean (raw 400.95 vs 38.44 us/word); 6 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "committer": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "distinct": true,
          "id": "845567b6719ff2902f6e9c028ea65a1d29f1a1e4",
          "message": "GLDPC README chart: add single-thread decode time under the error-rate row\n\nOn error rate alone GLDPC only ties SCL8 + CRC-11, so the chart now shows why one would\nswitch: a second row with decode time per word at the same points (GLDPC 2.4-4.4x faster\nthan SCL8). The README also states the noise false-accept estimate for a CRC-11 list decoder\n(about 8 x 2^-11) next to GLDPC's zero.",
          "timestamp": "2026-11-29T17:19:10-08:00",
          "tree_id": "14a1aa3a31b4f9468a7903fb76e63d0ca3e0ed6f",
          "url": "https://github.com/btue113/ECC-HyperCube/commit/845567b6719ff2902f6e9c028ea65a1d29f1a1e4"
        },
        "date": 1796541334388,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "hard decode (255,163) 7 flips",
            "unit": "us/word",
            "value": 9.193,
            "extra": "96.3% of baseline (raw 15.01 vs 15.59 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips p99",
            "unit": "us/word",
            "value": 10.131,
            "extra": "106.1% of baseline mean (raw 16.51 vs 15.59 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips max",
            "unit": "us/word",
            "value": 10.886,
            "extra": "114.0% of baseline mean (raw 17.77 vs 15.59 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips",
            "unit": "us/word",
            "value": 596.385,
            "extra": "99.7% of baseline (raw 953.21 vs 956.78 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips p99",
            "unit": "us/word",
            "value": 624.435,
            "extra": "104.4% of baseline mean (raw 998.07 vs 956.78 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips max",
            "unit": "us/word",
            "value": 637.674,
            "extra": "106.6% of baseline mean (raw 1019.20 vs 956.78 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB",
            "unit": "us/word",
            "value": 16.064,
            "extra": "99.4% of baseline (raw 24.54 vs 24.69 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB p99",
            "unit": "us/word",
            "value": 16.998,
            "extra": "105.2% of baseline mean (raw 25.96 vs 24.69 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB max",
            "unit": "us/word",
            "value": 17.633,
            "extra": "109.1% of baseline mean (raw 26.91 vs 24.69 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB",
            "unit": "us/word",
            "value": 10.221,
            "extra": "100.6% of baseline (raw 15.67 vs 15.60 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB p99",
            "unit": "us/word",
            "value": 52.669,
            "extra": "518.4% of baseline mean (raw 80.69 vs 15.60 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB max",
            "unit": "us/word",
            "value": 119.053,
            "extra": "1171.8% of baseline mean (raw 182.08 vs 15.60 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB",
            "unit": "us/word",
            "value": 32.216,
            "extra": "100.1% of baseline (raw 49.11 vs 49.05 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB p99",
            "unit": "us/word",
            "value": 136.022,
            "extra": "422.8% of baseline mean (raw 207.02 vs 49.05 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB max",
            "unit": "us/word",
            "value": 368.031,
            "extra": "1144.0% of baseline mean (raw 561.12 vs 49.05 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB",
            "unit": "us/word",
            "value": 192.579,
            "extra": "99.4% of baseline (raw 309.92 vs 311.26 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB p99",
            "unit": "us/word",
            "value": 980.389,
            "extra": "506.2% of baseline mean (raw 1574.97 vs 311.26 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB max",
            "unit": "us/word",
            "value": 1104.511,
            "extra": "570.3% of baseline mean (raw 1778.51 vs 311.26 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB",
            "unit": "us/word",
            "value": 21.341,
            "extra": "96.3% of baseline (raw 36.11 vs 37.04 us/word); 6 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB p99",
            "unit": "us/word",
            "value": 224.166,
            "extra": "1011.6% of baseline mean (raw 380.79 vs 37.04 us/word); 6 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB max",
            "unit": "us/word",
            "value": 234.461,
            "extra": "1058.0% of baseline mean (raw 396.71 vs 37.04 us/word); 6 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "committer": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "distinct": true,
          "id": "03100aa3ebdaf47896a83330eefa038c1d27d129",
          "message": "README charts: decode-time row under every error-rate chart\n\nscripts/charts.py gains a generic two_row() (error rate over single-thread decode time at the\nsame points) used by the three README charts: eg_overview (EgCyclic vs. equal-rate BCH, with\nLinux lib/bch.c timing), rm_overview (n = 128/256) and gldpc_overview (n = 512-2048). The\nREADME's speed bullets now quote the plotted single-thread numbers, and the RM section says\nplainly that adaptive ASCL128 decodes faster on average.",
          "timestamp": "2026-11-29T17:23:00-08:00",
          "tree_id": "53fed065c08ea44c22ca5cdd17fbb37f7b793dbd",
          "url": "https://github.com/btue113/ECC-HyperCube/commit/03100aa3ebdaf47896a83330eefa038c1d27d129"
        },
        "date": 1796541482922,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "hard decode (255,163) 7 flips",
            "unit": "us/word",
            "value": 9.186,
            "extra": "96.2% of baseline (raw 15.01 vs 15.61 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips p99",
            "unit": "us/word",
            "value": 10.102,
            "extra": "105.8% of baseline mean (raw 16.52 vs 15.61 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips max",
            "unit": "us/word",
            "value": 10.862,
            "extra": "113.7% of baseline mean (raw 17.75 vs 15.61 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips",
            "unit": "us/word",
            "value": 596.303,
            "extra": "99.7% of baseline (raw 952.24 vs 955.39 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips p99",
            "unit": "us/word",
            "value": 624.912,
            "extra": "104.5% of baseline mean (raw 997.78 vs 955.39 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips max",
            "unit": "us/word",
            "value": 638.342,
            "extra": "106.7% of baseline mean (raw 1019.83 vs 955.39 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB",
            "unit": "us/word",
            "value": 16.089,
            "extra": "99.6% of baseline (raw 24.45 vs 24.69 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB p99",
            "unit": "us/word",
            "value": 16.975,
            "extra": "105.0% of baseline mean (raw 25.84 vs 24.69 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB max",
            "unit": "us/word",
            "value": 17.526,
            "extra": "108.5% of baseline mean (raw 26.73 vs 24.69 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB",
            "unit": "us/word",
            "value": 10.221,
            "extra": "100.6% of baseline (raw 15.67 vs 15.60 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB p99",
            "unit": "us/word",
            "value": 52.699,
            "extra": "518.7% of baseline mean (raw 80.66 vs 15.60 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB max",
            "unit": "us/word",
            "value": 119.124,
            "extra": "1172.5% of baseline mean (raw 183.04 vs 15.60 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB",
            "unit": "us/word",
            "value": 32.267,
            "extra": "100.3% of baseline (raw 49.19 vs 49.02 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB p99",
            "unit": "us/word",
            "value": 135.644,
            "extra": "421.6% of baseline mean (raw 207.16 vs 49.02 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB max",
            "unit": "us/word",
            "value": 369.385,
            "extra": "1148.2% of baseline mean (raw 562.88 vs 49.02 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB",
            "unit": "us/word",
            "value": 192.865,
            "extra": "99.6% of baseline (raw 309.59 vs 310.90 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB p99",
            "unit": "us/word",
            "value": 983.599,
            "extra": "507.8% of baseline mean (raw 1576.88 vs 310.90 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB max",
            "unit": "us/word",
            "value": 1107.796,
            "extra": "572.0% of baseline mean (raw 1783.41 vs 310.90 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB",
            "unit": "us/word",
            "value": 21.146,
            "extra": "95.4% of baseline (raw 36.58 vs 37.77 us/word); 6 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB p99",
            "unit": "us/word",
            "value": 223.622,
            "extra": "1009.1% of baseline mean (raw 385.39 vs 37.77 us/word); 6 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB max",
            "unit": "us/word",
            "value": 233.064,
            "extra": "1051.7% of baseline mean (raw 401.67 vs 37.77 us/word); 6 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "committer": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "distinct": true,
          "id": "90630589fb952fbafd992f8ed5fd859f90d0f2a0",
          "message": "README: fix RM snippet to the 8×4 setting, give ASCL128's lead for both RM settings, note the n = 4095 crossover",
          "timestamp": "2026-11-29T17:36:58-08:00",
          "tree_id": "ed177a175d1fe06a72db87325b65ad9c1f8774a0",
          "url": "https://github.com/btue113/ECC-HyperCube/commit/90630589fb952fbafd992f8ed5fd859f90d0f2a0"
        },
        "date": 1796541631450,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "hard decode (255,163) 7 flips",
            "unit": "us/word",
            "value": 9.169,
            "extra": "96.0% of baseline (raw 15.02 vs 15.63 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips p99",
            "unit": "us/word",
            "value": 10.097,
            "extra": "105.7% of baseline mean (raw 16.53 vs 15.63 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips max",
            "unit": "us/word",
            "value": 10.786,
            "extra": "112.9% of baseline mean (raw 17.66 vs 15.63 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips",
            "unit": "us/word",
            "value": 596.169,
            "extra": "99.7% of baseline (raw 953.15 vs 955.51 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips p99",
            "unit": "us/word",
            "value": 624.559,
            "extra": "104.4% of baseline mean (raw 998.10 vs 955.51 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips max",
            "unit": "us/word",
            "value": 637.676,
            "extra": "106.6% of baseline mean (raw 1019.78 vs 955.51 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB",
            "unit": "us/word",
            "value": 16.1,
            "extra": "99.6% of baseline (raw 24.48 vs 24.61 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB p99",
            "unit": "us/word",
            "value": 16.961,
            "extra": "105.0% of baseline mean (raw 25.83 vs 24.61 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB max",
            "unit": "us/word",
            "value": 17.597,
            "extra": "108.9% of baseline mean (raw 26.91 vs 24.61 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB",
            "unit": "us/word",
            "value": 10.203,
            "extra": "100.4% of baseline (raw 15.66 vs 15.58 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB p99",
            "unit": "us/word",
            "value": 52.71,
            "extra": "518.8% of baseline mean (raw 80.90 vs 15.58 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB max",
            "unit": "us/word",
            "value": 119.189,
            "extra": "1173.1% of baseline mean (raw 182.78 vs 15.58 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB",
            "unit": "us/word",
            "value": 32.223,
            "extra": "100.2% of baseline (raw 49.13 vs 49.07 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB p99",
            "unit": "us/word",
            "value": 135.286,
            "extra": "420.5% of baseline mean (raw 206.40 vs 49.07 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB max",
            "unit": "us/word",
            "value": 370.426,
            "extra": "1151.5% of baseline mean (raw 564.62 vs 49.07 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB",
            "unit": "us/word",
            "value": 193.063,
            "extra": "99.7% of baseline (raw 309.51 vs 310.81 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB p99",
            "unit": "us/word",
            "value": 980.734,
            "extra": "506.4% of baseline mean (raw 1572.26 vs 310.81 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB max",
            "unit": "us/word",
            "value": 1109.907,
            "extra": "573.1% of baseline mean (raw 1782.33 vs 310.81 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB",
            "unit": "us/word",
            "value": 21.249,
            "extra": "95.9% of baseline (raw 35.79 vs 37.28 us/word); 6 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB p99",
            "unit": "us/word",
            "value": 223.272,
            "extra": "1007.5% of baseline mean (raw 378.92 vs 37.28 us/word); 6 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB max",
            "unit": "us/word",
            "value": 233.208,
            "extra": "1052.4% of baseline mean (raw 398.16 vs 37.28 us/word); 6 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "committer": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "distinct": true,
          "id": "084c3185c09491299e28f363b30c4c2d4888eb1f",
          "message": "EgCyclic: decode with erasures (v0.6.0)\n\ndecode_with_erasures / decode_with_erasures_packed take a mask of bits\nwhose values are unknown. Erased bits are filled by majority votes from\nlines that have them as their only unknown bit, round by round, then the\nfilled word goes through decode_packed. At n = 1023 this recovers 120\nrandom erasures every time (16 flips are guaranteed), and 64 erasures\nplus 8 flips. No heap allocation; existing APIs unchanged.",
          "timestamp": "2026-11-29T21:22:01-08:00",
          "tree_id": "42a47380f50c905e01d401a4454b4d7227f77a9d",
          "url": "https://github.com/btue113/ECC-HyperCube/commit/084c3185c09491299e28f363b30c4c2d4888eb1f"
        },
        "date": 1796541779786,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "hard decode (255,163) 7 flips",
            "unit": "us/word",
            "value": 9.205,
            "extra": "96.4% of baseline (raw 15.02 vs 15.57 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips p99",
            "unit": "us/word",
            "value": 10.127,
            "extra": "106.0% of baseline mean (raw 16.53 vs 15.57 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips max",
            "unit": "us/word",
            "value": 10.824,
            "extra": "113.3% of baseline mean (raw 17.67 vs 15.57 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips",
            "unit": "us/word",
            "value": 596.632,
            "extra": "99.8% of baseline (raw 953.04 vs 956.71 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips p99",
            "unit": "us/word",
            "value": 623.994,
            "extra": "104.3% of baseline mean (raw 997.26 vs 956.71 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips max",
            "unit": "us/word",
            "value": 637.415,
            "extra": "106.6% of baseline mean (raw 1018.56 vs 956.71 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB",
            "unit": "us/word",
            "value": 16.14,
            "extra": "99.9% of baseline (raw 24.46 vs 24.55 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB p99",
            "unit": "us/word",
            "value": 17.021,
            "extra": "105.3% of baseline mean (raw 25.75 vs 24.55 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB max",
            "unit": "us/word",
            "value": 17.617,
            "extra": "109.0% of baseline mean (raw 26.76 vs 24.55 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB",
            "unit": "us/word",
            "value": 10.202,
            "extra": "100.4% of baseline (raw 15.65 vs 15.59 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB p99",
            "unit": "us/word",
            "value": 52.692,
            "extra": "518.6% of baseline mean (raw 80.81 vs 15.59 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB max",
            "unit": "us/word",
            "value": 118.618,
            "extra": "1167.5% of baseline mean (raw 182.27 vs 15.59 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB",
            "unit": "us/word",
            "value": 32.249,
            "extra": "100.2% of baseline (raw 49.12 vs 49.08 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB p99",
            "unit": "us/word",
            "value": 135.335,
            "extra": "420.7% of baseline mean (raw 206.92 vs 49.08 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB max",
            "unit": "us/word",
            "value": 367.318,
            "extra": "1141.8% of baseline mean (raw 558.91 vs 49.08 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB",
            "unit": "us/word",
            "value": 192.744,
            "extra": "99.5% of baseline (raw 309.73 vs 310.38 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB p99",
            "unit": "us/word",
            "value": 982.694,
            "extra": "507.4% of baseline mean (raw 1575.29 vs 310.38 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB max",
            "unit": "us/word",
            "value": 1108.807,
            "extra": "572.5% of baseline mean (raw 1783.53 vs 310.38 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB",
            "unit": "us/word",
            "value": 21.286,
            "extra": "96.1% of baseline (raw 36.21 vs 37.76 us/word); 6 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB p99",
            "unit": "us/word",
            "value": 224.346,
            "extra": "1012.4% of baseline mean (raw 381.67 vs 37.76 us/word); 6 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB max",
            "unit": "us/word",
            "value": 232.394,
            "extra": "1048.7% of baseline mean (raw 395.38 vs 37.76 us/word); 6 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "committer": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "distinct": true,
          "id": "3a4a814acafae57aa9a86c239a7974de75c4f3b3",
          "message": "Revert \"EgCyclic: decode with erasures (v0.6.0)\"\n\nThis reverts commit 084c3185c09491299e28f363b30c4c2d4888eb1f.",
          "timestamp": "2026-11-29T22:08:51-08:00",
          "tree_id": "ed177a175d1fe06a72db87325b65ad9c1f8774a0",
          "url": "https://github.com/btue113/ECC-HyperCube/commit/3a4a814acafae57aa9a86c239a7974de75c4f3b3"
        },
        "date": 1796541928247,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "hard decode (255,163) 7 flips",
            "unit": "us/word",
            "value": 9.205,
            "extra": "96.4% of baseline (raw 15.01 vs 15.57 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips p99",
            "unit": "us/word",
            "value": 10.122,
            "extra": "106.0% of baseline mean (raw 16.52 vs 15.57 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips max",
            "unit": "us/word",
            "value": 10.835,
            "extra": "113.5% of baseline mean (raw 17.65 vs 15.57 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips",
            "unit": "us/word",
            "value": 596.337,
            "extra": "99.7% of baseline (raw 952.00 vs 954.89 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips p99",
            "unit": "us/word",
            "value": 623.486,
            "extra": "104.3% of baseline mean (raw 996.72 vs 954.89 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips max",
            "unit": "us/word",
            "value": 636.843,
            "extra": "106.5% of baseline mean (raw 1017.66 vs 954.89 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB",
            "unit": "us/word",
            "value": 16.122,
            "extra": "99.8% of baseline (raw 24.44 vs 24.48 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB p99",
            "unit": "us/word",
            "value": 17.007,
            "extra": "105.2% of baseline mean (raw 25.75 vs 24.48 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB max",
            "unit": "us/word",
            "value": 17.665,
            "extra": "109.3% of baseline mean (raw 26.89 vs 24.48 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB",
            "unit": "us/word",
            "value": 10.215,
            "extra": "100.5% of baseline (raw 15.66 vs 15.57 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB p99",
            "unit": "us/word",
            "value": 52.75,
            "extra": "519.2% of baseline mean (raw 80.83 vs 15.57 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB max",
            "unit": "us/word",
            "value": 119.713,
            "extra": "1178.3% of baseline mean (raw 183.46 vs 15.57 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB",
            "unit": "us/word",
            "value": 32.334,
            "extra": "100.5% of baseline (raw 49.16 vs 48.98 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB p99",
            "unit": "us/word",
            "value": 136.041,
            "extra": "422.9% of baseline mean (raw 206.79 vs 48.98 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB max",
            "unit": "us/word",
            "value": 368.115,
            "extra": "1144.3% of baseline mean (raw 559.43 vs 48.98 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB",
            "unit": "us/word",
            "value": 192.922,
            "extra": "99.6% of baseline (raw 309.50 vs 310.83 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB p99",
            "unit": "us/word",
            "value": 981.588,
            "extra": "506.8% of baseline mean (raw 1574.45 vs 310.83 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB max",
            "unit": "us/word",
            "value": 1109.7,
            "extra": "573.0% of baseline mean (raw 1780.62 vs 310.83 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB",
            "unit": "us/word",
            "value": 21.296,
            "extra": "96.1% of baseline (raw 35.85 vs 37.90 us/word); 6 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB p99",
            "unit": "us/word",
            "value": 224.435,
            "extra": "1012.8% of baseline mean (raw 377.45 vs 37.90 us/word); 6 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB max",
            "unit": "us/word",
            "value": 232.94,
            "extra": "1051.2% of baseline mean (raw 392.51 vs 37.90 us/word); 6 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "committer": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "distinct": true,
          "id": "621f05ba5c11993f86bb67b08477f3c3c938ed7a",
          "message": "List decoder: flat lane-major layout and exact fast nodes (same decisions, up to 2x faster)\n\nRewrite of the SCL list decoder's internals with no change to its output:\n- flat lane-major LLRs and partial sums, touching only live paths; on a fork\n  only still-live ancestor rows are copied\n- sign-mask partial sums, so g() is a branchless XOR-and-add and combine an XOR\n- exact fast nodes for Frozen, Repetition, FirstOrder (FWHT with pruning), SPC\n  and rate-1 (Dumer & Shabunov 2006), keeping exact top-L and pruned_min for\n  every L = 1..=256\n\nChecked bit-for-bit against 3a4a814 on 16 settings, RM(2,6) to RM(5,10),\nL = 1..256 and ensembles 4x8 to 8x32: identical messages, certificate flags\nand costs. 1.1-1.6x faster at n = 128-256, 2.1x at n = 512. Four new tests.",
          "timestamp": "2026-12-05T17:25:57-08:00",
          "tree_id": "a6f59500bf37ab70e1b4fe8d62686a18af9c9312",
          "url": "https://github.com/btue113/ECC-HyperCube/commit/621f05ba5c11993f86bb67b08477f3c3c938ed7a"
        },
        "date": 1796542059288,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "hard decode (255,163) 7 flips",
            "unit": "us/word",
            "value": 9.213,
            "extra": "96.5% of baseline (raw 15.03 vs 15.56 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips p99",
            "unit": "us/word",
            "value": 10.146,
            "extra": "106.2% of baseline mean (raw 16.53 vs 15.56 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips max",
            "unit": "us/word",
            "value": 10.924,
            "extra": "114.4% of baseline mean (raw 17.80 vs 15.56 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips",
            "unit": "us/word",
            "value": 598.281,
            "extra": "100.0% of baseline (raw 955.59 vs 955.16 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips p99",
            "unit": "us/word",
            "value": 626.458,
            "extra": "104.8% of baseline mean (raw 1000.13 vs 955.16 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips max",
            "unit": "us/word",
            "value": 641.23,
            "extra": "107.2% of baseline mean (raw 1023.60 vs 955.16 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB",
            "unit": "us/word",
            "value": 7.69,
            "extra": "47.6% of baseline (raw 11.66 vs 24.49 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB p99",
            "unit": "us/word",
            "value": 8.377,
            "extra": "51.8% of baseline mean (raw 12.70 vs 24.49 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB max",
            "unit": "us/word",
            "value": 8.796,
            "extra": "54.4% of baseline mean (raw 13.44 vs 24.49 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB",
            "unit": "us/word",
            "value": 5.945,
            "extra": "58.5% of baseline (raw 9.12 vs 15.59 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB p99",
            "unit": "us/word",
            "value": 27.169,
            "extra": "267.4% of baseline mean (raw 41.66 vs 15.59 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB max",
            "unit": "us/word",
            "value": 59.452,
            "extra": "585.2% of baseline mean (raw 91.22 vs 15.59 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB",
            "unit": "us/word",
            "value": 14.354,
            "extra": "44.6% of baseline (raw 21.89 vs 49.05 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB p99",
            "unit": "us/word",
            "value": 54.174,
            "extra": "168.4% of baseline mean (raw 82.46 vs 49.05 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB max",
            "unit": "us/word",
            "value": 142.364,
            "extra": "442.5% of baseline mean (raw 216.90 vs 49.05 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB",
            "unit": "us/word",
            "value": 96.049,
            "extra": "49.6% of baseline (raw 154.19 vs 310.83 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB p99",
            "unit": "us/word",
            "value": 523.544,
            "extra": "270.3% of baseline mean (raw 839.34 vs 310.83 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB max",
            "unit": "us/word",
            "value": 573.504,
            "extra": "296.1% of baseline mean (raw 920.39 vs 310.83 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB",
            "unit": "us/word",
            "value": 20.801,
            "extra": "93.9% of baseline (raw 35.96 vs 37.68 us/word); 6 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB p99",
            "unit": "us/word",
            "value": 219.059,
            "extra": "988.5% of baseline mean (raw 379.12 vs 37.68 us/word); 6 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB max",
            "unit": "us/word",
            "value": 230.091,
            "extra": "1038.3% of baseline mean (raw 394.71 vs 37.68 us/word); 6 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "committer": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "distinct": true,
          "id": "5e2ae8647fc9be6f7bd53abb2ffce043751b4174",
          "message": "EgCyclic: refresh single-block throughput (1.2-2.6x lib/bch.c); linux_bch/run.sh: time one custom code",
          "timestamp": "2026-12-05T17:34:16-08:00",
          "tree_id": "6b445e51c481a939ce647a637931c27a2f596542",
          "url": "https://github.com/btue113/ECC-HyperCube/commit/5e2ae8647fc9be6f7bd53abb2ffce043751b4174"
        },
        "date": 1796542190393,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "hard decode (255,163) 7 flips",
            "unit": "us/word",
            "value": 9.187,
            "extra": "96.2% of baseline (raw 14.99 vs 15.59 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips p99",
            "unit": "us/word",
            "value": 10.137,
            "extra": "106.1% of baseline mean (raw 16.55 vs 15.59 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips max",
            "unit": "us/word",
            "value": 11.034,
            "extra": "115.5% of baseline mean (raw 17.97 vs 15.59 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips",
            "unit": "us/word",
            "value": 597.104,
            "extra": "99.8% of baseline (raw 955.49 vs 956.72 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips p99",
            "unit": "us/word",
            "value": 626.994,
            "extra": "104.8% of baseline mean (raw 1003.30 vs 956.72 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips max",
            "unit": "us/word",
            "value": 642.173,
            "extra": "107.4% of baseline mean (raw 1024.62 vs 956.72 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB",
            "unit": "us/word",
            "value": 7.688,
            "extra": "47.6% of baseline (raw 11.66 vs 24.47 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB p99",
            "unit": "us/word",
            "value": 8.368,
            "extra": "51.8% of baseline mean (raw 12.71 vs 24.47 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB max",
            "unit": "us/word",
            "value": 8.832,
            "extra": "54.7% of baseline mean (raw 13.44 vs 24.47 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB",
            "unit": "us/word",
            "value": 5.945,
            "extra": "58.5% of baseline (raw 9.12 vs 15.58 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB p99",
            "unit": "us/word",
            "value": 27.143,
            "extra": "267.2% of baseline mean (raw 41.54 vs 15.58 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB max",
            "unit": "us/word",
            "value": 60.014,
            "extra": "590.7% of baseline mean (raw 91.85 vs 15.58 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB",
            "unit": "us/word",
            "value": 14.291,
            "extra": "44.4% of baseline (raw 21.83 vs 49.38 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB p99",
            "unit": "us/word",
            "value": 53.715,
            "extra": "167.0% of baseline mean (raw 82.36 vs 49.38 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB max",
            "unit": "us/word",
            "value": 141.452,
            "extra": "439.7% of baseline mean (raw 215.43 vs 49.38 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB",
            "unit": "us/word",
            "value": 96.154,
            "extra": "49.6% of baseline (raw 154.22 vs 310.84 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB p99",
            "unit": "us/word",
            "value": 524.177,
            "extra": "270.6% of baseline mean (raw 841.56 vs 310.84 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB max",
            "unit": "us/word",
            "value": 575.397,
            "extra": "297.1% of baseline mean (raw 921.41 vs 310.84 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB",
            "unit": "us/word",
            "value": 21.576,
            "extra": "97.4% of baseline (raw 36.04 vs 37.02 us/word); 6 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB p99",
            "unit": "us/word",
            "value": 227.484,
            "extra": "1026.6% of baseline mean (raw 380.02 vs 37.02 us/word); 6 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB max",
            "unit": "us/word",
            "value": 235.966,
            "extra": "1064.8% of baseline mean (raw 394.17 vs 37.02 us/word); 6 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "committer": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "distinct": true,
          "id": "31024abc355438759580791e4416912eced8f2ab",
          "message": "README: real-time behaviour section with tail-latency and worst-case chart\n\nMeasure each soft decoder the way a hardware or real-time receiver is sized:\nmean, p99, p99.9 and max decode time near WER 1e-4, the worst case on pure\nnoise (full iteration or copy budget), undetected errors, and noise blocks\nreported as valid. One block at a time on one thread.\n\n- examples/realtime.rs writes docs/wer/realtime.csv (RM ensemble 8x4 / 16x4,\n  HypercubeGldpc rate 1/2 at n = 512-2048, Ag3LineCode (512, 223)).\n- scripts/charts.py draws docs/wer/realtime.{svg,html} from it.\n- README gains a \"Real-time behaviour\" section: the chart, a table of the\n  standards (worst case, p99, fixed work per block, detection, noise\n  rejection, determinism), and notes on the iteration cap, an outer CRC on\n  the RM ensemble, and the ML certificate as a failure flag.",
          "timestamp": "2026-12-05T17:34:16-08:00",
          "tree_id": "789fea3dc6d5021c26dc06ce5fff82501e17046a",
          "url": "https://github.com/btue113/ECC-HyperCube/commit/31024abc355438759580791e4416912eced8f2ab"
        },
        "date": 1796542321571,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "hard decode (255,163) 7 flips",
            "unit": "us/word",
            "value": 9.166,
            "extra": "96.0% of baseline (raw 14.99 vs 15.62 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips p99",
            "unit": "us/word",
            "value": 10.1,
            "extra": "105.8% of baseline mean (raw 16.52 vs 15.62 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips max",
            "unit": "us/word",
            "value": 10.874,
            "extra": "113.9% of baseline mean (raw 17.77 vs 15.62 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips",
            "unit": "us/word",
            "value": 597.691,
            "extra": "99.9% of baseline (raw 955.38 vs 956.31 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips p99",
            "unit": "us/word",
            "value": 626.206,
            "extra": "104.7% of baseline mean (raw 1001.25 vs 956.31 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips max",
            "unit": "us/word",
            "value": 638.509,
            "extra": "106.8% of baseline mean (raw 1021.19 vs 956.31 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB",
            "unit": "us/word",
            "value": 7.66,
            "extra": "47.4% of baseline (raw 11.65 vs 24.61 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB p99",
            "unit": "us/word",
            "value": 8.366,
            "extra": "51.8% of baseline mean (raw 12.72 vs 24.61 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB max",
            "unit": "us/word",
            "value": 8.932,
            "extra": "55.3% of baseline mean (raw 13.61 vs 24.61 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB",
            "unit": "us/word",
            "value": 5.929,
            "extra": "58.4% of baseline (raw 9.10 vs 15.57 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB p99",
            "unit": "us/word",
            "value": 27.122,
            "extra": "266.9% of baseline mean (raw 41.57 vs 15.57 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB max",
            "unit": "us/word",
            "value": 59.593,
            "extra": "586.5% of baseline mean (raw 91.27 vs 15.57 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB",
            "unit": "us/word",
            "value": 14.289,
            "extra": "44.4% of baseline (raw 21.84 vs 49.08 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB p99",
            "unit": "us/word",
            "value": 54.11,
            "extra": "168.2% of baseline mean (raw 82.69 vs 49.08 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB max",
            "unit": "us/word",
            "value": 142.708,
            "extra": "443.6% of baseline mean (raw 218.56 vs 49.08 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB",
            "unit": "us/word",
            "value": 95.959,
            "extra": "49.5% of baseline (raw 154.16 vs 310.91 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB p99",
            "unit": "us/word",
            "value": 520.943,
            "extra": "269.0% of baseline mean (raw 836.57 vs 310.91 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB max",
            "unit": "us/word",
            "value": 572.971,
            "extra": "295.8% of baseline mean (raw 919.02 vs 310.91 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB",
            "unit": "us/word",
            "value": 21.068,
            "extra": "95.1% of baseline (raw 36.23 vs 38.32 us/word); 6 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB p99",
            "unit": "us/word",
            "value": 219.404,
            "extra": "990.1% of baseline mean (raw 381.16 vs 38.32 us/word); 6 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB max",
            "unit": "us/word",
            "value": 229.374,
            "extra": "1035.1% of baseline mean (raw 397.78 vs 38.32 us/word); 6 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "committer": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "distinct": true,
          "id": "1febd3d1dcd2646ffd3ae48144fa4de5553c0b11",
          "message": "Real-time chart: p99.9 instead of max, operating points nearer WER 1e-4\n\n- Plot and tabulate p99.9 rather than the maximum: maxima mostly measure OS\n  preemption and grow with the sample count, so 200k-block operating-point\n  maxima exceeded the 3k-block pure-noise \"worst case\". Maxima stay in the CSV.\n- Repeat each configuration over the same blocks (REALTIME_REPEATS, default 3;\n  the committed data uses 6) and keep the field-wise minimum of each statistic.\n- Move operating points closer to WER 1e-4: RM (256, 163) 3.6 dB, RM (512, 256)\n  2.7 dB, GLDPC 2.95 / 2.45 / 2.1 dB, Ag3 2.45 dB.\n- At least 1,000 samples per point, so p99.9 is not the maximum.\n- Don't encode a codeword for pure-noise trials; drop a no-op replace in\n  charts.py.",
          "timestamp": "2026-12-05T17:34:16-08:00",
          "tree_id": "2e36f78926e6ff2fbb067c20ab51096b74afd317",
          "url": "https://github.com/btue113/ECC-HyperCube/commit/1febd3d1dcd2646ffd3ae48144fa4de5553c0b11"
        },
        "date": 1796542452557,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "hard decode (255,163) 7 flips",
            "unit": "us/word",
            "value": 9.184,
            "extra": "96.2% of baseline (raw 14.99 vs 15.58 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips p99",
            "unit": "us/word",
            "value": 10.135,
            "extra": "106.1% of baseline mean (raw 16.54 vs 15.58 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips max",
            "unit": "us/word",
            "value": 10.825,
            "extra": "113.3% of baseline mean (raw 17.69 vs 15.58 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips",
            "unit": "us/word",
            "value": 598.456,
            "extra": "100.1% of baseline (raw 954.54 vs 954.14 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips p99",
            "unit": "us/word",
            "value": 627.009,
            "extra": "104.8% of baseline mean (raw 999.95 vs 954.14 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips max",
            "unit": "us/word",
            "value": 641.636,
            "extra": "107.3% of baseline mean (raw 1022.89 vs 954.14 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB",
            "unit": "us/word",
            "value": 7.71,
            "extra": "47.7% of baseline (raw 11.72 vs 24.56 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB p99",
            "unit": "us/word",
            "value": 8.379,
            "extra": "51.9% of baseline mean (raw 12.73 vs 24.56 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB max",
            "unit": "us/word",
            "value": 8.871,
            "extra": "54.9% of baseline mean (raw 13.48 vs 24.56 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB",
            "unit": "us/word",
            "value": 5.951,
            "extra": "58.6% of baseline (raw 9.11 vs 15.60 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB p99",
            "unit": "us/word",
            "value": 27.177,
            "extra": "267.5% of baseline mean (raw 41.63 vs 15.60 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB max",
            "unit": "us/word",
            "value": 59.408,
            "extra": "584.7% of baseline mean (raw 91.30 vs 15.60 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB",
            "unit": "us/word",
            "value": 14.349,
            "extra": "44.6% of baseline (raw 21.83 vs 49.01 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB p99",
            "unit": "us/word",
            "value": 53.895,
            "extra": "167.5% of baseline mean (raw 82.16 vs 49.01 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB max",
            "unit": "us/word",
            "value": 143.018,
            "extra": "444.6% of baseline mean (raw 217.22 vs 49.01 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB",
            "unit": "us/word",
            "value": 96.101,
            "extra": "49.6% of baseline (raw 153.98 vs 310.32 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB p99",
            "unit": "us/word",
            "value": 521.316,
            "extra": "269.2% of baseline mean (raw 835.37 vs 310.32 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB max",
            "unit": "us/word",
            "value": 575.637,
            "extra": "297.2% of baseline mean (raw 923.57 vs 310.32 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB",
            "unit": "us/word",
            "value": 21.016,
            "extra": "94.8% of baseline (raw 36.13 vs 37.71 us/word); 6 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB p99",
            "unit": "us/word",
            "value": 221.879,
            "extra": "1001.3% of baseline mean (raw 382.02 vs 37.71 us/word); 6 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB max",
            "unit": "us/word",
            "value": 231.622,
            "extra": "1045.2% of baseline mean (raw 395.81 vs 37.71 us/word); 6 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "committer": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "distinct": true,
          "id": "27bbe1e91f740c6fab58a953d6d68cbe2167fb9a",
          "message": "Real-time comparison: add 5G polar SCL8 and ASCL128 (AFF3CT), per-frame timed\n\n- scripts/aff3ct_realtime: a C++ harness against AFF3CT v3.0.2's static\n  library that times every decode_siho call of the fast SCL (L = 8) and fully\n  adaptive ASCL (L up to 128) decoders with CRC-11, 5G construction (GA at\n  n = 2048), near each decoder's own WER 1e-4 and on pure noise, and appends\n  rows to docs/wer/realtime.csv in the same format as examples/realtime.rs.\n- Chart: two full-width rows (operating point, pure noise) over all 17\n  decoder/size points, grouped by block size.\n- README: one row per decoder with mean, p99.9, worst case, wrong answers\n  passed as valid, and pure noise accepted. SCL8 has the shortest worst case\n  at every size; ASCL128 the fastest average but a 0.5-6.7 ms worst case,\n  about a third of its errors undetected and 6.5% of noise accepted; GLDPC\n  the only clean detection record.\n- Both the Rust and the polar rows were measured back to back, 6 repeats.",
          "timestamp": "2026-12-05T17:34:16-08:00",
          "tree_id": "63e742140c9739b2136f37f386dd798c1e74af05",
          "url": "https://github.com/btue113/ECC-HyperCube/commit/27bbe1e91f740c6fab58a953d6d68cbe2167fb9a"
        },
        "date": 1796542583797,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "hard decode (255,163) 7 flips",
            "unit": "us/word",
            "value": 9.189,
            "extra": "96.2% of baseline (raw 14.98 vs 15.60 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips p99",
            "unit": "us/word",
            "value": 10.121,
            "extra": "106.0% of baseline mean (raw 16.53 vs 15.60 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips max",
            "unit": "us/word",
            "value": 10.821,
            "extra": "113.3% of baseline mean (raw 17.68 vs 15.60 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips",
            "unit": "us/word",
            "value": 599.323,
            "extra": "100.2% of baseline (raw 957.00 vs 955.16 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips p99",
            "unit": "us/word",
            "value": 626.029,
            "extra": "104.7% of baseline mean (raw 1001.07 vs 955.16 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips max",
            "unit": "us/word",
            "value": 640.949,
            "extra": "107.2% of baseline mean (raw 1023.18 vs 955.16 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB",
            "unit": "us/word",
            "value": 7.685,
            "extra": "47.6% of baseline (raw 11.66 vs 24.52 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB p99",
            "unit": "us/word",
            "value": 8.374,
            "extra": "51.8% of baseline mean (raw 12.69 vs 24.52 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB max",
            "unit": "us/word",
            "value": 8.947,
            "extra": "55.4% of baseline mean (raw 13.62 vs 24.52 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB",
            "unit": "us/word",
            "value": 5.959,
            "extra": "58.7% of baseline (raw 9.13 vs 15.57 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB p99",
            "unit": "us/word",
            "value": 27.16,
            "extra": "267.3% of baseline mean (raw 41.62 vs 15.57 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB max",
            "unit": "us/word",
            "value": 59.491,
            "extra": "585.5% of baseline mean (raw 91.22 vs 15.57 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB",
            "unit": "us/word",
            "value": 14.342,
            "extra": "44.6% of baseline (raw 21.88 vs 48.97 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB p99",
            "unit": "us/word",
            "value": 54.045,
            "extra": "168.0% of baseline mean (raw 82.66 vs 48.97 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB max",
            "unit": "us/word",
            "value": 142.95,
            "extra": "444.4% of baseline mean (raw 217.58 vs 48.97 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB",
            "unit": "us/word",
            "value": 96.017,
            "extra": "49.6% of baseline (raw 154.25 vs 311.21 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB p99",
            "unit": "us/word",
            "value": 521.708,
            "extra": "269.4% of baseline mean (raw 836.12 vs 311.21 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB max",
            "unit": "us/word",
            "value": 576.422,
            "extra": "297.6% of baseline mean (raw 925.64 vs 311.21 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB",
            "unit": "us/word",
            "value": 21.069,
            "extra": "95.1% of baseline (raw 35.43 vs 37.09 us/word); 6 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB p99",
            "unit": "us/word",
            "value": 221.686,
            "extra": "1000.4% of baseline mean (raw 372.73 vs 37.09 us/word); 6 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB max",
            "unit": "us/word",
            "value": 230.837,
            "extra": "1041.7% of baseline mean (raw 387.88 vs 37.09 us/word); 6 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "committer": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "distinct": true,
          "id": "040151870f8f6d641db8b97806d5516fb86a82fc",
          "message": "README: state that all speeds are software, not hardware\n\nAdd a note under the README intro, a paragraph under the real-time table,\nand a line in the real-time chart: every time is software on one CPU core,\npolar included; published ASIC polar list decoders (L = 8) run a 1024-bit\nblock in roughly 0.15-0.5 us, about 100x the software SCL8 timed here; no\nhardware version of the ecc-hypercube decoders exists; error rates, detection\nand noise acceptance don't depend on the platform.",
          "timestamp": "2026-12-05T17:34:16-08:00",
          "tree_id": "3528fa926562fbc8a89fe2dd253b38c940dacf57",
          "url": "https://github.com/btue113/ECC-HyperCube/commit/040151870f8f6d641db8b97806d5516fb86a82fc"
        },
        "date": 1796542714932,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "hard decode (255,163) 7 flips",
            "unit": "us/word",
            "value": 9.184,
            "extra": "96.2% of baseline (raw 15.00 vs 15.59 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips p99",
            "unit": "us/word",
            "value": 10.112,
            "extra": "105.9% of baseline mean (raw 16.53 vs 15.59 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips max",
            "unit": "us/word",
            "value": 10.879,
            "extra": "113.9% of baseline mean (raw 17.74 vs 15.59 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips",
            "unit": "us/word",
            "value": 597.143,
            "extra": "99.9% of baseline (raw 954.21 vs 955.43 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips p99",
            "unit": "us/word",
            "value": 626.404,
            "extra": "104.7% of baseline mean (raw 1001.46 vs 955.43 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips max",
            "unit": "us/word",
            "value": 640.101,
            "extra": "107.0% of baseline mean (raw 1023.87 vs 955.43 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB",
            "unit": "us/word",
            "value": 7.705,
            "extra": "47.7% of baseline (raw 11.67 vs 24.48 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB p99",
            "unit": "us/word",
            "value": 8.412,
            "extra": "52.1% of baseline mean (raw 12.74 vs 24.48 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB max",
            "unit": "us/word",
            "value": 8.916,
            "extra": "55.2% of baseline mean (raw 13.50 vs 24.48 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB",
            "unit": "us/word",
            "value": 5.957,
            "extra": "58.6% of baseline (raw 9.13 vs 15.58 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB p99",
            "unit": "us/word",
            "value": 27.229,
            "extra": "268.0% of baseline mean (raw 41.69 vs 15.58 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB max",
            "unit": "us/word",
            "value": 59.791,
            "extra": "588.5% of baseline mean (raw 91.68 vs 15.58 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB",
            "unit": "us/word",
            "value": 14.369,
            "extra": "44.7% of baseline (raw 21.89 vs 49.00 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB p99",
            "unit": "us/word",
            "value": 54.097,
            "extra": "168.2% of baseline mean (raw 82.50 vs 49.00 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB max",
            "unit": "us/word",
            "value": 143.487,
            "extra": "446.0% of baseline mean (raw 218.49 vs 49.00 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB",
            "unit": "us/word",
            "value": 96.156,
            "extra": "49.6% of baseline (raw 154.26 vs 310.44 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB p99",
            "unit": "us/word",
            "value": 522.593,
            "extra": "269.8% of baseline mean (raw 837.64 vs 310.44 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB max",
            "unit": "us/word",
            "value": 576.233,
            "extra": "297.5% of baseline mean (raw 923.62 vs 310.44 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB",
            "unit": "us/word",
            "value": 21.043,
            "extra": "95.0% of baseline (raw 35.99 vs 37.74 us/word); 6 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB p99",
            "unit": "us/word",
            "value": 223.282,
            "extra": "1007.6% of baseline mean (raw 378.47 vs 37.74 us/word); 6 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB max",
            "unit": "us/word",
            "value": 231.283,
            "extra": "1043.7% of baseline mean (raw 393.71 vs 37.74 us/word); 6 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "committer": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "distinct": true,
          "id": "f044d52f1c283253c8d626992d51e5ac771a654a",
          "message": "Real-time: rerun the RM ensemble rows with the faster list decoder\n\nSame errors and decisions as before; mean, p99.9 and worst case about halve\n(worst case 36 / 67 / 2,293 µs at n = 128 / 256 / 512, was 65 / 155 / 4,653).\nOther decoders' rows unchanged: their code did not change.",
          "timestamp": "2026-12-05T17:34:16-08:00",
          "tree_id": "825f3cd2a4a0abf3a10c712d20d7240705d004b5",
          "url": "https://github.com/btue113/ECC-HyperCube/commit/f044d52f1c283253c8d626992d51e5ac771a654a"
        },
        "date": 1796542846045,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "hard decode (255,163) 7 flips",
            "unit": "us/word",
            "value": 9.203,
            "extra": "96.4% of baseline (raw 15.00 vs 15.59 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips p99",
            "unit": "us/word",
            "value": 10.141,
            "extra": "106.2% of baseline mean (raw 16.54 vs 15.59 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips max",
            "unit": "us/word",
            "value": 10.853,
            "extra": "113.6% of baseline mean (raw 17.70 vs 15.59 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips",
            "unit": "us/word",
            "value": 597.104,
            "extra": "99.8% of baseline (raw 954.73 vs 955.27 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips p99",
            "unit": "us/word",
            "value": 627.116,
            "extra": "104.9% of baseline mean (raw 1001.42 vs 955.27 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips max",
            "unit": "us/word",
            "value": 640.039,
            "extra": "107.0% of baseline mean (raw 1022.59 vs 955.27 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB",
            "unit": "us/word",
            "value": 7.699,
            "extra": "47.6% of baseline (raw 11.70 vs 24.51 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB p99",
            "unit": "us/word",
            "value": 8.382,
            "extra": "51.9% of baseline mean (raw 12.82 vs 24.51 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB max",
            "unit": "us/word",
            "value": 8.948,
            "extra": "55.4% of baseline mean (raw 13.67 vs 24.51 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB",
            "unit": "us/word",
            "value": 5.944,
            "extra": "58.5% of baseline (raw 9.13 vs 15.59 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB p99",
            "unit": "us/word",
            "value": 27.171,
            "extra": "267.4% of baseline mean (raw 41.75 vs 15.59 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB max",
            "unit": "us/word",
            "value": 59.974,
            "extra": "590.3% of baseline mean (raw 91.94 vs 15.59 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB",
            "unit": "us/word",
            "value": 14.355,
            "extra": "44.6% of baseline (raw 21.85 vs 48.92 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB p99",
            "unit": "us/word",
            "value": 54.274,
            "extra": "168.7% of baseline mean (raw 82.47 vs 48.92 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB max",
            "unit": "us/word",
            "value": 143.677,
            "extra": "446.6% of baseline mean (raw 218.47 vs 48.92 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB",
            "unit": "us/word",
            "value": 95.881,
            "extra": "49.5% of baseline (raw 154.18 vs 311.06 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB p99",
            "unit": "us/word",
            "value": 519.531,
            "extra": "268.2% of baseline mean (raw 835.93 vs 311.06 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB max",
            "unit": "us/word",
            "value": 574.134,
            "extra": "296.4% of baseline mean (raw 922.08 vs 311.06 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB",
            "unit": "us/word",
            "value": 20.549,
            "extra": "92.7% of baseline (raw 35.49 vs 38.41 us/word); 6 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB p99",
            "unit": "us/word",
            "value": 217.478,
            "extra": "981.4% of baseline mean (raw 374.21 vs 38.41 us/word); 6 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB max",
            "unit": "us/word",
            "value": 225.291,
            "extra": "1016.7% of baseline mean (raw 390.31 vs 38.41 us/word); 6 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "committer": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "distinct": true,
          "id": "96a6418033323d78dcad2dc9b69a5963c641ef81",
          "message": "Decode-time charts: per-word p99.9 next to the mean\n\nThe overview charts showed only the mean decode time, which hides the slow\nwords of every decoder that stops early. latency.csv is now measured one word\nat a time (examples/realtime.rs and scripts/aff3ct_realtime gain a point\nmode; wer_curves.py measure-latency drives them) with mean, p99 and p99.9,\nsmallest of 3 runs, and includes the faster RM list decoder.\n\nrm_overview and gldpc_overview gain a p99.9 row; RESULTS gets a p99.9 chart.\nREADME speed bullets now name the statistic: near WER 1e-4 the RM 8x4\nensemble is 2.6-4.3x faster than SCL8 on average but 1.3-2.2x slower at\np99.9; GLDPC is 2.7-6.1x faster on average and 1.3-2.6x at p99.9, and above\nWER 1e-3 its p99.9 is the full 50-iteration budget.",
          "timestamp": "2026-12-05T17:48:32-08:00",
          "tree_id": "3d5764db6671500e4868f79e8f5a33babf22d81a",
          "url": "https://github.com/btue113/ECC-HyperCube/commit/96a6418033323d78dcad2dc9b69a5963c641ef81"
        },
        "date": 1796542977171,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "hard decode (255,163) 7 flips",
            "unit": "us/word",
            "value": 9.177,
            "extra": "96.1% of baseline (raw 15.00 vs 15.62 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips p99",
            "unit": "us/word",
            "value": 10.11,
            "extra": "105.9% of baseline mean (raw 16.52 vs 15.62 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips max",
            "unit": "us/word",
            "value": 10.87,
            "extra": "113.8% of baseline mean (raw 17.70 vs 15.62 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips",
            "unit": "us/word",
            "value": 596.214,
            "extra": "99.7% of baseline (raw 955.65 vs 956.47 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips p99",
            "unit": "us/word",
            "value": 623.498,
            "extra": "104.3% of baseline mean (raw 996.81 vs 956.47 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips max",
            "unit": "us/word",
            "value": 636.604,
            "extra": "106.5% of baseline mean (raw 1018.20 vs 956.47 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB",
            "unit": "us/word",
            "value": 7.697,
            "extra": "47.6% of baseline (raw 11.66 vs 24.52 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB p99",
            "unit": "us/word",
            "value": 8.373,
            "extra": "51.8% of baseline mean (raw 12.70 vs 24.52 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB max",
            "unit": "us/word",
            "value": 8.927,
            "extra": "55.2% of baseline mean (raw 13.51 vs 24.52 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB",
            "unit": "us/word",
            "value": 5.947,
            "extra": "58.5% of baseline (raw 9.13 vs 15.60 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB p99",
            "unit": "us/word",
            "value": 27.094,
            "extra": "266.7% of baseline mean (raw 41.61 vs 15.60 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB max",
            "unit": "us/word",
            "value": 59.741,
            "extra": "588.0% of baseline mean (raw 91.60 vs 15.60 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB",
            "unit": "us/word",
            "value": 14.357,
            "extra": "44.6% of baseline (raw 21.88 vs 49.04 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB p99",
            "unit": "us/word",
            "value": 54.032,
            "extra": "168.0% of baseline mean (raw 82.59 vs 49.04 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB max",
            "unit": "us/word",
            "value": 142.334,
            "extra": "442.4% of baseline mean (raw 216.99 vs 49.04 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB",
            "unit": "us/word",
            "value": 96.038,
            "extra": "49.6% of baseline (raw 154.41 vs 310.84 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB p99",
            "unit": "us/word",
            "value": 521.204,
            "extra": "269.1% of baseline mean (raw 836.13 vs 310.84 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB max",
            "unit": "us/word",
            "value": 575.078,
            "extra": "296.9% of baseline mean (raw 924.58 vs 310.84 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB",
            "unit": "us/word",
            "value": 21.039,
            "extra": "94.9% of baseline (raw 35.97 vs 37.88 us/word); 6 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB p99",
            "unit": "us/word",
            "value": 221.072,
            "extra": "997.6% of baseline mean (raw 377.63 vs 37.88 us/word); 6 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB max",
            "unit": "us/word",
            "value": 230.705,
            "extra": "1041.1% of baseline mean (raw 394.40 vs 37.88 us/word); 6 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "committer": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "distinct": true,
          "id": "f846529dd1e56a3c2733589102a6012157455815",
          "message": "no_std + alloc support behind a default `std` feature (v0.6.0)\n\nThe library now builds without the standard library:\n- `#![no_std]` with `extern crate alloc`; `std` is a default feature, so\n  existing users see no change.\n- src/sync.rs: CubeCode's lazily built tables and shared list-decoder\n  scratch use OnceLock/Mutex with std and core::cell::OnceCell/RefCell\n  without it (the code is then not Sync; pass an RmScratch instead).\n- std paths moved to core/alloc; Error implements core::error::Error.\n- The `cubecode` binary requires `std`; the cross-thread test is std-only.\n- rust-version = 1.84, the first release with f32::abs in core (std builds\n  work back to 1.81).\n- CI: a no-std job builds for thumbv7em-none-eabihf and runs the library\n  tests without std, on 1.84 and stable.\n\nTests pass with and without std (35 / 34, the difference being the\ncross-thread test), on stable and on 1.84.",
          "timestamp": "2026-12-05T18:45:20-08:00",
          "tree_id": "01f5a6c55a176d1eaf110f3008d6533cc347f502",
          "url": "https://github.com/btue113/ECC-HyperCube/commit/f846529dd1e56a3c2733589102a6012157455815"
        },
        "date": 1796543108407,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "hard decode (255,163) 7 flips",
            "unit": "us/word",
            "value": 9.206,
            "extra": "96.4% of baseline (raw 15.02 vs 15.58 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips p99",
            "unit": "us/word",
            "value": 10.148,
            "extra": "106.3% of baseline mean (raw 16.54 vs 15.58 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips max",
            "unit": "us/word",
            "value": 11.188,
            "extra": "117.2% of baseline mean (raw 18.25 vs 15.58 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips",
            "unit": "us/word",
            "value": 597.073,
            "extra": "99.8% of baseline (raw 954.98 vs 954.88 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips p99",
            "unit": "us/word",
            "value": 626.304,
            "extra": "104.7% of baseline mean (raw 1001.30 vs 954.88 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips max",
            "unit": "us/word",
            "value": 641.327,
            "extra": "107.2% of baseline mean (raw 1024.24 vs 954.88 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB",
            "unit": "us/word",
            "value": 7.699,
            "extra": "47.6% of baseline (raw 11.68 vs 24.52 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB p99",
            "unit": "us/word",
            "value": 8.387,
            "extra": "51.9% of baseline mean (raw 12.74 vs 24.52 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB max",
            "unit": "us/word",
            "value": 8.938,
            "extra": "55.3% of baseline mean (raw 13.55 vs 24.52 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB",
            "unit": "us/word",
            "value": 5.962,
            "extra": "58.7% of baseline (raw 9.13 vs 15.57 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB p99",
            "unit": "us/word",
            "value": 27.18,
            "extra": "267.5% of baseline mean (raw 41.60 vs 15.57 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB max",
            "unit": "us/word",
            "value": 60.428,
            "extra": "594.8% of baseline mean (raw 92.62 vs 15.57 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB",
            "unit": "us/word",
            "value": 14.375,
            "extra": "44.7% of baseline (raw 21.87 vs 49.06 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB p99",
            "unit": "us/word",
            "value": 54.208,
            "extra": "168.5% of baseline mean (raw 82.72 vs 49.06 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB max",
            "unit": "us/word",
            "value": 145.159,
            "extra": "451.2% of baseline mean (raw 220.46 vs 49.06 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB",
            "unit": "us/word",
            "value": 95.855,
            "extra": "49.5% of baseline (raw 154.14 vs 311.41 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB p99",
            "unit": "us/word",
            "value": 520.85,
            "extra": "268.9% of baseline mean (raw 837.36 vs 311.41 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB max",
            "unit": "us/word",
            "value": 570.568,
            "extra": "294.6% of baseline mean (raw 917.16 vs 311.41 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB",
            "unit": "us/word",
            "value": 21.441,
            "extra": "96.8% of baseline (raw 36.26 vs 37.48 us/word); 6 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB p99",
            "unit": "us/word",
            "value": 226.656,
            "extra": "1022.8% of baseline mean (raw 383.35 vs 37.48 us/word); 6 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB max",
            "unit": "us/word",
            "value": 236.089,
            "extra": "1065.4% of baseline mean (raw 400.69 vs 37.48 us/word); 6 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "committer": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "distinct": true,
          "id": "a899c4ba9863ad78785082ebca46fb2f0227cf48",
          "message": "no_std: correct the Sync note, gate the CLI test on std, test everything without std\n\nWithout std, CubeCode/ReedMuller are not Sync whichever method is called\n(the core::cell fields are on the struct), so the docs now say to give each\nthread or interrupt handler its own code, and that HypercubeGldpc,\nAg3LineCode and EgCyclic stay Send + Sync. A compile-time test checks this\nwith and without std (RmScratch: Send).\n\ntests/cli.rs runs the cubecode binary, so it now requires std; the no-std CI\njob runs the full cargo test (unit, integration and doc tests).",
          "timestamp": "2026-12-05T18:56:25-08:00",
          "tree_id": "5738c1f37125e3765463bf190a5843f39a5f0f00",
          "url": "https://github.com/btue113/ECC-HyperCube/commit/a899c4ba9863ad78785082ebca46fb2f0227cf48"
        },
        "date": 1796543239646,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "hard decode (255,163) 7 flips",
            "unit": "us/word",
            "value": 9.197,
            "extra": "96.3% of baseline (raw 15.00 vs 15.60 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips p99",
            "unit": "us/word",
            "value": 10.143,
            "extra": "106.2% of baseline mean (raw 16.55 vs 15.60 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips max",
            "unit": "us/word",
            "value": 10.84,
            "extra": "113.5% of baseline mean (raw 17.68 vs 15.60 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips",
            "unit": "us/word",
            "value": 596.549,
            "extra": "99.8% of baseline (raw 954.87 vs 956.66 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips p99",
            "unit": "us/word",
            "value": 625.493,
            "extra": "104.6% of baseline mean (raw 1000.76 vs 956.66 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips max",
            "unit": "us/word",
            "value": 639.938,
            "extra": "107.0% of baseline mean (raw 1022.88 vs 956.66 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB",
            "unit": "us/word",
            "value": 7.679,
            "extra": "47.5% of baseline (raw 11.66 vs 24.58 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB p99",
            "unit": "us/word",
            "value": 8.382,
            "extra": "51.9% of baseline mean (raw 12.75 vs 24.58 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB max",
            "unit": "us/word",
            "value": 8.914,
            "extra": "55.2% of baseline mean (raw 13.51 vs 24.58 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB",
            "unit": "us/word",
            "value": 5.935,
            "extra": "58.4% of baseline (raw 9.11 vs 15.59 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB p99",
            "unit": "us/word",
            "value": 27.108,
            "extra": "266.8% of baseline mean (raw 41.63 vs 15.59 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB max",
            "unit": "us/word",
            "value": 59.666,
            "extra": "587.3% of baseline mean (raw 91.55 vs 15.59 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB",
            "unit": "us/word",
            "value": 14.338,
            "extra": "44.6% of baseline (raw 21.87 vs 49.03 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB p99",
            "unit": "us/word",
            "value": 54.121,
            "extra": "168.2% of baseline mean (raw 82.47 vs 49.03 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB max",
            "unit": "us/word",
            "value": 142.786,
            "extra": "443.8% of baseline mean (raw 217.58 vs 49.03 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB",
            "unit": "us/word",
            "value": 96.122,
            "extra": "49.6% of baseline (raw 154.36 vs 310.77 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB p99",
            "unit": "us/word",
            "value": 521.311,
            "extra": "269.2% of baseline mean (raw 836.49 vs 310.77 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB max",
            "unit": "us/word",
            "value": 573.645,
            "extra": "296.2% of baseline mean (raw 920.49 vs 310.77 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB",
            "unit": "us/word",
            "value": 21.34,
            "extra": "96.3% of baseline (raw 35.88 vs 37.27 us/word); 6 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB p99",
            "unit": "us/word",
            "value": 224.271,
            "extra": "1012.1% of baseline mean (raw 380.10 vs 37.27 us/word); 6 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB max",
            "unit": "us/word",
            "value": 233.253,
            "extra": "1052.6% of baseline mean (raw 394.04 vs 37.27 us/word); 6 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "committer": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "distinct": true,
          "id": "481c3f1eb38939c7c273a68b9bcedeba380aae36",
          "message": "Perf chart: per-word p99 and max next to the mean\n\nperf_ci times every word on its own over 3 more passes, keeps each word's\nfastest time (which strips OS preemption and leaves the word's own cost), and\nreports '<name> p99' and '<name> max'. perf.py normalizes them by the\nbaseline's mean for the same workload in the same round, so they share the\nmean chart's reference us/word and runner speed still cancels. Mean entries\nkeep their names, so their history is unchanged.\n\nLocally (M3 Pro, 3 runs) p99 repeats within about 2% and max within about 7%.",
          "timestamp": "2026-12-05T20:34:37-08:00",
          "tree_id": "42e1026ad0c81c212a4612358403039587cca693",
          "url": "https://github.com/btue113/ECC-HyperCube/commit/481c3f1eb38939c7c273a68b9bcedeba380aae36"
        },
        "date": 1796543370943,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "hard decode (255,163) 7 flips",
            "unit": "us/word",
            "value": 9.208,
            "extra": "96.4% of baseline (raw 14.99 vs 15.58 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips p99",
            "unit": "us/word",
            "value": 10.178,
            "extra": "106.6% of baseline mean (raw 16.57 vs 15.58 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips max",
            "unit": "us/word",
            "value": 10.841,
            "extra": "113.5% of baseline mean (raw 17.68 vs 15.58 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips",
            "unit": "us/word",
            "value": 598.131,
            "extra": "100.0% of baseline (raw 955.46 vs 955.39 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips p99",
            "unit": "us/word",
            "value": 625.033,
            "extra": "104.5% of baseline mean (raw 1001.80 vs 955.39 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips max",
            "unit": "us/word",
            "value": 640.118,
            "extra": "107.0% of baseline mean (raw 1023.93 vs 955.39 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB",
            "unit": "us/word",
            "value": 7.701,
            "extra": "47.7% of baseline (raw 11.66 vs 24.51 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB p99",
            "unit": "us/word",
            "value": 8.362,
            "extra": "51.7% of baseline mean (raw 12.70 vs 24.51 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB max",
            "unit": "us/word",
            "value": 8.862,
            "extra": "54.8% of baseline mean (raw 13.53 vs 24.51 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB",
            "unit": "us/word",
            "value": 5.94,
            "extra": "58.5% of baseline (raw 9.12 vs 15.58 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB p99",
            "unit": "us/word",
            "value": 27.139,
            "extra": "267.1% of baseline mean (raw 41.61 vs 15.58 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB max",
            "unit": "us/word",
            "value": 59.865,
            "extra": "589.2% of baseline mean (raw 91.81 vs 15.58 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB",
            "unit": "us/word",
            "value": 14.382,
            "extra": "44.7% of baseline (raw 21.86 vs 48.90 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB p99",
            "unit": "us/word",
            "value": 54.445,
            "extra": "169.2% of baseline mean (raw 82.67 vs 48.90 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB max",
            "unit": "us/word",
            "value": 142.368,
            "extra": "442.6% of baseline mean (raw 216.53 vs 48.90 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB",
            "unit": "us/word",
            "value": 96.075,
            "extra": "49.6% of baseline (raw 154.10 vs 310.62 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB p99",
            "unit": "us/word",
            "value": 521.139,
            "extra": "269.1% of baseline mean (raw 835.67 vs 310.62 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB max",
            "unit": "us/word",
            "value": 571.83,
            "extra": "295.2% of baseline mean (raw 917.39 vs 310.62 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB",
            "unit": "us/word",
            "value": 20.852,
            "extra": "94.1% of baseline (raw 35.92 vs 37.93 us/word); 6 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB p99",
            "unit": "us/word",
            "value": 218.931,
            "extra": "988.0% of baseline mean (raw 377.97 vs 37.93 us/word); 6 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB max",
            "unit": "us/word",
            "value": 227.333,
            "extra": "1025.9% of baseline mean (raw 393.26 vs 37.93 us/word); 6 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "committer": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "distinct": true,
          "id": "75564e7347d5c6c130828c93cb5fd0c1930cbf51",
          "message": "README: half the length, essentials only\n\nEach code keeps its use, chart, key numbers with trade-offs, and an example;\nthe real-time table keeps the comparable columns. Moved to docs/RESULTS.md:\nthe full real-time table with work per block, the iteration-cap, outer-CRC\nand ML-certificate findings, the method notes and reproduce commands. The\nno_std details (thread safety, f64 on single-precision FPUs) live in the\ncrate docs. 2,584 -> about 1,350 words.",
          "timestamp": "2026-12-05T20:47:50-08:00",
          "tree_id": "59f7f98c5ed61bea89a39143bc1ec9cb31970a73",
          "url": "https://github.com/btue113/ECC-HyperCube/commit/75564e7347d5c6c130828c93cb5fd0c1930cbf51"
        },
        "date": 1796543502159,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "hard decode (255,163) 7 flips",
            "unit": "us/word",
            "value": 9.196,
            "extra": "96.3% of baseline (raw 14.99 vs 15.62 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips p99",
            "unit": "us/word",
            "value": 10.127,
            "extra": "106.0% of baseline mean (raw 16.54 vs 15.62 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips max",
            "unit": "us/word",
            "value": 10.858,
            "extra": "113.7% of baseline mean (raw 17.73 vs 15.62 us/word); 0 / 20000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips",
            "unit": "us/word",
            "value": 599.116,
            "extra": "100.2% of baseline (raw 956.10 vs 955.29 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips p99",
            "unit": "us/word",
            "value": 626.573,
            "extra": "104.8% of baseline mean (raw 1001.27 vs 955.29 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips max",
            "unit": "us/word",
            "value": 640.091,
            "extra": "107.0% of baseline mean (raw 1022.19 vs 955.29 us/word); 0 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB",
            "unit": "us/word",
            "value": 7.638,
            "extra": "47.3% of baseline (raw 11.66 vs 24.70 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB p99",
            "unit": "us/word",
            "value": 8.37,
            "extra": "51.8% of baseline mean (raw 12.75 vs 24.70 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB max",
            "unit": "us/word",
            "value": 8.814,
            "extra": "54.5% of baseline mean (raw 13.42 vs 24.70 us/word); 25 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB",
            "unit": "us/word",
            "value": 5.947,
            "extra": "58.5% of baseline (raw 9.13 vs 15.58 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB p99",
            "unit": "us/word",
            "value": 27.161,
            "extra": "267.3% of baseline mean (raw 41.64 vs 15.58 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB max",
            "unit": "us/word",
            "value": 59.686,
            "extra": "587.5% of baseline mean (raw 91.60 vs 15.58 us/word); 1 / 4000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB",
            "unit": "us/word",
            "value": 14.393,
            "extra": "44.7% of baseline (raw 21.95 vs 49.02 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB p99",
            "unit": "us/word",
            "value": 54.391,
            "extra": "169.1% of baseline mean (raw 83.10 vs 49.02 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB max",
            "unit": "us/word",
            "value": 145.51,
            "extra": "452.3% of baseline mean (raw 222.46 vs 49.02 us/word); 0 / 2000 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB",
            "unit": "us/word",
            "value": 96.172,
            "extra": "49.7% of baseline (raw 154.43 vs 310.93 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB p99",
            "unit": "us/word",
            "value": 523.955,
            "extra": "270.5% of baseline mean (raw 839.83 vs 310.93 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB max",
            "unit": "us/word",
            "value": 575.745,
            "extra": "297.3% of baseline mean (raw 924.29 vs 310.93 us/word); 1 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB",
            "unit": "us/word",
            "value": 21.319,
            "extra": "96.2% of baseline (raw 36.14 vs 37.50 us/word); 6 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB p99",
            "unit": "us/word",
            "value": 225.245,
            "extra": "1016.4% of baseline mean (raw 382.63 vs 37.50 us/word); 6 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB max",
            "unit": "us/word",
            "value": 233.954,
            "extra": "1055.7% of baseline mean (raw 396.11 vs 37.50 us/word); 6 / 500 word errors; INTEL(R) XEON(R) PLATINUM 8573C; rustc 1.99.0 (b940084d7 2026-09-28)"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "committer": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "distinct": true,
          "id": "c3ea2fd5d7f574d9b7e23d0d4fcf87097aacb390",
          "message": "Remove Ag3LineCode before 0.6.0\n\nIt had no clear win: ASCL128 matched its gap to the limit at 6x less mean time, GLDPC\ndecoded 4.6x faster with clean detection (Ag3 left 1.3-3% of failures undetected), and the\nconstruction exists only at n = 512. It was added after 0.5.1, so no released version\nexposes it.\n\nRemoves src/eg_lines.rs and its exports, the Ag3 modes of the examples and scripts, its rows\nin the data CSVs, and its traces in the charts. RESULTS keeps a short set-aside note with its\nkey numbers; the full code and data are at tag ag3-final.",
          "timestamp": "2026-12-05T23:50:56-08:00",
          "tree_id": "28327386acd4e328c47dd665022dc757eb0770ef",
          "url": "https://github.com/btue113/ECC-HyperCube/commit/c3ea2fd5d7f574d9b7e23d0d4fcf87097aacb390"
        },
        "date": 1796543835807,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "hard decode (255,163) 7 flips",
            "value": 9.46,
            "unit": "us/word",
            "extra": "99.1% of baseline (raw 12.46 vs 12.57 us/word); 0 / 20000 word errors; AMD EPYC 9V74 80-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips p99",
            "value": 10.401,
            "unit": "us/word",
            "extra": "108.9% of baseline mean (raw 13.70 vs 12.57 us/word); 0 / 20000 word errors; AMD EPYC 9V74 80-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips max",
            "value": 11.016,
            "unit": "us/word",
            "extra": "115.4% of baseline mean (raw 14.50 vs 12.57 us/word); 0 / 20000 word errors; AMD EPYC 9V74 80-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips",
            "value": 597.116,
            "unit": "us/word",
            "extra": "99.9% of baseline (raw 857.55 vs 858.36 us/word); 0 / 500 word errors; AMD EPYC 9V74 80-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips p99",
            "value": 626.823,
            "unit": "us/word",
            "extra": "104.8% of baseline mean (raw 899.35 vs 858.36 us/word); 0 / 500 word errors; AMD EPYC 9V74 80-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips max",
            "value": 640.663,
            "unit": "us/word",
            "extra": "107.1% of baseline mean (raw 918.93 vs 858.36 us/word); 0 / 500 word errors; AMD EPYC 9V74 80-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB",
            "value": 8.042,
            "unit": "us/word",
            "extra": "49.8% of baseline (raw 10.38 vs 20.88 us/word); 25 / 4000 word errors; AMD EPYC 9V74 80-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB p99",
            "value": 8.68,
            "unit": "us/word",
            "extra": "53.7% of baseline mean (raw 11.21 vs 20.88 us/word); 25 / 4000 word errors; AMD EPYC 9V74 80-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB max",
            "value": 9.217,
            "unit": "us/word",
            "extra": "57.0% of baseline mean (raw 11.85 vs 20.88 us/word); 25 / 4000 word errors; AMD EPYC 9V74 80-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB",
            "value": 6.118,
            "unit": "us/word",
            "extra": "60.2% of baseline (raw 7.93 vs 13.17 us/word); 1 / 4000 word errors; AMD EPYC 9V74 80-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB p99",
            "value": 28.247,
            "unit": "us/word",
            "extra": "278.0% of baseline mean (raw 36.71 vs 13.17 us/word); 1 / 4000 word errors; AMD EPYC 9V74 80-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB max",
            "value": 62.463,
            "unit": "us/word",
            "extra": "614.8% of baseline mean (raw 80.88 vs 13.17 us/word); 1 / 4000 word errors; AMD EPYC 9V74 80-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB",
            "value": 14.874,
            "unit": "us/word",
            "extra": "46.2% of baseline (raw 19.08 vs 41.24 us/word); 0 / 2000 word errors; AMD EPYC 9V74 80-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB p99",
            "value": 56.276,
            "unit": "us/word",
            "extra": "174.9% of baseline mean (raw 72.16 vs 41.24 us/word); 0 / 2000 word errors; AMD EPYC 9V74 80-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB max",
            "value": 149.047,
            "unit": "us/word",
            "extra": "463.3% of baseline mean (raw 191.63 vs 41.24 us/word); 0 / 2000 word errors; AMD EPYC 9V74 80-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB",
            "value": 100.576,
            "unit": "us/word",
            "extra": "51.9% of baseline (raw 132.36 vs 254.66 us/word); 1 / 500 word errors; AMD EPYC 9V74 80-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB p99",
            "value": 549.435,
            "unit": "us/word",
            "extra": "283.7% of baseline mean (raw 723.57 vs 254.66 us/word); 1 / 500 word errors; AMD EPYC 9V74 80-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB max",
            "value": 602.12,
            "unit": "us/word",
            "extra": "310.9% of baseline mean (raw 795.07 vs 254.66 us/word); 1 / 500 word errors; AMD EPYC 9V74 80-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB",
            "value": 21.264,
            "unit": "us/word",
            "extra": "96.0% of baseline (raw 31.18 vs 32.52 us/word); 6 / 500 word errors; AMD EPYC 9V74 80-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB p99",
            "value": 227.298,
            "unit": "us/word",
            "extra": "1025.7% of baseline mean (raw 335.62 vs 32.52 us/word); 6 / 500 word errors; AMD EPYC 9V74 80-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB max",
            "value": 239.93,
            "unit": "us/word",
            "extra": "1082.7% of baseline mean (raw 347.73 vs 32.52 us/word); 6 / 500 word errors; AMD EPYC 9V74 80-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "committer": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "distinct": true,
          "id": "0aa6c3afc4046a5799a89e26bac914f3d3b2a3f4",
          "message": "Merge branch 'fix/no-std-examples'",
          "timestamp": "2026-12-06T00:41:00-08:00",
          "tree_id": "91b1d6f3d9cc59d8e54cd41075dd37fe3ea95bf6",
          "url": "https://github.com/btue113/ECC-HyperCube/commit/0aa6c3afc4046a5799a89e26bac914f3d3b2a3f4"
        },
        "date": 1796546611185,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "hard decode (255,163) 7 flips",
            "value": 9.44,
            "unit": "us/word",
            "extra": "98.8% of baseline (raw 9.67 vs 9.84 us/word); 0 / 20000 word errors; AMD EPYC 9V45 96-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips p99",
            "value": 10.411,
            "unit": "us/word",
            "extra": "109.0% of baseline mean (raw 10.73 vs 9.84 us/word); 0 / 20000 word errors; AMD EPYC 9V45 96-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips max",
            "value": 11.219,
            "unit": "us/word",
            "extra": "117.5% of baseline mean (raw 11.60 vs 9.84 us/word); 0 / 20000 word errors; AMD EPYC 9V45 96-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips",
            "value": 597.095,
            "unit": "us/word",
            "extra": "99.8% of baseline (raw 609.31 vs 608.90 us/word); 0 / 500 word errors; AMD EPYC 9V45 96-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips p99",
            "value": 623.887,
            "unit": "us/word",
            "extra": "104.3% of baseline mean (raw 634.10 vs 608.90 us/word); 0 / 500 word errors; AMD EPYC 9V45 96-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips max",
            "value": 637.826,
            "unit": "us/word",
            "extra": "106.7% of baseline mean (raw 648.86 vs 608.90 us/word); 0 / 500 word errors; AMD EPYC 9V45 96-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB",
            "value": 8.26,
            "unit": "us/word",
            "extra": "51.1% of baseline (raw 8.43 vs 16.49 us/word); 25 / 4000 word errors; AMD EPYC 9V45 96-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB p99",
            "value": 8.933,
            "unit": "us/word",
            "extra": "55.3% of baseline mean (raw 9.14 vs 16.49 us/word); 25 / 4000 word errors; AMD EPYC 9V45 96-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB max",
            "value": 9.465,
            "unit": "us/word",
            "extra": "58.6% of baseline mean (raw 9.65 vs 16.49 us/word); 25 / 4000 word errors; AMD EPYC 9V45 96-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB",
            "value": 6.156,
            "unit": "us/word",
            "extra": "60.6% of baseline (raw 6.33 vs 10.45 us/word); 1 / 4000 word errors; AMD EPYC 9V45 96-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB p99",
            "value": 29.091,
            "unit": "us/word",
            "extra": "286.3% of baseline mean (raw 29.84 vs 10.45 us/word); 1 / 4000 word errors; AMD EPYC 9V45 96-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB max",
            "value": 64.157,
            "unit": "us/word",
            "extra": "631.5% of baseline mean (raw 66.01 vs 10.45 us/word); 1 / 4000 word errors; AMD EPYC 9V45 96-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB",
            "value": 15,
            "unit": "us/word",
            "extra": "46.6% of baseline (raw 15.43 vs 32.74 us/word); 0 / 2000 word errors; AMD EPYC 9V45 96-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB p99",
            "value": 58.774,
            "unit": "us/word",
            "extra": "182.7% of baseline mean (raw 59.98 vs 32.74 us/word); 0 / 2000 word errors; AMD EPYC 9V45 96-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB max",
            "value": 155.256,
            "unit": "us/word",
            "extra": "482.6% of baseline mean (raw 157.89 vs 32.74 us/word); 0 / 2000 word errors; AMD EPYC 9V45 96-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB",
            "value": 103.342,
            "unit": "us/word",
            "extra": "53.4% of baseline (raw 107.55 vs 201.56 us/word); 1 / 500 word errors; AMD EPYC 9V45 96-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB p99",
            "value": 564.524,
            "unit": "us/word",
            "extra": "291.5% of baseline mean (raw 587.67 vs 201.56 us/word); 1 / 500 word errors; AMD EPYC 9V45 96-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB max",
            "value": 620.436,
            "unit": "us/word",
            "extra": "320.3% of baseline mean (raw 647.92 vs 201.56 us/word); 1 / 500 word errors; AMD EPYC 9V45 96-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB",
            "value": 21.086,
            "unit": "us/word",
            "extra": "95.2% of baseline (raw 21.43 vs 22.57 us/word); 6 / 500 word errors; AMD EPYC 9V45 96-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB p99",
            "value": 222.867,
            "unit": "us/word",
            "extra": "1005.7% of baseline mean (raw 225.80 vs 22.57 us/word); 6 / 500 word errors; AMD EPYC 9V45 96-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB max",
            "value": 232.603,
            "unit": "us/word",
            "extra": "1049.7% of baseline mean (raw 235.90 vs 22.57 us/word); 6 / 500 word errors; AMD EPYC 9V45 96-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "committer": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "distinct": true,
          "id": "d4705c22d5b400d23af5fa4571507aadb287b5d6",
          "message": "GLDPC: zero iterations decide from the channel; skip rescue when attempt_iters is 0\n\nWith max_iters = 0 the decision was the previous block's, which the rescue\nalso used for its candidates and pin signs.",
          "timestamp": "2026-12-06T16:43:20-08:00",
          "tree_id": "3ca5e5e4b1219829f91e0e89fd33c8ac42d1b765",
          "url": "https://github.com/btue113/ECC-HyperCube/commit/d4705c22d5b400d23af5fa4571507aadb287b5d6"
        },
        "date": 1796604763772,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "hard decode (255,163) 7 flips",
            "value": 9.455,
            "unit": "us/word",
            "extra": "99.0% of baseline (raw 12.46 vs 12.58 us/word); 0 / 20000 word errors; AMD EPYC 9V74 80-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips p99",
            "value": 10.403,
            "unit": "us/word",
            "extra": "108.9% of baseline mean (raw 13.70 vs 12.58 us/word); 0 / 20000 word errors; AMD EPYC 9V74 80-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips max",
            "value": 14.531,
            "unit": "us/word",
            "extra": "152.2% of baseline mean (raw 19.17 vs 12.58 us/word); 0 / 20000 word errors; AMD EPYC 9V74 80-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips",
            "value": 596.839,
            "unit": "us/word",
            "extra": "99.8% of baseline (raw 857.57 vs 858.53 us/word); 0 / 500 word errors; AMD EPYC 9V74 80-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips p99",
            "value": 625.682,
            "unit": "us/word",
            "extra": "104.6% of baseline mean (raw 898.28 vs 858.53 us/word); 0 / 500 word errors; AMD EPYC 9V74 80-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips max",
            "value": 637.434,
            "unit": "us/word",
            "extra": "106.6% of baseline mean (raw 914.20 vs 858.53 us/word); 0 / 500 word errors; AMD EPYC 9V74 80-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB",
            "value": 8.169,
            "unit": "us/word",
            "extra": "50.5% of baseline (raw 10.50 vs 20.77 us/word); 25 / 4000 word errors; AMD EPYC 9V74 80-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB p99",
            "value": 8.783,
            "unit": "us/word",
            "extra": "54.3% of baseline mean (raw 11.29 vs 20.77 us/word); 25 / 4000 word errors; AMD EPYC 9V74 80-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB max",
            "value": 9.269,
            "unit": "us/word",
            "extra": "57.4% of baseline mean (raw 11.92 vs 20.77 us/word); 25 / 4000 word errors; AMD EPYC 9V74 80-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB",
            "value": 6.079,
            "unit": "us/word",
            "extra": "59.8% of baseline (raw 7.86 vs 13.13 us/word); 1 / 4000 word errors; AMD EPYC 9V74 80-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB p99",
            "value": 28.322,
            "unit": "us/word",
            "extra": "278.8% of baseline mean (raw 36.62 vs 13.13 us/word); 1 / 4000 word errors; AMD EPYC 9V74 80-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB max",
            "value": 63.027,
            "unit": "us/word",
            "extra": "620.3% of baseline mean (raw 81.56 vs 13.13 us/word); 1 / 4000 word errors; AMD EPYC 9V74 80-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB",
            "value": 14.848,
            "unit": "us/word",
            "extra": "46.2% of baseline (raw 18.98 vs 41.10 us/word); 0 / 2000 word errors; AMD EPYC 9V74 80-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB p99",
            "value": 56.941,
            "unit": "us/word",
            "extra": "177.0% of baseline mean (raw 72.69 vs 41.10 us/word); 0 / 2000 word errors; AMD EPYC 9V74 80-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB max",
            "value": 154.636,
            "unit": "us/word",
            "extra": "480.7% of baseline mean (raw 198.35 vs 41.10 us/word); 0 / 2000 word errors; AMD EPYC 9V74 80-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB",
            "value": 100.697,
            "unit": "us/word",
            "extra": "52.0% of baseline (raw 132.43 vs 254.65 us/word); 1 / 500 word errors; AMD EPYC 9V74 80-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB p99",
            "value": 551.985,
            "unit": "us/word",
            "extra": "285.0% of baseline mean (raw 724.82 vs 254.65 us/word); 1 / 500 word errors; AMD EPYC 9V74 80-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB max",
            "value": 606.527,
            "unit": "us/word",
            "extra": "313.2% of baseline mean (raw 797.61 vs 254.65 us/word); 1 / 500 word errors; AMD EPYC 9V74 80-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB",
            "value": 22.099,
            "unit": "us/word",
            "extra": "99.7% of baseline (raw 31.51 vs 31.76 us/word); 6 / 500 word errors; AMD EPYC 9V74 80-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB p99",
            "value": 238.229,
            "unit": "us/word",
            "extra": "1075.0% of baseline mean (raw 339.71 vs 31.76 us/word); 6 / 500 word errors; AMD EPYC 9V74 80-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB max",
            "value": 247.612,
            "unit": "us/word",
            "extra": "1117.4% of baseline mean (raw 353.09 vs 31.76 us/word); 6 / 500 word errors; AMD EPYC 9V74 80-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "committer": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "distinct": true,
          "id": "8db4932aae8b796e8b919db7376cc359cb5d6b34",
          "message": "Review fixes: RM README settings, Linux BCH script, 2013 cross-check, EG rate\n\n- README: the RM bullets now name their setting. The error-rate claim is\n  the 32x8 ensemble's; the speed claim is 8x4's, which beats ASCL128 only\n  at (128, 64) and is 0.05 dB behind it at (256, 163). Numbers from\n  pareto.csv, as in ASSESSMENT.md.\n- scripts/linux_bch/run.sh: on Linux the linux/errno.h shim hid the real\n  header (glibc's <errno.h> includes it), so EINVAL was undeclared; it\n  now forwards with #include_next there. Downloads try kernel.org, then\n  GitHub, with retries and an error message instead of a silent exit.\n  Checked on Ubuntu 24.04 (Docker) and macOS.\n- tests/cli.rs: 1,080 jobs run through the original 2013 C++ program\n  (scripts/cpp2013_fixture.py): every RM(r, m) up to m = 8 in all cache\n  modes plus some at m = 9 and 10, encodes, random words far beyond the\n  error bound, and codewords with t to t + 2 flips. The Rust cubecode\n  output matches line for line. The fixture stays out of the package.\n- RESULTS: the EG rate is (4^s - 3^s) / (4^s - 1), not 1 - (3/4)^s.",
          "timestamp": "2026-12-07T19:48:23-08:00",
          "tree_id": "ee47154186ef2a4966ea6ca6c0d626a02938fd55",
          "url": "https://github.com/btue113/ECC-HyperCube/commit/8db4932aae8b796e8b919db7376cc359cb5d6b34"
        },
        "date": 1796702023780,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "hard decode (255,163) 7 flips",
            "value": 9.577,
            "unit": "us/word",
            "extra": "100.3% of baseline (raw 10.03 vs 10.03 us/word); 0 / 20000 word errors; AMD EPYC 9V45 96-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips p99",
            "value": 10.544,
            "unit": "us/word",
            "extra": "110.4% of baseline mean (raw 11.02 vs 10.03 us/word); 0 / 20000 word errors; AMD EPYC 9V45 96-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips max",
            "value": 11.324,
            "unit": "us/word",
            "extra": "118.6% of baseline mean (raw 11.95 vs 10.03 us/word); 0 / 20000 word errors; AMD EPYC 9V45 96-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips",
            "value": 600.287,
            "unit": "us/word",
            "extra": "100.4% of baseline (raw 625.51 vs 622.64 us/word); 0 / 500 word errors; AMD EPYC 9V45 96-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips p99",
            "value": 626.566,
            "unit": "us/word",
            "extra": "104.8% of baseline mean (raw 652.12 vs 622.64 us/word); 0 / 500 word errors; AMD EPYC 9V45 96-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips max",
            "value": 637.056,
            "unit": "us/word",
            "extra": "106.5% of baseline mean (raw 663.18 vs 622.64 us/word); 0 / 500 word errors; AMD EPYC 9V45 96-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB",
            "value": 8.182,
            "unit": "us/word",
            "extra": "50.6% of baseline (raw 8.65 vs 17.06 us/word); 25 / 4000 word errors; AMD EPYC 9V45 96-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB p99",
            "value": 8.898,
            "unit": "us/word",
            "extra": "55.1% of baseline mean (raw 9.34 vs 17.06 us/word); 25 / 4000 word errors; AMD EPYC 9V45 96-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB max",
            "value": 9.479,
            "unit": "us/word",
            "extra": "58.7% of baseline mean (raw 9.85 vs 17.06 us/word); 25 / 4000 word errors; AMD EPYC 9V45 96-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB",
            "value": 6.129,
            "unit": "us/word",
            "extra": "60.3% of baseline (raw 6.48 vs 10.77 us/word); 1 / 4000 word errors; AMD EPYC 9V45 96-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB p99",
            "value": 28.713,
            "unit": "us/word",
            "extra": "282.6% of baseline mean (raw 30.54 vs 10.77 us/word); 1 / 4000 word errors; AMD EPYC 9V45 96-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB max",
            "value": 63.434,
            "unit": "us/word",
            "extra": "624.3% of baseline mean (raw 67.21 vs 10.77 us/word); 1 / 4000 word errors; AMD EPYC 9V45 96-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB",
            "value": 14.911,
            "unit": "us/word",
            "extra": "46.3% of baseline (raw 15.57 vs 33.58 us/word); 0 / 2000 word errors; AMD EPYC 9V45 96-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB p99",
            "value": 58.211,
            "unit": "us/word",
            "extra": "180.9% of baseline mean (raw 60.47 vs 33.58 us/word); 0 / 2000 word errors; AMD EPYC 9V45 96-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB max",
            "value": 154.478,
            "unit": "us/word",
            "extra": "480.2% of baseline mean (raw 161.32 vs 33.58 us/word); 0 / 2000 word errors; AMD EPYC 9V45 96-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB",
            "value": 102.055,
            "unit": "us/word",
            "extra": "52.7% of baseline (raw 108.74 vs 206.26 us/word); 1 / 500 word errors; AMD EPYC 9V45 96-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB p99",
            "value": 560.623,
            "unit": "us/word",
            "extra": "289.5% of baseline mean (raw 599.65 vs 206.26 us/word); 1 / 500 word errors; AMD EPYC 9V45 96-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB max",
            "value": 622.322,
            "unit": "us/word",
            "extra": "321.3% of baseline mean (raw 660.56 vs 206.26 us/word); 1 / 500 word errors; AMD EPYC 9V45 96-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB",
            "value": 21.504,
            "unit": "us/word",
            "extra": "97.0% of baseline (raw 22.63 vs 23.05 us/word); 6 / 500 word errors; AMD EPYC 9V45 96-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB p99",
            "value": 230.206,
            "unit": "us/word",
            "extra": "1038.8% of baseline mean (raw 239.42 vs 23.05 us/word); 6 / 500 word errors; AMD EPYC 9V45 96-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB max",
            "value": 239.478,
            "unit": "us/word",
            "extra": "1080.7% of baseline mean (raw 249.06 vs 23.05 us/word); 6 / 500 word errors; AMD EPYC 9V45 96-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "committer": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "distinct": true,
          "id": "35e5d21389fae9b09d8839eba0237f0227c26baa",
          "message": "GLDPC: fix IS total/other-cw accounting, clippy warning, and undetected docs",
          "timestamp": "2026-12-08T15:50:59-08:00",
          "tree_id": "d9b30c950ab54b8809ff7f89d10cf6de06ab844e",
          "url": "https://github.com/btue113/ECC-HyperCube/commit/35e5d21389fae9b09d8839eba0237f0227c26baa"
        },
        "date": 1796774408338,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "hard decode (255,163) 7 flips",
            "value": 9.483,
            "unit": "us/word",
            "extra": "99.3% of baseline (raw 11.98 vs 12.09 us/word); 0 / 20000 word errors; Intel(R) Xeon(R) 6975P-C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips p99",
            "value": 10.398,
            "unit": "us/word",
            "extra": "108.9% of baseline mean (raw 13.16 vs 12.09 us/word); 0 / 20000 word errors; Intel(R) Xeon(R) 6975P-C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips max",
            "value": 11.286,
            "unit": "us/word",
            "extra": "118.2% of baseline mean (raw 14.27 vs 12.09 us/word); 0 / 20000 word errors; Intel(R) Xeon(R) 6975P-C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips",
            "value": 612.677,
            "unit": "us/word",
            "extra": "102.5% of baseline (raw 796.89 vs 777.62 us/word); 0 / 500 word errors; Intel(R) Xeon(R) 6975P-C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips p99",
            "value": 641.425,
            "unit": "us/word",
            "extra": "107.3% of baseline mean (raw 835.57 vs 777.62 us/word); 0 / 500 word errors; Intel(R) Xeon(R) 6975P-C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips max",
            "value": 654.375,
            "unit": "us/word",
            "extra": "109.4% of baseline mean (raw 850.95 vs 777.62 us/word); 0 / 500 word errors; Intel(R) Xeon(R) 6975P-C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB",
            "value": 7.774,
            "unit": "us/word",
            "extra": "48.1% of baseline (raw 9.12 vs 18.94 us/word); 25 / 4000 word errors; Intel(R) Xeon(R) 6975P-C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB p99",
            "value": 8.347,
            "unit": "us/word",
            "extra": "51.6% of baseline mean (raw 9.78 vs 18.94 us/word); 25 / 4000 word errors; Intel(R) Xeon(R) 6975P-C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB max",
            "value": 9.064,
            "unit": "us/word",
            "extra": "56.1% of baseline mean (raw 10.62 vs 18.94 us/word); 25 / 4000 word errors; Intel(R) Xeon(R) 6975P-C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB",
            "value": 5.952,
            "unit": "us/word",
            "extra": "58.6% of baseline (raw 7.08 vs 12.05 us/word); 1 / 4000 word errors; Intel(R) Xeon(R) 6975P-C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB p99",
            "value": 26.929,
            "unit": "us/word",
            "extra": "265.0% of baseline mean (raw 31.98 vs 12.05 us/word); 1 / 4000 word errors; Intel(R) Xeon(R) 6975P-C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB max",
            "value": 59.33,
            "unit": "us/word",
            "extra": "584.0% of baseline mean (raw 70.58 vs 12.05 us/word); 1 / 4000 word errors; Intel(R) Xeon(R) 6975P-C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB",
            "value": 14.286,
            "unit": "us/word",
            "extra": "44.4% of baseline (raw 16.70 vs 37.62 us/word); 0 / 2000 word errors; Intel(R) Xeon(R) 6975P-C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB p99",
            "value": 54.094,
            "unit": "us/word",
            "extra": "168.1% of baseline mean (raw 63.06 vs 37.62 us/word); 0 / 2000 word errors; Intel(R) Xeon(R) 6975P-C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB max",
            "value": 142.948,
            "unit": "us/word",
            "extra": "444.4% of baseline mean (raw 167.07 vs 37.62 us/word); 0 / 2000 word errors; Intel(R) Xeon(R) 6975P-C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB",
            "value": 97.201,
            "unit": "us/word",
            "extra": "50.2% of baseline (raw 116.89 vs 233.33 us/word); 1 / 500 word errors; Intel(R) Xeon(R) 6975P-C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB p99",
            "value": 528.213,
            "unit": "us/word",
            "extra": "272.7% of baseline mean (raw 636.44 vs 233.33 us/word); 1 / 500 word errors; Intel(R) Xeon(R) 6975P-C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB max",
            "value": 579.293,
            "unit": "us/word",
            "extra": "299.1% of baseline mean (raw 697.37 vs 233.33 us/word); 1 / 500 word errors; Intel(R) Xeon(R) 6975P-C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB",
            "value": 21.653,
            "unit": "us/word",
            "extra": "97.7% of baseline (raw 29.28 vs 29.96 us/word); 6 / 500 word errors; Intel(R) Xeon(R) 6975P-C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB p99",
            "value": 230.442,
            "unit": "us/word",
            "extra": "1039.9% of baseline mean (raw 311.28 vs 29.96 us/word); 6 / 500 word errors; Intel(R) Xeon(R) 6975P-C; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB max",
            "value": 237.887,
            "unit": "us/word",
            "extra": "1073.5% of baseline mean (raw 321.31 vs 29.96 us/word); 6 / 500 word errors; Intel(R) Xeon(R) 6975P-C; rustc 1.99.0 (b940084d7 2026-09-28)"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "committer": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "distinct": true,
          "id": "d7cfa80587e226e3b8a555bf66cf487766d650ea",
          "message": "Bump version to 0.8.0\n\nAdds TiltSchedule (default Adaptive feedback tilts from n = 256 up, Random opt-in), updates the ensemble agreement stop rule, refreshes RM data/charts/docs, and adds AGENTS.md. CITATION.cff release date is 2026-12-09.",
          "timestamp": "2026-12-09T20:58:05-08:00",
          "tree_id": "884bcae5058347b97565d48e0166471d3bd92526",
          "url": "https://github.com/btue113/ECC-HyperCube/commit/d7cfa80587e226e3b8a555bf66cf487766d650ea"
        },
        "date": 1796878956218,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "hard decode (255,163) 7 flips",
            "value": 9.456,
            "unit": "us/word",
            "extra": "99.0% of baseline (raw 16.07 vs 16.23 us/word); 0 / 20000 word errors; AMD EPYC 9V74 80-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips p99",
            "value": 10.388,
            "unit": "us/word",
            "extra": "108.8% of baseline mean (raw 17.64 vs 16.23 us/word); 0 / 20000 word errors; AMD EPYC 9V74 80-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips max",
            "value": 10.995,
            "unit": "us/word",
            "extra": "115.1% of baseline mean (raw 18.69 vs 16.23 us/word); 0 / 20000 word errors; AMD EPYC 9V74 80-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips",
            "value": 596.677,
            "unit": "us/word",
            "extra": "99.8% of baseline (raw 1103.38 vs 1107.66 us/word); 0 / 500 word errors; AMD EPYC 9V74 80-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips p99",
            "value": 625.483,
            "unit": "us/word",
            "extra": "104.6% of baseline mean (raw 1158.41 vs 1107.66 us/word); 0 / 500 word errors; AMD EPYC 9V74 80-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips max",
            "value": 640.911,
            "unit": "us/word",
            "extra": "107.2% of baseline mean (raw 1185.17 vs 1107.66 us/word); 0 / 500 word errors; AMD EPYC 9V74 80-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB",
            "value": 8.061,
            "unit": "us/word",
            "extra": "49.9% of baseline (raw 13.45 vs 26.97 us/word); 25 / 4000 word errors; AMD EPYC 9V74 80-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB p99",
            "value": 8.653,
            "unit": "us/word",
            "extra": "53.5% of baseline mean (raw 14.44 vs 26.97 us/word); 25 / 4000 word errors; AMD EPYC 9V74 80-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB max",
            "value": 9.082,
            "unit": "us/word",
            "extra": "56.2% of baseline mean (raw 15.28 vs 26.97 us/word); 25 / 4000 word errors; AMD EPYC 9V74 80-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB",
            "value": 6.629,
            "unit": "us/word",
            "extra": "65.2% of baseline (raw 11.03 vs 16.89 us/word); 1 / 4000 word errors; AMD EPYC 9V74 80-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB p99",
            "value": 37.155,
            "unit": "us/word",
            "extra": "365.7% of baseline mean (raw 61.74 vs 16.89 us/word); 1 / 4000 word errors; AMD EPYC 9V74 80-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB max",
            "value": 71.132,
            "unit": "us/word",
            "extra": "700.1% of baseline mean (raw 118.24 vs 16.89 us/word); 1 / 4000 word errors; AMD EPYC 9V74 80-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB",
            "value": 15.847,
            "unit": "us/word",
            "extra": "49.3% of baseline (raw 26.06 vs 52.98 us/word); 0 / 2000 word errors; AMD EPYC 9V74 80-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB p99",
            "value": 93.687,
            "unit": "us/word",
            "extra": "291.2% of baseline mean (raw 154.29 vs 52.98 us/word); 0 / 2000 word errors; AMD EPYC 9V74 80-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB max",
            "value": 158.766,
            "unit": "us/word",
            "extra": "493.5% of baseline mean (raw 262.05 vs 52.98 us/word); 0 / 2000 word errors; AMD EPYC 9V74 80-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB",
            "value": 98.643,
            "unit": "us/word",
            "extra": "50.9% of baseline (raw 166.99 vs 327.91 us/word); 0 / 500 word errors; AMD EPYC 9V74 80-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB p99",
            "value": 548.046,
            "unit": "us/word",
            "extra": "283.0% of baseline mean (raw 927.88 vs 327.91 us/word); 0 / 500 word errors; AMD EPYC 9V74 80-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB max",
            "value": 592.41,
            "unit": "us/word",
            "extra": "305.9% of baseline mean (raw 1003.07 vs 327.91 us/word); 0 / 500 word errors; AMD EPYC 9V74 80-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB",
            "value": 20.998,
            "unit": "us/word",
            "extra": "94.8% of baseline (raw 39.61 vs 41.85 us/word); 6 / 500 word errors; AMD EPYC 9V74 80-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB p99",
            "value": 227.544,
            "unit": "us/word",
            "extra": "1026.8% of baseline mean (raw 426.43 vs 41.85 us/word); 6 / 500 word errors; AMD EPYC 9V74 80-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB max",
            "value": 234.311,
            "unit": "us/word",
            "extra": "1057.4% of baseline mean (raw 443.11 vs 41.85 us/word); 6 / 500 word errors; AMD EPYC 9V74 80-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "committer": {
            "email": "bomot113@gmail.com",
            "name": "Tue Bui",
            "username": "btue113"
          },
          "distinct": true,
          "id": "66e671183e69c72aabd22ce0fa6553c6960282a7",
          "message": "docs: fix anchor link and LDPC sum-product delta rounding in RESULTS.md",
          "timestamp": "2026-12-10T22:35:14-08:00",
          "tree_id": "17e818fcd1164abebbddf095776e1a3d4355f508",
          "url": "https://github.com/btue113/ECC-HyperCube/commit/66e671183e69c72aabd22ce0fa6553c6960282a7"
        },
        "date": 1796971257846,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "hard decode (255,163) 7 flips",
            "value": 9.504,
            "unit": "us/word",
            "extra": "99.5% of baseline (raw 15.29 vs 15.37 us/word); 0 / 20000 word errors; AMD EPYC 7763 64-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips p99",
            "value": 10.454,
            "unit": "us/word",
            "extra": "109.5% of baseline mean (raw 16.81 vs 15.37 us/word); 0 / 20000 word errors; AMD EPYC 7763 64-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (255,163) 7 flips max",
            "value": 11.17,
            "unit": "us/word",
            "extra": "117.0% of baseline mean (raw 17.96 vs 15.37 us/word); 0 / 20000 word errors; AMD EPYC 7763 64-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips",
            "value": 601.437,
            "unit": "us/word",
            "extra": "100.6% of baseline (raw 1039.48 vs 1033.57 us/word); 0 / 500 word errors; AMD EPYC 7763 64-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips p99",
            "value": 631.96,
            "unit": "us/word",
            "extra": "105.7% of baseline mean (raw 1093.33 vs 1033.57 us/word); 0 / 500 word errors; AMD EPYC 7763 64-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "hard decode (4095,2510) 31 flips max",
            "value": 644.175,
            "unit": "us/word",
            "extra": "107.7% of baseline mean (raw 1113.48 vs 1033.57 us/word); 0 / 500 word errors; AMD EPYC 7763 64-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB",
            "value": 7.982,
            "unit": "us/word",
            "extra": "49.4% of baseline (raw 12.25 vs 24.80 us/word); 25 / 4000 word errors; AMD EPYC 7763 64-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB p99",
            "value": 8.558,
            "unit": "us/word",
            "extra": "53.0% of baseline mean (raw 13.13 vs 24.80 us/word); 25 / 4000 word errors; AMD EPYC 7763 64-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) SCL-8 3.0 dB max",
            "value": 9.001,
            "unit": "us/word",
            "extra": "55.7% of baseline mean (raw 13.81 vs 24.80 us/word); 25 / 4000 word errors; AMD EPYC 7763 64-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB",
            "value": 6.534,
            "unit": "us/word",
            "extra": "64.3% of baseline (raw 10.02 vs 15.58 us/word); 1 / 4000 word errors; AMD EPYC 7763 64-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB p99",
            "value": 36.633,
            "unit": "us/word",
            "extra": "360.6% of baseline mean (raw 56.17 vs 15.58 us/word); 1 / 4000 word errors; AMD EPYC 7763 64-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(3,7) (128,64) ensemble 8x8 3.0 dB max",
            "value": 70.015,
            "unit": "us/word",
            "extra": "689.1% of baseline mean (raw 107.35 vs 15.58 us/word); 1 / 4000 word errors; AMD EPYC 7763 64-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB",
            "value": 15.581,
            "unit": "us/word",
            "extra": "48.4% of baseline (raw 23.64 vs 48.81 us/word); 0 / 2000 word errors; AMD EPYC 7763 64-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB p99",
            "value": 92.582,
            "unit": "us/word",
            "extra": "287.8% of baseline mean (raw 140.59 vs 48.81 us/word); 0 / 2000 word errors; AMD EPYC 7763 64-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,8) (256,163) ensemble 8x8 3.5 dB max",
            "value": 155.442,
            "unit": "us/word",
            "extra": "483.2% of baseline mean (raw 236.25 vs 48.81 us/word); 0 / 2000 word errors; AMD EPYC 7763 64-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB",
            "value": 98.345,
            "unit": "us/word",
            "extra": "50.8% of baseline (raw 152.15 vs 299.83 us/word); 0 / 500 word errors; AMD EPYC 7763 64-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB p99",
            "value": 545.438,
            "unit": "us/word",
            "extra": "281.6% of baseline mean (raw 844.17 vs 299.83 us/word); 0 / 500 word errors; AMD EPYC 7763 64-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "RM(4,9) (512,256) ensemble 4x16 3.0 dB max",
            "value": 586.281,
            "unit": "us/word",
            "extra": "302.7% of baseline mean (raw 907.20 vs 299.83 us/word); 0 / 500 word errors; AMD EPYC 7763 64-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB",
            "value": 22.383,
            "unit": "us/word",
            "extra": "101.0% of baseline (raw 41.59 vs 41.20 us/word); 6 / 500 word errors; AMD EPYC 7763 64-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB p99",
            "value": 246.101,
            "unit": "us/word",
            "extra": "1110.6% of baseline mean (raw 454.90 vs 41.20 us/word); 6 / 500 word errors; AMD EPYC 7763 64-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          },
          {
            "name": "GLDPC (1024,513) 2.0 dB max",
            "value": 254.667,
            "unit": "us/word",
            "extra": "1149.2% of baseline mean (raw 470.71 vs 41.20 us/word); 6 / 500 word errors; AMD EPYC 7763 64-Core Processor; rustc 1.99.0 (b940084d7 2026-09-28)"
          }
        ]
      }
    ]
  }
}