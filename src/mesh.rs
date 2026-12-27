use crate::math::Vec3;

/// A minimal mesh: vertices + edges (wireframe-first for performance and simplicity).
#[derive(Clone, Debug)]
pub struct Mesh {
    pub name: String,
    pub vertices: Vec<Vec3>,
    pub edges: Vec<(u32, u32)>,
}

impl Mesh {
    pub fn cube(name: &str, size: f32) -> Self {
        let s = size * 0.5;
        let vertices = vec![
            Vec3::new(-s, -s, -s), // 0
            Vec3::new(s, -s, -s),  // 1
            Vec3::new(s, s, -s),   // 2
            Vec3::new(-s, s, -s),  // 3
            Vec3::new(-s, -s, s),  // 4
            Vec3::new(s, -s, s),   // 5
            Vec3::new(s, s, s),    // 6
            Vec3::new(-s, s, s),   // 7
        ];
        let edges = vec![
            (0, 1), (1, 2), (2, 3), (3, 0), // back
            (4, 5), (5, 6), (6, 7), (7, 4), // front
            (0, 4), (1, 5), (2, 6), (3, 7), // sides
        ];
        Self {
            name: name.to_string(),
            vertices,
            edges,
        }
    }

    pub fn plane(name: &str, size: f32) -> Self {
        let s = size * 0.5;
        let vertices = vec![
            Vec3::new(-s, 0.0, -s),
            Vec3::new(s, 0.0, -s),
            Vec3::new(s, 0.0, s),
            Vec3::new(-s, 0.0, s),
        ];
        let edges = vec![(0, 1), (1, 2), (2, 3), (3, 0), (0, 2), (1, 3)];
        Self {
            name: name.to_string(),
            vertices,
            edges,
        }
    }
}
