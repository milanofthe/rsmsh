//! Analysis-ready cell-complex view of a mesh.
//!
//! The solver-agnostic, dimension-uniform derivation of a mesh's 0/1/2/3-cell
//! incidence and per-element geometry -- the connectivity downstream FEM/FVM
//! solvers otherwise rebuild from scratch. 2D and 3D run through the same code:
//! a triangle mesh's *topology* is identical whether it is planar or
//! embedded in 3D (a surface); only *geometry* is coordinate-aware.
//!
//! This crate is basis-free. RWG / Nédélec DOF maps and quadrature layer on top.
//!
//! ```
//! use rsmsh_topo::{TetTopology, Tets};
//! // one tet -> 6 edges, 4 faces, every face on the boundary
//! let topo = TetTopology::build(&Tets { tets: &[[0, 1, 2, 3]], n_verts: 4 });
//! assert_eq!(topo.edges.len(), 6);
//! assert_eq!(topo.faces.len(), 4);
//! ```

pub mod convention;
pub mod csr;
pub mod foam;
mod source;
mod tet;
mod tri;

#[cfg(feature = "mesher")]
mod classes;
#[cfg(feature = "mesher")]
pub mod export;
#[cfg(feature = "mesher")]
pub mod mesher;

pub use convention::{
    canonical_edge, face_perm, sort3_sign, FACE_PERMS, NONE, TET10_EDGES, TET_EDGE_LOCAL,
    TET_FACE_LOCAL, TRI_EDGE_LOCAL,
};
pub use csr::Csr;
pub use source::{TetSource, Tets, TriSource, Tris};
pub use tet::{TetGeometry, TetTopology};
pub use tri::{TriGeometry, TriTopology};

#[cfg(feature = "mesher")]
pub use classes::{Classification, TriClassification};

struct EdgeIndex {
    ids: rustc_hash::FxHashMap<[u32; 2], u32>,
    edges: Vec<[u32; 2]>,
}

impl EdgeIndex {
    fn with_capacity(capacity: usize) -> Self {
        Self {
            ids: rustc_hash::FxHashMap::with_capacity_and_hasher(capacity, Default::default()),
            edges: Vec::with_capacity(capacity),
        }
    }

    fn insert<const N: usize>(
        &mut self,
        vertices: &[u32],
        local: [[usize; 2]; N],
    ) -> ([u32; N], [i8; N]) {
        let mut signs = [0; N];
        let ids = std::array::from_fn(|k| {
            let [a, b] = local[k];
            let (edge, sign) = canonical_edge(vertices[a], vertices[b]);
            signs[k] = sign;
            *self.ids.entry(edge).or_insert_with(|| {
                self.edges.push(edge);
                (self.edges.len() - 1) as u32
            })
        });
        (ids, signs)
    }
}

/// Per edge its length and midpoint, for the surface and volume builders.
pub(crate) fn edge_geom(
    edges: &[[u32; 2]],
    coords: &[rsmsh_exact::vector::V3],
) -> (Vec<f64>, Vec<rsmsh_exact::vector::V3>) {
    use rsmsh_exact::vector::{dist, mid};
    edges
        .iter()
        .map(|&[a, b]| {
            let (pa, pb) = (coords[a as usize], coords[b as usize]);
            (dist(pa, pb), mid(pa, pb))
        })
        .unzip()
}
