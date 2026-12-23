//! 1:1 port of `makeDetailTexture` and `makeGrainTexture` (`assets/index.html:4780-4820`).

use spectre_sim::terrain::{fbm, hash2, SeedRng};

pub const TEX_DIM: i32 = 256;

/// Generate the 256x256 RGBA8 tileable detail texture (`fine`, `med`, `streak`).
pub fn build_detail_rgba() -> Vec<u8> {
    let n = TEX_DIM as usize;
    let mut data = vec![0u8; n * n * 4];
    for y in 0..n {
        for x in 0..n {
            let i = (y * n + x) * 4;
            let xf = x as f32;
            let yf = y as f32;
            let fine = fbm(xf / 16.0, yf / 16.0, 4, 16.0) * 0.7 + hash2(xf, yf) * 0.3;
            let med = fbm(xf / 64.0 + 3.1, yf / 64.0 + 7.7, 5, 4.0);
            let st = fbm(xf / 6.0 + 11.0, yf / 128.0, 3, 42.6667) * 0.6
                + fbm(xf / 32.0, yf / 32.0 + 5.0, 3, 8.0) * 0.4;
            data[i] = (fine * 255.0).clamp(0.0, 255.0) as u8;
            data[i + 1] = ((med - 0.5) * 1.6 * 255.0 + 128.0).clamp(0.0, 255.0) as u8;
            data[i + 2] = (st * 255.0).clamp(0.0, 255.0) as u8;
            data[i + 3] = 255;
        }
    }
    data
}

/// Generate the 256x256 RGBA8 sensor grain texture.
pub fn build_grain_rgba(seed: u32) -> Vec<u8> {
    let n = TEX_DIM as usize;
    let mut rng = SeedRng::new(seed);
    let mut data = vec![0u8; n * n * 4];
    for i in 0..(n * n) {
        data[i * 4] = (rng.next_f32() * 255.0) as u8;
        data[i * 4 + 1] = (rng.next_f32() * 255.0) as u8;
        data[i * 4 + 2] = (hash2(0.0, (i / n) as f32) * 255.0) as u8;
        data[i * 4 + 3] = 255;
    }
    data
}
