use std::{ops::{Add, Mul, Sub}};

use crate::{HEIGHT, WIDTH};

#[derive(Debug, Clone, Copy, PartialEq)]
struct Vec3 {
    x: f64,
    y: f64,
    z: f64
}

impl Mul<f64> for Vec3 {
    type Output = Vec3;

    fn mul(self, rhs: f64) -> Self::Output {
        Vec3 {
            x: self.x * rhs,
            y: self.y * rhs,
            z: self.z * rhs,
        }
    }
}

impl Sub<Vec3> for Vec3 {
    type Output = Vec3;

    fn sub(self, rhs: Vec3) -> Self::Output {
        Self {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
            z: self.z - rhs.z
        }
    }
}

impl Add<Vec3> for Vec3 {
    type Output = Vec3;

    fn add(self, rhs: Vec3) -> Self::Output {
        Self {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
            z: self.z + rhs.z
        }
    }
}

impl Vec3 {
    fn dot(&self, rhs: &Self) -> f64 {
        return self.x * rhs.x + self.y * rhs.y + self.z * rhs.z;
    }

    fn cross_product(&self, rhs: &Self) -> Self {
        return Self {
            x: self.y * rhs.z - self.z * rhs.y,
            y: self.z * rhs.x - self.x * rhs.z,
            z: self.x * rhs.y - self.y * rhs.x
        }
    }
}

const UP: Vec3 = Vec3 {
    x: 0.0,
    y: 0.0,
    z: 1.0
};

#[derive(Debug, Clone, Copy)]
struct Ray {
    origin: Vec3,
    direction: Vec3
}

#[derive(Debug, Clone, Copy)]
struct Plane {
    normal: Vec3,
    point: Vec3
}

trait Intersect {
    fn intersect(&self, ray: &Ray) -> f64;
}

impl Intersect for Plane {
    fn intersect(&self, ray: &Ray) -> f64 {
        return ((ray.origin - self.point).dot(&self.normal)) / (ray.direction.dot(&self.normal));
    }
}

#[derive(Debug, Clone, Copy)]
struct Camera {
    position: Vec3,
    direction_normalized: Vec3,
    width: f64,
    height: f64,
    fov: f64
}

impl Camera {
    fn ray_for_pixel(&self, x: f64, y: f64) -> Vec3 {
        let angle_per_pixel = self.fov / self.width;
        let distance_from_middle_x = x - (self.width / 2.0);
        let distance_from_middle_y = y - (self.height / 2.0);

        let angle_x = distance_from_middle_x * angle_per_pixel;
        let angle_y = distance_from_middle_y * angle_per_pixel;

        // dbg!(angle_y);

        let distance_x = angle_x.tan();
        let distance_y = angle_y.tan();

        let right_vec = self.direction_normalized.cross_product(&UP);
        let up_vec = right_vec.cross_product(&self.direction_normalized); 

        self.direction_normalized + (right_vec * distance_x) + (up_vec * distance_y)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Color {
    pub red: f64,
    pub green: f64,
    pub blue: f64
}

impl Into<u32> for Color {
    fn into(self) -> u32 {
        let r = (self.red * 255.0) as u32;
        let g = (self.green * 255.0) as u32;
        let b = (self.blue * 255.0) as u32;
        // 0x00RRGGBB
        return (r << 16) | (g << 8) | b;
    }
}


fn construct() -> Vec<Plane> {
    vec![Plane {
        normal: Vec3 {
            x: 0.0,
            y: 0.0,
            z: 1.0
        },
        point: Vec3 { x: 0.0, y: 0.0, z: 0.0 }
    }]
}

fn do_pixel(world: &Vec<impl Intersect>, camera: Camera, direction: Vec3) -> Color {
    let mut min_distance = f64::INFINITY;
    
    for obj in world {
        let distance = obj.intersect(&Ray {
            origin: camera.position,
            direction
        });

        if distance < 0.0 {
            continue;
        }

        min_distance = f64::min(min_distance, distance);
    }

    if min_distance.is_infinite() {
        return Color { red: 0.8, green: 0.8, blue: 1.0 }
    }

    let bright = f64::min(0.5, 1.0 / min_distance) / 0.5; 

    Color { red: bright, green: bright, blue: bright }
}

// do one round, parent can average
pub fn raytrace(buffer: &mut [u32]) {
    let world = construct();
    let camera = Camera {
        position: UP * 1.0,
        direction_normalized: Vec3 { x: 1.0, y: 0.0, z: 0.0 },
        width: WIDTH as f64,
        height: HEIGHT as f64,
        fov: std::f64::consts::FRAC_PI_4
    };

    for x in 0..WIDTH {
        for y in 0..HEIGHT {
            let direction = camera.ray_for_pixel(x as f64, y as f64);
            let color = do_pixel(&world, camera, direction);

            buffer[y * WIDTH + x] = color.into();

        }
    }

}

#[cfg(test)]
mod tests;