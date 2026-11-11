use std::fs::File;
use std::cmp::{max};
use std::io::{self, Write};

#[derive(Copy, Clone, Debug)]
struct Color {
	r: u8,
	g: u8,
	b: u8,
}

struct Framebuffer {
	width: usize,
	height: usize,
	pixels: Vec<Color>,
}

impl Framebuffer {
	fn new(width: usize, height: usize) -> Framebuffer {
		Framebuffer {
			width: width,
			height: height,
			pixels: vec![ Color { r: 0, g: 0, b: 0, };
				width * height
			],
		}
	}

	fn set_pixel(&mut self, x: usize, y: usize, color: Color) {		
		if x >= self.width || y >= self.height {
			return;
		}
		
		let pixel_coord: usize = y * self.width + x; 
		self.pixels[pixel_coord] = color;
	}

	fn set_pixel_signed(&mut self, x: i32, y: i32, color: Color) {
	    if x < 0 || y < 0 {
   			return;
   		}

    	self.set_pixel(x as usize, y as usize, color);
	}

	fn fill_rect(
			&mut self,
			x: usize,
			y: usize,
			width: usize,
			height: usize,
			color: Color,
	) {
		for i in 0..width {
			for j in 0..height {
				self.set_pixel(x + i, y + j, color);
			}
		}
	}

	fn draw_line(
		&mut self,
		x0: i32,
		y0: i32,
		x1: i32,
		y1: i32,
		color: Color
	) {
		let dx: i32 = x1 - x0;
		let dy: i32 = y1 - y0;
	
		let steps: i32 = max(dx.abs(), dy.abs());
		
		if steps == 0 {
			self.set_pixel_signed(x0, y0, color);
			return;
		}

		let x_inc = dx as f32 / steps as f32;
		let y_inc = dy as f32 / steps as f32;

		let mut x = x0 as f32;
		let mut y = y0 as f32;

		for _ in 0..=steps {
			self.set_pixel_signed(x.round() as i32, y.round() as i32, color);
		
			x += x_inc;
			y += y_inc;
		}
	}

	fn draw_triangle(
		&mut self,
		a: (i32, i32),
		b: (i32, i32),
		c: (i32, i32),
		color: Color,
	) {
		self.draw_line(a.0, a.1, b.0, b.1, color);
		self.draw_line(b.0, b.1, c.0, c.1, color);
		self.draw_line(c.0, c.1, a.0, a.1, color);
	}

	fn fill_triangle(
		&mut self,
		a: (i32, i32),
		b: (i32, i32),
		c: (i32, i32),
		color: Color,
	) {

		let min_x = a.0.min(b.0).min(c.0);
		let max_x = a.0.max(b.0).max(c.0);

		let min_y = a.1.min(b.1).min(c.1);
		let max_y = a.1.max(b.1).max(c.1);

		for y in min_y..=max_y {
			for x in min_x..=max_x {
				let p = (x, y);

				let e0 = edge_function(a, b, p);
				let e1 = edge_function(b, c, p);
				let e2 = edge_function(c, a, p);

				let all_positive = e0 >= 0 && e1 >= 0 && e2 >= 0;
				let all_negative = e0 <= 0 && e1 <= 0 && e2 <= 0;

				if all_positive || all_negative {
					self.set_pixel_signed(p.0, p.1, color);
				}
			}
		}
	}
}

fn edge_function(
    a: (i32, i32),
    b: (i32, i32),
    p: (i32, i32),
) -> i64 {
    let ax = i64::from(a.0);
    let ay = i64::from(a.1);

    let bx = i64::from(b.0);
    let by = i64::from(b.1);

    let px = i64::from(p.0);
    let py = i64::from(p.1);

    (px - ax) * (by - ay) - (py - ay) * (bx - ax)
}

fn save_ppm(fb: &Framebuffer, path: &str) -> io::Result<()> {
    let mut file = File::create(path)?;

    write!(
        file,
        "P6\n{} {}\n255\n",
        fb.width,
        fb.height
    )?;

    for pixel in &fb.pixels {
        file.write_all(&[pixel.r, pixel.g, pixel.b])?;
    }

    Ok(())
}

fn main() -> std::io::Result<()> {
    let mut fb = Framebuffer::new(256, 256);
    let green = Color {
        r: 50,
        g: 255,
        b: 120,
    };

fb.fill_triangle(
    (128, 30),
    (40, 210),
    (220, 210),
	green,
);

    save_ppm(&fb, "triangle.ppm")?;

    Ok(())
}


// #[derive(Debug, Copy, Clone)]
// struct Vec3 {
// 	x: f32,
// 	y: f32,
// 	z: f32,
// }

// use std::ops::{Add, Sub};


// impl Vec3 {
// 	fn new(x: f32, y: f32, z: f32) -> Vec3 {
// 		Vec3 { 
// 			x: x,
// 			y: y,
// 			z: z, 
// 		}
// 	}

// 	fn length(&self) -> f32 {

// 		let radicand: f32 = self.x * self.x + self.y * self.y + self.z * self.z;
// 		return radicand.sqrt();
// 	}

// 	fn normalized(&self) -> Self {
// 		let len = self.length();
// 		if len == 0.0 {
// 			return Vec3::new(0.0, 0.0, 0.0);
// 		} else {
// 			return Vec3::new(
// 				self.x / len,
// 				self.y / len,
// 				self.z / len
// 			);
// 		}
// 	}

// 	fn dot(&self, other: &Self) -> f32 {
// 		return self.x * other.x + self.y * other.y + self.z * other.z;
// 	}

// 	fn cross(&self, other: &Self) -> Self {
// 		Vec3::new(
// 			self.y * other.z - self.z * other.y,
// 			self.z * other.x - self.x * other.z,
// 			self.x * other.y - self.y * other.x,
// 		)
// 	}

// }

// impl Add for Vec3 {
// 	type Output = Vec3;

// 	fn add(self, other: Self) -> Vec3 {
// 		Vec3::new(
// 		self.x + other.x,
// 		self.y + other.y,
// 		self.z + other.z
// 		)
// 	}
// }

// impl Sub for Vec3 {
// 	type Output = Vec3;

// 	fn sub(self, other: Self) -> Vec3 {
// 		Vec3::new(
// 		self.x - other.x,
// 		self.y - other.y,
// 		self.z - other.z
// 		)
// 	}
// }

// fn main() {
//     let x = Vec3::new(1.0, 0.0, 0.0);
//     let y = Vec3::new(0.0, 1.0, 0.0);

//     println!("X cross Y: {:?}", x.cross(&y));
//     println!("Y cross X: {:?}", y.cross(&x));

//     let a = Vec3::new(0.0, 1.0, 0.0);
//     let b = Vec3::new(-1.0, -1.0, 0.0);
//     let c = Vec3::new(1.0, -1.0, 0.0);

//     let edge1 = b - a;
//     let edge2 = c - a;

//     let normal = edge1.cross(&edge2).normalized();

//     println!("Triangle normal: {:?}", normal);

// 	println!("Normal dot edge1: {}", normal.dot(&edge1));
// 	println!("Normal dot edge2: {}", normal.dot(&edge2));
// }