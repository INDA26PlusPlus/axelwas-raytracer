use super::*;

#[test]
fn dot_product_1() {
    let x = Vec3 {
        x: 1.0,
        y: 2.0,
        z: 1.0
    };
    let y = Vec3 {
        x: 2.0,
        y: -1.0,
        z: 0.0
    };

    assert_eq!(x.dot(&y), 0.0)
}

#[test]
fn dot_product_2() {
    let x = Vec3 {
        x: 1.0,
        y: 6.0,
        z: 7.0
    };
    let y = Vec3 {
        x: 2.0,
        y: -1.0,
        z: 5.0
    };

    assert_eq!(x.dot(&y), 2.0 - 6.0 + 35.0);
}

#[test]
fn cross_product_1() {
    let a = Vec3 { x: 1.0, y: 0.0, z: 0.0 };
    let b = Vec3 { x: 0.0, y: 1.0, z: 0.0 };

    assert!(a.cross_product(&b) == Vec3 { x: 0.0, y: 0.0, z: 1.0 });
}

#[test]
fn cross_product_2() {
    let a = Vec3 { x: 1.0, y: 2.0, z: 1.0 };
    let b = Vec3 { x: 2.0, y: -1.0, z: 0.0};

    assert!(a.cross_product(&b) == Vec3 { x: 1.0, y: 2.0, z: -5.0 });
}

#[test]
fn cross_product_3() {
    let a = Vec3 { x: 3.0, y: -1.0, z: 2.0 };
    let b = Vec3 { x: 1.0, y: 4.0, z: -2.0};

    assert_eq!(a.cross_product(&b), Vec3 { x: -6.0, y: 8.0, z: 13.0 });
}