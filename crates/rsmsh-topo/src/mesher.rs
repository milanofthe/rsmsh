//! The mesher supplies cell indices and face tags to the topology builders.

use crate::source::{TetSource, TriSource};
use rsmsh_tet::{SurfaceMesh, TetMesh};

impl TetSource for TetMesh {
    fn n_verts(&self) -> usize {
        self.points.len()
    }
    fn n_tets(&self) -> usize {
        self.tets.len()
    }
    fn tet(&self, i: usize) -> [u32; 4] {
        self.tets[i].map(|v| v as u32)
    }
}

impl TriSource for SurfaceMesh {
    fn n_verts(&self) -> usize {
        self.points.len()
    }
    fn n_tris(&self) -> usize {
        self.faces.len()
    }
    fn tri(&self, i: usize) -> [u32; 3] {
        self.faces[i].tri.map(|v| v as u32)
    }
    fn tri_tag(&self, i: usize) -> i64 {
        self.faces[i].face_tag.0 as i64
    }
}

/// The boundary surface of a tet mesh as a triangle source (its tagged faces).
impl TriSource for TetMesh {
    fn n_verts(&self) -> usize {
        self.points.len()
    }
    fn n_tris(&self) -> usize {
        self.faces.len()
    }
    fn tri(&self, i: usize) -> [u32; 3] {
        self.faces[i].tri.map(|v| v as u32)
    }
    fn tri_tag(&self, i: usize) -> i64 {
        self.faces[i].face_tag.0 as i64
    }
}
