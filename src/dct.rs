//! Low frequencies of OpenCV's 32-point IPP DCT-II on float pixels.
//! For a mean near zero, a one-ulp error can change many bits at once.
//! Keep row order, float rounding and the real FFT's fused operations.

use std::f32::consts::FRAC_1_SQRT_2 as S;
use std::sync::LazyLock;
type Complex = [f32; 2];

fn add([a, b]: Complex, [c, d]: Complex) -> Complex {
    [a + c, b + d]
}
fn sub([a, b]: Complex, [c, d]: Complex) -> Complex {
    [a - c, b - d]
}

fn fft4([a, b, c, d]: [Complex; 4]) -> [Complex; 4] {
    let p = add(a, c);
    let q = add(b, d);
    let r = sub(a, c);
    let [re, im] = sub(b, d);
    let s = [im, -re];
    [add(p, q), add(r, s), sub(p, q), sub(r, s)]
}

fn rotate([re, im]: Complex, [cos, sin]: Complex) -> Complex {
    [cos.mul_add(re, sin * im), cos.mul_add(im, -sin * re)]
}

// Two radix-four stages on the packed real samples.
fn fft16(input: [Complex; 16]) -> [Complex; 16] {
    const C: f32 = 0.923_879_5; // cos(pi/8)
    const T: f32 = 0.382_683_43; // sin(pi/8)
    const ROOTS: [Complex; 10] = [
        [1., 0.],
        [C, T],
        [S, S],
        [T, C],
        [0., 1.],
        [-T, C],
        [-S, S],
        [-C, T],
        [-1., 0.],
        [-C, -T],
    ];
    let [a, b, c, d] = std::array::from_fn(|j| fft4(std::array::from_fn(|i| input[i * 4 + j])));
    let rows: [[Complex; 4]; 4] = std::array::from_fn(|k| {
        fft4([
            a[k],
            rotate(b[k], ROOTS[k]),
            rotate(c[k], ROOTS[2 * k]),
            rotate(d[k], ROOTS[3 * k]),
        ])
    });
    std::array::from_fn(|k| rows[k % 4][k / 4])
}

struct Weights {
    split: Complex,
    phase: Complex,
}

static WEIGHTS: LazyLock<[Weights; 7]> = LazyLock::new(|| {
    std::array::from_fn(|i| {
        let theta = (i + 1) as f64 * std::f64::consts::PI / 64.;
        let (s, c) = (4. * theta).sin_cos();
        Weights {
            split: [(1. - s as f32) * 0.5, -0.5 * c as f32],
            phase: [theta.cos() as f32 * 0.25, theta.sin() as f32 * 0.25],
        }
    })
});

fn row(v: [f32; 32]) -> [f32; 8] {
    // Reflect the odd-indexed samples after the even-indexed ones.
    let packed = std::array::from_fn(|i| {
        if i < 8 {
            [v[4 * i], v[4 * i + 2]]
        } else {
            [v[63 - 4 * i], v[61 - 4 * i]]
        }
    });
    let f = fft16(packed);
    let mut out = [0.; 8];
    out[0] = (f[0][0] + f[0][1]) * (0.25 * S);
    for (i, weights) in WEIGHTS.iter().enumerate() {
        let k = i + 1;
        let [a, b] = f[k];
        let [c, d] = f[16 - k];
        let [u, w] = weights.split;
        let x = a - c;
        let y = b + d;
        let re = c + u.mul_add(x, -w * y);
        let im = u.mul_add(y, w * x) - d;
        let [cos, sin] = weights.phase;
        // IPP handles the first bin separately, before the vectorized loop.
        out[k] = if k == 1 {
            sin.mul_add(im, cos * re)
        } else {
            cos * re + sin * im
        };
    }
    out
}

pub(crate) fn low(gray: &[u8]) -> [f32; 64] {
    let mut columns = [[0.; 32]; 8];
    for (y, src) in gray.chunks_exact(32).enumerate() {
        let transformed = row(std::array::from_fn(|x| f32::from(src[x])));
        for (col, value) in columns.iter_mut().zip(transformed) {
            col[y] = value;
        }
    }
    let mut out = [0.; 64];
    for (x, column) in columns.into_iter().enumerate() {
        for (y, value) in row(column).into_iter().enumerate() {
            out[8 * y + x] = value;
        }
    }
    out
}
