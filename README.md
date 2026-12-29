# cv-phash

Version 0.1.0

OpenCV-style PHash in Rust using 64 low-frequency cosine coefficients.

| Reference | Median time saved | Speedup range | Rust faster | Exact matches |
| --- | ---: | ---: | ---: | ---: |
| OpenCV 5.1.0 IPP AVX2 | **56.40%** | 1.12×–2.61× | 5/5 | 5/5 |

Each case counts equally in the median. [See per-input timings and resource use](#performance).

## Usage

Add the library to a Rust project with Cargo.

```sh
cargo add --git https://github.com/3esmit/rust-cv-phash.git --branch main cv-phash
```

```rust
use cv_phash::Rgb;

let rgb = vec![127; 64 * 64 * 3];
let image = Rgb { width: 64, height: 64, pixels: &rgb };
let signature = cv_phash::hash(&image).unwrap();
```

Pass one decoded `Rgb` image with each dimension between 1 and 1024 pixels. Supply exactly `width * height * 3` bytes of packed RGB8 in row-major order, with orientation already applied.

The `Vec<String>` contains one 64-bit hash encoded as 16 hexadecimal digits. Compare the decoded bits by Hamming distance.

A 32×32 grayscale image supplies the lowest 8×8 orthonormal DCT coefficients. The constant term is set to zero before computing the mean and comparing all 64 values. Bits are packed least significant first.

The reference is OpenCV 5.1.0 with Intel IPP 2026.1 AVX2. The pure Rust DCT processes rows first and reproduces the single-precision FFT and fused operations of that configuration. Other DCT implementations can disagree on coefficients near the threshold.

## Release builds

The [release workflow](.github/workflows/release.yml) builds and tests this package with Rust 1.90.0 on Linux and macOS (x86-64 and ARM64) and Windows (x86-64 MSVC). Pull requests and manual runs produce one archive per target in GitHub Actions.

Every target uses the same generated `Cargo.lock` for a given run. Each archive contains the source tree and lockfile in `source/`, the library and its Rust dependencies in `lib/`, and the compiler details in `rustc.txt`. Prebuilt `.rlib` files require the matching target and Rust toolchain. To rebuild from source, run `cargo build --release --locked --all-features` in `source/`.

Pushing a new tag matching the package version (for example, `v1.2.3` for version `1.2.3`) creates a draft GitHub release with all five archives and `SHA256SUMS` after all builds pass. Review the draft before publishing.

## Performance

Times are medians per call. Time saved is the difference between the reference and Rust times divided by the reference time. Speedup is the reference time divided by the Rust time. Values above 1× favor Rust.

### `hash` vs. OpenCV 5.1.0 IPP AVX2

| Input | Time vs. reference | Speedup | Rust (µs) | Reference (µs) |
| --- | ---: | ---: | ---: | ---: |
| 64×64 noise | **10.75% less** | 1.12× | 10.737 | 12.03 |
| 512×512 noise | **56.45% less** | 2.30× | 11.284 | 25.91 |
| 512×512 pattern | **56.40% less** | 2.29× | 11.226 | 25.747 |
| 640×480 noise | **61.62% less** | 2.61× | 12.503 | 32.578 |
| 1024×1024 noise | **55.46% less** | 2.25× | 11.609 | 26.066 |

<details>
<summary>hash — latency, throughput, CPU, memory, allocations and I/O</summary>

Each row uses 51 warm Rust calls and 21 reference calls. CPU is mean process time per call. Peak RSS includes the input, libraries and runtime. PSS counts a proportional share of resident pages. VM includes virtual reservations.

| Input | Rust p95 µs | Ref p95 µs | Rust calls/s |
| --- | ---: | ---: | ---: |
| 64×64 noise | 10.88 | 41.06 | 93,136 |
| 512×512 noise | 11.49 | 54.61 | 88,621 |
| 512×512 pattern | 22.12 | 57.56 | 89,079 |
| 640×480 noise | 20.49 | 53.72 | 79,981 |
| 1024×1024 noise | 11.72 | 26.64 | 86,140 |

| Input | CPU µs | Ref CPU µs | Peak RSS MiB | Ref RSS MiB | End PSS MiB | Peak VM MiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 14.03 | 182.7 | 1.95 | 41.91 | 1.24 | 7.20 |
| 512×512 noise | 12.76 | 33.31 | 2.68 | 43.27 | 1.97 | 8.21 |
| 512×512 pattern | 14.96 | 218.3 | 2.81 | 43.34 | 2.09 | 8.21 |
| 640×480 noise | 15.69 | 67.40 | 2.93 | 43.77 | 2.22 | 8.21 |
| 1024×1024 noise | 21.99 | 27.53 | 5.00 | 48.07 | 4.28 | 11.21 |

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

Tests used Rust 1.90.0 in release mode on Linux x86-64 with an Intel Xeon Platinum 8370C. Each process used one logical CPU. Different inputs could run concurrently.

Noise uses NumPy 2.3.5 with a fresh default_rng(51979) for each RGB size. The pattern combines gradients, XOR and products of pixel coordinates. RGB to BGR conversion occurs before the OpenCV timer. Rust returns hexadecimal strings. The reference timing excludes conversion to hexadecimal.

The Rust timer covers the public call on in-memory input after five warm-ups. It excludes startup, input loading, result checks and destruction. The CPU batch includes result destruction. Calls/s is the reciprocal of the median. The p95 column uses nearest rank.

A separate Rust executable measures live heap bytes above the pre-call baseline. Input, stack space and allocator overhead are excluded. All 11 warm allocation checks agreed. Exact agreement applies to the inputs and reference profiles shown.

</details>

## Implementation notes

The row transform keeps eight coefficients per row and writes them directly into eight column buffers. Only those columns need a second transform. Each channel is rounded during resampling before luma conversion, preserving the OpenCV threshold on inputs close to a tie.

### Lossless index storage

An index can store each 16-digit hexadecimal value as 8 bytes, halving the payload. Keep the original byte order and restore leading zeros when formatting the string.

## Development

Run `cargo test --all-features` with Rust 1.90 or later.

## References

- <https://github.com/opencv/opencv_contrib/tree/4.x/modules/img_hash/src>

## Origin and license

This Rust implementation is licensed under [AGPL-3.0-or-later](https://github.com/3esmit/rust-cv-phash/blob/main/LICENSE).
