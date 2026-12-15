use rsmsh::{rspool, shapes::Cuboid, Geometry, MeshOptions, SurfaceOptions};
use std::sync::Arc;

#[test]
fn the_worker_count_preserves_the_mesh_and_its_interfaces() {
    let generate = || {
        let mut g = Geometry::new(Some(0.5));
        g.add(Cuboid::new([2.0, 2.0, 2.0])).unwrap();
        g.add(Cuboid::new([1.0, 1.0, 1.0])).unwrap();
        let m = g.mesh(&MeshOptions::default()).unwrap();
        let s = g.surface_mesh(&SurfaceOptions::default()).unwrap();
        (m, s)
    };
    let (a, sa) = generate();
    let pool = Arc::new(rspool::Workers::new(2).unwrap());
    let (b, sb) = rspool::install(pool, generate);
    assert_eq!(a.points, b.points);
    assert_eq!(a.tets, b.tets);
    assert_eq!(a.tet_regions, b.tet_regions);
    assert_eq!(sa.points, sb.points);
    for (left, right) in [(&a.faces, &b.faces), (&sa.faces, &sb.faces)] {
        assert!(!left.is_empty());
        assert_eq!(left.len(), right.len());
        for (x, y) in left.iter().zip(right) {
            assert_eq!(x.tri, y.tri);
            assert_eq!(x.regions, y.regions);
            assert_eq!(x.face_tag, y.face_tag);
            assert_eq!(x.patch, y.patch);
            assert_eq!(x.surface, y.surface);
        }
    }
}
