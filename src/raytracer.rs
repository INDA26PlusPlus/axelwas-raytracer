use std::ops::{Add, Div, Mul, Sub};

use rand::RngExt;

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


impl Div<f64> for Vec3 {
    type Output = Vec3;

    fn div(self, rhs: f64) -> Self::Output {
        Vec3 {
            x: self.x / rhs,
            y: self.y / rhs,
            z: self.z / rhs,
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

    fn value(&self) -> f64 {
        (self.x * self.x + self.y * self.y + self.z * self.z).sqrt()
    }

    fn normalize(self) -> Self {
        self / self.value()
    }

    fn random_in_sphere(radius: f64) -> Vec3 {
        let mut rng = rand::rng();
        let mut x;
        let mut y;
        let mut z;

        loop {
            x = rng.random_range(-radius..radius);
            y = rng.random_range(-radius..radius);
            z = rng.random_range(-radius..radius);

            if ( Vec3 {x, y, z}.value() < radius) {
                break;
            }
        } 

        Vec3 { x, y, z }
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

    fn normal(&self, point_on: Vec3) -> Vec3;
}

impl Intersect for Plane {
    fn intersect(&self, ray: &Ray) -> f64 {
        return ((ray.origin - self.point).dot(&self.normal)) / (ray.direction.dot(&self.normal));
    }
    fn normal(&self, _point_on: Vec3) -> Vec3 {
        self.normal
    }
}

struct Sphere {
    radius: f64,
    point: Vec3
}

impl Intersect for Sphere {
    fn intersect(&self, ray: &Ray) -> f64 {
        let co = self.point - ray.origin;
        let c = co.dot(&co) - self.radius * self.radius;
        let b = -2.0 * ray.direction.dot(&co);
        let a = ray.direction.dot(&ray.direction);

        let sq_root = ((b * b) - (4.0 * a * c)) / (2.0 * a);
        if sq_root < 0.0 {
            return f64::INFINITY;
        }
        let main = (-b) / (2.0 * a);

        let root = sq_root.sqrt();

        let first = main + root;
        let second = main - root;

        if second < first {
            if second > 0.0 {
                return second
            }
        }

        if first > 0.0 {
            return first;
        }

        f64::INFINITY
    }
    fn normal(&self, point_on: Vec3) -> Vec3 {
        let normal = point_on - self.point;
        normal / normal.value() // size 1 
    }
}

struct SceneObject {
    shape: Box<dyn Intersect>,
    color: Color,
    reflexivity: f64
}

impl Intersect for SceneObject {
    fn intersect(&self, ray: &Ray) -> f64 {
        self.shape.intersect(ray)
    }

    fn normal(&self, point_on: Vec3) -> Vec3 {
        self.shape.normal(point_on)
    }
}

impl SceneObject {
    fn bounce(&self, color: &mut Color, incoming_ray: Ray) -> Ray {

        let d = self.shape.intersect(&incoming_ray);
        if !d.is_finite() { panic!(); }
        let point_on = incoming_ray.origin + incoming_ray.direction * d;

        let new_color = Color {
            red: color.red * self.color.red,
            green: color.green * self.color.green,
            blue: color.blue * self.color.blue
        };
        *color = new_color;

        let n = self.shape.normal(point_on);

        let mut return_ray;
        if self.reflexivity > 1.0 {
            return_ray = (n + Vec3::random_in_sphere(1.0).normalize()).normalize();
        } else {
            let rray = incoming_ray.direction - (n * (incoming_ray.direction.dot(&n))) * 2.0;
            return_ray = rray + Vec3::random_in_sphere(self.reflexivity);
            return_ray = return_ray / return_ray.value();
        }

        


        Ray {
            origin: point_on + (return_ray * 0.01),
            direction: return_ray
        }
    }
    fn from_shape(shape: impl Intersect + 'static, color: Color, reflexivity: f64) -> Self {
        Self {
            shape: Box::new(shape),
            color,
            reflexivity
        }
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

const WHITE: Color = Color { red: 1.0, green: 1.0, blue: 1.0 };
const BLACK: Color = Color { red: 0.0, green: 0.0, blue: 0.0 };

impl Into<u32> for Color {
    fn into(self) -> u32 {
        let r = (self.red * 255.0) as u32;
        let g = (self.green * 255.0) as u32;
        let b = (self.blue * 255.0) as u32;
        // 0x00RRGGBB
        return (r << 16) | (g << 8) | b;
    }
}


fn construct() -> Vec<SceneObject> {
    let mut ret = vec![SceneObject::from_shape(Plane {
        normal: Vec3 {
            x: 0.0,
            y: 0.0,
            z: 1.0
        },
        point: Vec3 { x: 0.0, y: 0.0, z: 0.0 }
    }, Color { red: 0.4, green: 0.4, blue: 0.4 }, 0.1)];

    let mut rng = rand::rng();
    for _ in 0..10 {
        ret.push(
            SceneObject::from_shape(Sphere {
                radius: rng.random_range(0.1..1.0),
                point: Vec3 { x: rng.random_range(10.0..20.0), y: rng.random_range(-5.0..5.0), z: rng.random_range(1.0..2.0) }
            }, Color { red: rng.random_range(0.5..1.0), green: rng.random_range(0.5..1.0), blue: rng.random_range(0.5..1.0) }, rng.random_range(0.01..3.0))
        );
    }

    ret
}

fn find_intersect<'a>(ray: &Ray, world: &'a [SceneObject]) -> Option<(&'a SceneObject, f64)> {
    let mut min_distance = f64::INFINITY;
    let mut ret_obj = None;
    
    for obj in world {
        let distance = obj.intersect(ray);

        if distance < 0.0 {
            continue;
        }

        if min_distance > distance {
            min_distance = distance;
            ret_obj = Some(obj);
        }
    }

    if let Some(r) = ret_obj {
        return Some((r, min_distance));
    }

    None
}

fn do_pixel(world: &[SceneObject], camera: Camera, direction: Vec3) -> Color {


    let mut color = Color { red: 0.9, green: 0.9, blue: 1.0 };

    let mut current_ray = Ray {
        origin: camera.position,
        direction
    };

    for _ in 0..5 {
        let result = find_intersect(&current_ray, world);
        let result = match result {
            None => continue,
            Some(s) => s
        };

        let s = result.0.bounce(&mut color, current_ray);
        current_ray = s;
    }
    
    return color;
}

// do one round, parent can average
pub fn raytrace(buffer: &mut [u32]) {
    let world = construct();

    

    let camera = Camera {
        position: UP * 1.1,
        direction_normalized: Vec3 { x: 1.0, y: 0.0, z: 0.1 } / (1.01_f64).sqrt(),
        width: WIDTH as f64,
        height: HEIGHT as f64,
        fov: std::f64::consts::FRAC_PI_4
    };

    for x in 0..WIDTH {
        for y in 0..HEIGHT {
            let direction = camera.ray_for_pixel(x as f64, y as f64);

            let mut final_color = BLACK;

            const PASSES: i32 = 500;
            for _ in 0..PASSES {
                let color = do_pixel(&world, camera, direction);
                
                final_color.blue += color.blue / PASSES as f64;
                final_color.red += color.red / PASSES as f64;
                final_color.green += color.green / PASSES as f64;
            }

            buffer[y * WIDTH + x] = final_color.into();

        }
    }

}

#[cfg(test)]
mod tests;