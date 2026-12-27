#![allow(dead_code)]

mod math;
mod mesh;
mod renderer;

use math::{Mat4, Vec3};
use mesh::Mesh;
use minifb::{Key, Window, WindowOptions};
use renderer::{draw_grid, render_wireframe, Camera, Framebuffer};
use std::time::Instant;

const WIDTH: usize = 1280;
const HEIGHT: usize = 720;

fn main() {
    let mut window = Window::new(
        "BBS - Blender but small",
        WIDTH,
        HEIGHT,
        WindowOptions {
            resize: true,
            ..WindowOptions::default()
        },
    )
    .expect("failed to create window");

    // Cap update rate loosely; we still render as fast as possible.
    window.set_target_fps(120);

    let mut fb = Framebuffer::new(WIDTH, HEIGHT);
    let cube = Mesh::cube("Cube", 2.0);
    let mut camera = Camera::look_at(Vec3::new(4.5, 3.5, 5.5), Vec3::new(0.0, 0.5, 0.0));

    let mut angle: f32 = 0.0;
    let mut last = Instant::now();
    let mut frames: u32 = 0;
    let mut fps_timer = Instant::now();
    let mut fps: u32 = 0;

    while window.is_open() && !window.is_key_down(Key::Escape) {
        let now = Instant::now();
        let dt = (now - last).as_secs_f32().min(0.1);
        last = now;

        // Simple camera orbit controls (arrow keys) to keep the MVP interactive.
        let orbit_speed = 1.5 * dt;
        if window.is_key_down(Key::Left) {
            angle -= orbit_speed;
        }
        if window.is_key_down(Key::Right) {
            angle += orbit_speed;
        }
        let radius = 7.0;
        camera.position = Vec3::new(angle.cos() * radius, 3.5, angle.sin() * radius);
        camera.target = Vec3::new(0.0, 0.5, 0.0);

        // Resize handling.
        let (w, h) = window.get_size();
        if w != fb.width || h != fb.height {
            if w > 0 && h > 0 {
                fb = Framebuffer::new(w, h);
            }
        }

        fb.clear(0x0011_141A);

        // Grid (floor) for spatial reference.
        draw_grid(&mut fb, &camera, 10, 1.0, 0x002A_333D);

        // Draw the cube.
        let model = Mat4::translation(Vec3::new(0.0, 1.0, 0.0));
        render_wireframe(&mut fb, &camera, &cube, model, 0x00FF_8A3D);

        // Simple axis indicator at origin.
        let origin = Vec3::new(0.0, 0.0, 0.0);
        let axis_len = 1.5;
        let axes = Mesh {
            name: "Axes".to_string(),
            vertices: vec![
                origin,
                Vec3::new(axis_len, 0.0, 0.0),
                Vec3::new(0.0, axis_len, 0.0),
                Vec3::new(0.0, 0.0, axis_len),
            ],
            edges: vec![(0, 1), (0, 2), (0, 3)],
        };
        // Draw axes individually by color using tiny meshes.
        let x_axis = Mesh { name: "X".into(), vertices: vec![origin, Vec3::new(axis_len,0.0,0.0)], edges: vec![(0,1)] };
        let y_axis = Mesh { name: "Y".into(), vertices: vec![origin, Vec3::new(0.0,axis_len,0.0)], edges: vec![(0,1)] };
        let z_axis = Mesh { name: "Z".into(), vertices: vec![origin, Vec3::new(0.0,0.0,axis_len)], edges: vec![(0,1)] };
        render_wireframe(&mut fb, &camera, &x_axis, Mat4::identity(), 0x00E0_5A5A);
        render_wireframe(&mut fb, &camera, &y_axis, Mat4::identity(), 0x0078_D06A);
        render_wireframe(&mut fb, &camera, &z_axis, Mat4::identity(), 0x005A_A0E0);
        let _ = axes; // kept structure clear; axes drawn above.

        window
            .update_with_buffer(&fb.pixels, fb.width, fb.height)
            .expect("failed to update window buffer");

        frames += 1;
        if fps_timer.elapsed().as_secs_f32() >= 1.0 {
            fps = frames;
            frames = 0;
            fps_timer = Instant::now();
            window.set_title(&format!("BBS - Blender but small | {} FPS | arrows: orbit | ESC: quit", fps));
        }
    }

    // Avoid unused warning in some configurations.
    let _ = fps;
}
