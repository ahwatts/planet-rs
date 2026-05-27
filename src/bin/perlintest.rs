use std::io::{BufWriter, Cursor, Write, stdout};

use cgmath::num_traits::NumCast;
use image::{GrayImage, Luma};
use planet_rs::noise::PerlinNoise3d;

fn main() {
    let width = 1000;
    let height = 1000;
    let mut image = GrayImage::new(width, height);
    let n = PerlinNoise3d::<f32>::new();

    for (i, j, p) in image.enumerate_pixels_mut() {
        // j = height - j;
        let x = (((i as f32) / (width as f32)) - 0.5) * 16.0;
        let y = (((j as f32) / (height as f32)) - 0.5) * 16.0;
        let noiseval1 = n.noise(x, y, 0.0);
        if noiseval1 < -1.0 || noiseval1 >= 1.0 {
            eprintln!("x = {} y = {} noiseval1 = {}", x, y, noiseval1);
        }
        let noiseval2 = ((noiseval1 + 1.0) / 2.0).clamp(0.0, 1.0);
        let pixel = Luma([NumCast::from(noiseval2 * 255.0).unwrap_or_else(|| {
            panic!(
                "x = {} y = {} noiseval1 = {} noiseval2 = {}",
                x, y, noiseval1, noiseval2
            );
        })]);
        *p = pixel;
    }

    let mut writer = BufWriter::new(Cursor::new(Vec::new()));
    image
        .write_to(&mut writer, image::ImageFormat::Png)
        .expect("Unable to write image");
    let out = writer
        .into_inner()
        .map(|c| c.into_inner())
        .expect("Unable to extract memory buffer");

    stdout()
        .write_all(out.as_slice())
        .expect("Failed to write image to stdout");
}
