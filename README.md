# perceptual-cv-phash

OpenCV-style PHash in Rust using 64 low-frequency cosine coefficients.

## Usage

Add the library to a Rust project with Cargo.

```sh
cargo add --git https://github.com/3esmit/perceptual-cv-phash.git perceptual-cv-phash
```

```rust
use perceptual_cv_phash::Rgb;

let rgb = vec![127; 64 * 64 * 3];
let image = Rgb { width: 64, height: 64, pixels: &rgb };
let signature = perceptual_cv_phash::hash(&image).unwrap();
```

Pass one decoded `Rgb` image with each dimension between 1 and 1024 pixels. Supply exactly `width * height * 3` bytes of packed RGB8 in row-major order, with orientation already applied.

The `Vec<String>` contains one 64-bit hash encoded as 16 hexadecimal digits. Compare the decoded bits by Hamming distance.

A 32×32 grayscale image supplies the lowest 8×8 orthonormal DCT coefficients. The constant term is set to zero before computing the mean and comparing all 64 values. Bits are packed least significant first.

The reference is OpenCV 5.1.0 with Intel IPP 2026.1 AVX2. The pure Rust DCT processes rows first and reproduces the single-precision FFT and fused operations of that configuration. Other DCT implementations can disagree on coefficients near the threshold.

## Implementation notes

The row transform keeps eight coefficients per row and writes them directly into eight column buffers. Only those columns need a second transform. Each channel is rounded during resampling before luma conversion, preserving the OpenCV threshold on inputs close to a tie.

### Lossless index storage

An index can store each 16-digit hexadecimal value as 8 bytes, halving the payload. Keep the original byte order and restore leading zeros when formatting the string. Round-trip checks recovered every tested value. This is an optional storage format. The public API and hashing cost are unchanged.

## Performance and resource use

The v7 run checked all 5 cases below against freshly executed references and the v6 outputs. The v6 column gives the earlier Rust median for the same input. The two runs were independent, so changes between releases also reflect machine load.

Tests used Rust 1.90.0 in release mode on Linux x86-64 with an Intel Xeon Platinum 8370C. Each process ran on one logical CPU. Different cases could run concurrently. Times are per call. Noise uses NumPy 2.3.5 with a fresh default_rng(51979) for each RGB size. The pattern combines gradients, XOR and products of pixel coordinates. RGB to BGR conversion occurs before the OpenCV timer. Rust returns hexadecimal strings. The reference timing excludes conversion to hexadecimal.

CPU is mean process time per call. Peak RSS includes the input, libraries and runtime. PSS counts a proportional share of resident pages. VM includes virtual reservations. Rust used one thread.

### `hash` and OpenCV 5.1.0 IPP AVX2

All 5 outputs matched. Rust had a lower median in 5 of 5 cases. Each row uses 51 warm Rust calls and 21 reference calls. A ratio above 1 favors Rust.

| Input | v6 µs | v7 µs | v7 p95 µs | Ref µs | Ref p95 µs | Ref / Rust | Calls/s |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 10.84 | 10.74 | 10.88 | 12.03 | 41.06 | 1.120× | 93,136 |
| 512×512 noise | 11.12 | 11.28 | 11.49 | 25.91 | 54.61 | 2.296× | 88,621 |
| 512×512 pattern | 11.10 | 11.23 | 22.12 | 25.75 | 57.56 | 2.294× | 89,079 |
| 640×480 noise | 12.61 | 12.50 | 20.49 | 32.58 | 53.72 | 2.606× | 79,981 |
| 1024×1024 noise | 11.76 | 11.61 | 11.72 | 26.07 | 26.64 | 2.245× | 86,140 |

| Input | CPU µs | Ref CPU µs | Peak RSS MiB | Ref RSS MiB | End PSS MiB | Peak VM MiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 14.03 | 182.7 | 1.95 | 41.91 | 1.24 | 7.20 |
| 512×512 noise | 12.76 | 33.31 | 2.68 | 43.27 | 1.97 | 8.21 |
| 512×512 pattern | 14.96 | 218.3 | 2.81 | 43.34 | 2.09 | 8.21 |
| 640×480 noise | 15.69 | 67.40 | 2.93 | 43.77 | 2.22 | 8.21 |
| 1024×1024 noise | 21.99 | 27.53 | 5.00 | 48.07 | 4.28 | 11.21 |

<details>
<summary>Rust allocations, throughput and operating system counters</summary>

Each heap column is in bytes. The allocation counts separate new allocations and reallocations. Growth sums requests plus positive resize increments. Output is live heap held by the returned value.

| Input | Input B | First peak | Warm peak | Alloc / realloc | Growth | Output |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 12,288 | 1,072 | 1,072 | 4 / 0 | 1,072 | 40 |
| 512×512 noise | 786,432 | 1,072 | 1,072 | 4 / 0 | 1,072 | 40 |
| 512×512 pattern | 786,432 | 1,072 | 1,072 | 4 / 0 | 1,072 | 40 |
| 640×480 noise | 921,600 | 1,792 | 1,792 | 5 / 0 | 1,840 | 40 |
| 1024×1024 noise | 3,145,728 | 1,072 | 1,072 | 4 / 0 | 1,072 | 40 |

The first call includes lazy initialization. The last two columns count minor page faults and involuntary context switches across the CPU batch. The rate uses the supplied input bytes.

| Input | First µs | MiB/s | User µs | System µs | CPU use | Batch calls | Faults | Switches |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 259.9 | 1091.4 | 14.03 | 0 | 100.01% | 4656 | 0 | 0 |
| 512×512 noise | 58.66 | 66,466 | 12.76 | 0 | 99.99% | 4431 | 0 | 1 |
| 512×512 pattern | 62.30 | 66,809 | 14.96 | 0 | 99.98% | 4453 | 0 | 1 |
| 640×480 noise | 73.10 | 70,296 | 15.69 | 0 | 99.93% | 3999 | 0 | 1 |
| 1024×1024 noise | 74.78 | 258,420 | 21.34 | 0.655 | 99.97% | 4307 | 0 | 2 |

Initial RSS includes the input. Private memory and the mapped stack are end-of-batch values. Retained bytes count live heap after dropping the first result, including any lazy tables.

| Input | Initial RSS MiB | End RSS MiB | Private MiB | Mapped stack KiB | Retained B |
| --- | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 1.82 | 1.95 | 1.18 | 132 | 0 |
| 512×512 noise | 2.55 | 2.68 | 1.91 | 132 | 0 |
| 512×512 pattern | 2.68 | 2.81 | 2.04 | 132 | 0 |
| 640×480 noise | 2.74 | 2.93 | 2.17 | 132 | 0 |
| 1024×1024 noise | 4.86 | 5.00 | 4.23 | 132 | 0 |

Disk traffic, block I/O operations and scheduling counters below cover the full CPU batch. Swap is measured at the end.

| Input | Read B | Write B | Blocks in / out | Major faults | Voluntary switches | Swap KiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 512×512 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 512×512 pattern | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 640×480 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 1024×1024 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |

</details>

<details>
<summary>Additional comparison with OpenCV 4.14.0 IPP AVX2 on the same inputs</summary>

Each row uses 21 warm calls. Match compares the complete output against the selected reference.

| Input | Median µs | p95 µs | CPU µs | Peak RSS MiB | Match |
| --- | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 10.88 | 52.08 | 20.29 | 44.57 | yes |
| 512×512 noise | 24.81 | 26.01 | 27.33 | 45.99 | yes |
| 512×512 pattern | 24.73 | 52.59 | 29.98 | 46.05 | yes |
| 640×480 noise | 24.56 | 29.37 | 28.18 | 46.31 | yes |
| 1024×1024 noise | 25.07 | 25.71 | 27.24 | 50.55 | yes |

</details>

<details>
<summary>Measurement method</summary>

The Rust timer covers the public call on in-memory input after five warm-ups. It excludes startup, input loading, result checks and destruction. First call reports one cold measurement. A separate CPU batch includes result destruction. Calls/s is the reciprocal of the median. The p95 column uses nearest rank.

A separate Rust executable records live heap bytes above the pre-call baseline. The input, stack space and allocator overhead are excluded. All 11 warm allocation checks agreed. Exact agreement applies to the cases and reference versions shown.

</details>

## Development

Run `cargo test --all-features` with Rust 1.90 or later.

## References

- <https://github.com/opencv/opencv_contrib/tree/4.x/modules/img_hash/src>

## Origin and license

Original Rust implementation at revision `cf2593cf24a7f5633393ce2afda87690086749eb`. See [AGPL-3.0-or-later](https://github.com/3esmit/perceptual-cv-phash/blob/e9ec6a4085819f62ceb94d523259eeaa63422ccb/LICENSE).
