use crate::math::{Mat4, Vec3};
use crate::mesh::Mesh;

pub struct Framebuffer {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<u32>,
}

impl Framebuffer {
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            pixels: vec![0xFF10_1014; width * height],
        }
    }

    pub fn clear(&mut self, color: u32) {
        self.pixels.fill(color);
    }

    #[inline]
    pub fn put_pixel(&mut self, x: i32, y: i32, color: u32) {
        if x < 0 || y < 0 {
            return;
        }
        let (x, y) = (x as usize, y as usize);
        if x >= self.width || y >= self.height {
            return;
        }
        self.pixels[y * self.width + x] = color;
    }

    /// Bresenham line drawing - cheap and predictable.
    pub fn draw_line(&mut self, mut x0: i32, mut y0: i32, x1: i32, y1: i32, color: u32) {
        let dx = (x1 - x0).abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let dy = -(y1 - y0).abs();
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut err = dx + dy;

        loop {
            self.put_pixel(x0, y0, color);
            if x0 == x1 && y0 == y1 {
                break;
            }
            let e2 = 2 * err;
            if e2 >= dy {
                err += dy;
                x0 += sx;
            }
            if e2 <= dx {
                err += dx;
                y0 += sy;
            }
        }
    }
}

pub struct Camera {
    pub position: Vec3,
    pub target: Vec3,
    pub up: Vec3,
    pub fov_y: f32,
    pub near: f32,
    pub far: f32,
}

impl Camera {
    pub fn look_at(position: Vec3, target: Vec3) -> Self {
        Self {
            position,
            target,
            up: Vec3::new(0.0, 1.0, 0.0),
            fov_y: 60.0_f32.to_radians(),
            near: 0.1,
            far: 100.0,
        }
    }

    pub fn view_matrix(&self) -> Mat4 {
        let forward = (self.target - self.position).normalized();
        let right = forward.cross(self.up).normalized();
        let up = right.cross(forward);

        // Column-major style view built manually into our row layout.
        let mut m = Mat4::identity();
        m.m[0][0] = right.x;
        m.m[0][1] = right.y;
        m.m[0][2] = right.z;
        m.m[1][0] = up.x;
        m.m[1][1] = up.y;
        m.m[1][2] = up.z;
        m.m[2][0] = -forward.x;
        m.m[2][1] = -forward.y;
        m.m[2][2] = -forward.z;
        m.m[0][3] = -right.dot(self.position);
        m.m[1][3] = -up.dot(self.position);
        m.m[2][3] = forward.dot(self.position);
        m
    }
}

pub fn render_wireframe(
    fb: &mut Framebuffer,
    camera: &Camera,
    mesh: &Mesh,
    model: Mat4,
    color: u32,
) {
    let aspect = fb.width as f32 / fb.height as f32;
    let proj = Mat4::perspective(camera.fov_y, aspect, camera.near, camera.far);
    let view = camera.view_matrix();
    let mvp = proj.mul_mat(view).mul_mat(model);

    let half_w = fb.width as f32 * 0.5;
    let half_h = fb.height as f32 * 0.5;

    // Project vertices to screen space.
    let mut projected: Vec<Option<(i32, i32)>> = Vec::with_capacity(mesh.vertices.len());
    for &v in &mesh.vertices {
        let (clip, w) = mvp.transform_point(v);
        if w <= camera.near {
            projected.push(None);
            continue;
        }
        let ndc = Vec3::new(clip.x / w, clip.y / w, clip.z / w);
        let sx = (ndc.x * half_w + half_w) as i32;
        let sy = (-ndc.y * half_h + half_h) as i32; // y up in world, down in screen
        projected.push(Some((sx, sy)));
    }

    for &(a, b) in &mesh.edges {
        if let (Some(pa), Some(pb)) = (projected[a as usize], projected[b as usize]) {
            fb.draw_line(pa.0, pa.1, pb.0, pb.1, color);
        }
    }
}

pub fn draw_grid(fb: &mut Framebuffer, camera: &Camera, size: i32, step: f32, color: u32) {
    let aspect = fb.width as f32 / fb.height as f32;
    let proj = Mat4::perspective(camera.fov_y, aspect, camera.near, camera.far);
    let view = camera.view_matrix();
    let vp = proj.mul_mat(view);
    let half_w = fb.width as f32 * 0.5;
    let half_h = fb.height as f32 * 0.5;

    let project = |v: Vec3| -> Option<(i32, i32)> {
        let (clip, w) = vp.transform_point(v);
        if w <= camera.near {
            return None;
        }
        let ndc = Vec3::new(clip.x / w, clip.y / w, clip.z / w);
        Some(((ndc.x * half_w + half_w) as i32, (-ndc.y * half_h + half_h) as i32))
    };

    let extent = size as f32 * step;
    let mut i = -size;
    while i <= size {
        let p = i as f32 * step;
        let a = project(Vec3::new(-extent, 0.0, p));
        let b = project(Vec3::new(extent, 0.0, p));
        if let (Some(a), Some(b)) = (a, b) {
            fb.draw_line(a.0, a.1, b.0, b.1, color);
        }
        let a = project(Vec3::new(p, 0.0, -extent));
        let b = project(Vec3::new(p, 0.0, extent));
        if let (Some(a), Some(b)) = (a, b) {
            fb.draw_line(a.0, a.1, b.0, b.1, color);
        }
        i += 1;
    }
}
