use std::{thread, time::Duration};

use minifb::{Key, Window, WindowOptions};

mod raytracer;

use raytracer::*;

const WIDTH: usize = 1280;
const HEIGHT: usize = 720;

fn main() {
    let mut buffer = vec![0u32; WIDTH * HEIGHT];
    let mut window = Window::new(
        "Pixel Canvas",
        WIDTH,
        HEIGHT,
        WindowOptions::default(),
    )
    .expect("Failed to create window");

    raytracer::raytrace(&mut buffer);
    
    while window.is_open() && !window.is_key_down(Key::Escape) {
        for y in 0..HEIGHT {
            for x in 0..WIDTH {
                let c = Color {
                    red: x as f64 / WIDTH as f64,
                    green: y as f64 / HEIGHT as f64,
                    blue: 0.5
                };
                // 0x00RRGGBB
                // buffer[y * WIDTH + x] = c.into();
            }
        }

        thread::sleep(Duration::from_millis(1));

        window
            .update_with_buffer(&buffer, WIDTH, HEIGHT)
            .expect("Failed to update buffer");
    }
}