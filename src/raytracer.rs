use std::{collections::vec_deque, ops::{Mul, Sub}};

use crate::{HEIGHT, WIDTH};

#[derive(Debug, Clone, Copy)]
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

impl Vec3 {
    fn dot(&self, rhs: &Self) -> f64 {
        return self.x * rhs.x + self.y * rhs.y + self.z * rhs.z;
    }
}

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

// do one round, parent can average
fn raytrace(buffer: &mut [u32]) {
    let world = construct();


}