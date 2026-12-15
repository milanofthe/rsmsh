# rsmsh

rsmsh generates conforming tetrahedral and surface meshes for finite element
and finite volume solvers. The Rust and Python APIs use the same mesher.

You can build a model from primitives, combine solids with boolean operations
or import STEP, STL and OBJ files. The mesher samples each edge once and
triangulates each face on its surface. Adjacent regions share the triangles
at their interface.

The mesh includes oriented edges and faces, material regions and named sets
for ports and boundary conditions. It also retains the correspondence with
the original geometry for periodic boundaries and second-order elements.
You can export to Gmsh MSH 4.1, VTU, OpenFOAM or CalculiX and Abaqus.

![Cutaways from the validation corpus: boolean difference, two-region via, nested regions, torus, cylinder union, capsule](docs/figures/gallery.png)

![Cutaways of larger models: CAD parts and assemblies read from STEP files, multi-region RF structures and a scan](docs/figures/gallery_cad.png)

More at [mesh.rapidpassives.org](https://mesh.rapidpassives.org).

## Benchmarks

These measurements were taken before the switch to rspool.

**Against gmsh.** Both mesh the same geometries (primitives, booleans,
multi-region assemblies, scans and CAD parts) at the same target size, gmsh
with its default 3D algorithm and OpenCASCADE. Per geometry: the smallest
dihedral angle, the meshing time and the tet count of each.

![rsmsh against gmsh: smallest dihedral angle, meshing time and tet count per geometry](docs/figures/vs_gmsh.svg)

**CAD parts from STEP files.** The NIST test parts, vendor component models
and assemblies, each at a twenty-fifth of its diagonal, gmsh with curvature
sizing down to an eighth of that and a minute per file at most.

![rsmsh against gmsh on STEP files: smallest dihedral angle, meshing time and tet count per file](docs/figures/vs_gmsh_step.svg)

**Validation corpus.** From single primitives to RF assemblies, CAD parts and
vendor component models from STEP files, scans and chip layouts: meshing
time over size, and the smallest dihedral angle of each volume mesh. The
meshes below 10 degrees are stacks of layers far thinner than the size, CAD
parts and vendor models with features far below the size, and sharp
wedges. A geometry the mesher cannot handle stops with a `MeshError` that
says where.

![meshing time over tet count and the smallest dihedral angle per mesh](docs/figures/corpus.svg)

Large models are cut into blocks meshed in parallel. A geometric error
bound (`geom_error`) holds the volume of every region within a share of the
true one, on flat or quadratic elements.

## Rust

```rust
use rsmsh::shapes::{Cuboid, Sheet};
use rsmsh::{FaceFilter, Geometry, MeshOptions, Scope};

let mut g = Geometry::new(Some(1.5));
let air = g.add(Cuboid::new([10.0, 10.0, 13.6]))?;
let sub = g.add_solid(Cuboid::new([10.0, 10.0, 1.6]), Some(0.8), false)?;
g.label_solid(air, "air");
g.label_solid(sub, "substrate");
g.add_sheet(&Sheet::xy(6.0, 6.0, [2.0, 2.0, 1.6]), 1, Some(0.5))?;
g.label_tag(1, "patch");

// a periodic unit cell: the +x side meshed like the -x side, same for y
let side = |n| Scope::surf(Some(FaceFilter::normal(n)));
g.periodic(&side([-1.0, 0.0, 0.0]), &side([1.0, 0.0, 0.0]), None)?;
g.periodic(&side([0.0, -1.0, 0.0]), &side([0.0, 1.0, 0.0]), None)?;
g.name(&Scope::surf(Some(FaceFilter::near([5.0, 5.0, 13.6]))), "port")?;

let mesh = g.mesh(&MeshOptions::default())?;
println!("{}", mesh.report());      // stage timings, worst element, warnings
let sets = mesh.sets();             // cells, faces, edges per name
let view = mesh.view();             // topology, classification, geometry
mesh.write_msh("unit_cell.msh", rsmsh::Order::Linear)?;
```

The [unit cell example](crates/rsmsh/examples/unit_cell.rs) also exports the mesh to VTU.

```bash
cargo run --release -p rsmsh --example unit_cell
```

A CAD part comes in with `g.import_step("part.step", None)?`, one solid per
body of the file, each face on its true surface and each solid named as the
file names its part. `rsmsh::read_step` reads a file once with its unit,
and `g.add_body` adds its bodies one by one.

Sizing is hierarchical. A scope selects regions, geometric faces or
geometric edges (by id, tag, normal, position or the regions they separate),
and `set_maxh_on` and `set_tol_on` size what it selects. On top come a
global size and grading, sizes per solid and per sheet, point size sources,
an element budget and floors. A smallest dihedral angle refines the mesh
where tets stay below it, such as flat tets through a layer far thinner than
the size. Curved geometry takes a chord tolerance or a geometric error: the
volume of every region and the area of every sheet within a given share of
the true ones, on flat or on quadratic elements. The second-order mesh
puts its mid-edge nodes on the true surfaces and curves.

## Parallel execution and profiling

A Rust caller can lend its [rspool](https://github.com/milanofthe/rspool)
workers to the entire meshing call. Without a pool, the call runs on the
current thread.

```rust
use rsmsh::{rspool, MeshOptions};

let pool = rspool::held(4)?;
let mesh = rspool::install(pool, || g.mesh(&MeshOptions::default()))?;
```

The mesh includes stage timings, statistics and events in `mesh.run`.
With the `probe` feature enabled, the same stages appear as scopes in the
caller's [rsprobe](https://github.com/milanofthe/rsprobe) context.
The context also records the worker sections inside each stage.

## Python

From the repository root, with Rust and Python installed, run the following command.

```bash
python -m pip install ./python
```

```python
import rsmsh as rm

g = rm.Geometry(maxh=0.4)
g.box(4, 4, 2)
g.cylinder(radius=0.8, height=2, position=(2, 2, 0), void=True)  # a bore

mesh = g.mesh()
mesh.points        # (n_points, 3) float64
mesh.tets          # (n_tets, 4)   uint64
mesh.tet_regions   # region tag per tet
mesh.topology      # edges, faces, incidence with signs, classification
mesh.sets()        # named cells, faces and edges
```

Python uses the available parallelism by default. Call `rm.set_threads(4)` to use four threads.
See [python/README.md](python/README.md) for the Python API.

## Pipeline

1. **Geometry**: primitives (box, cylinder, sphere, cone, torus, prism,
   sweep, helix, loft), fillets and chamfers, sheets, STEP files (AP203 and
   AP214: planes, quadrics, tori, surfaces of revolution and extrusion and
   B-spline surfaces; assemblies of many bodies, solids with voids) and
   STL/OBJ imports split at creases.
2. **Exact CSG**: an arrangement of the input surfaces with exact predicates
   and no float snapping yields a non-manifold B-rep with exactly conforming
   material interfaces.
3. **Surface mesh**: each edge is sampled once under a gradient-limited
   sizing field, and each face is meshed alone on its edges' samples, in a
   chart of its surface: planes in their own frame, surfaces of revolution
   (cylinders, cones, spheres, tori, revolved profiles) in conformal
   coordinates, extrusions and tubes unrolled, B-spline faces in their
   parameters, mapped so the two directions keep in step. Faces no chart
   takes (scans, B-spline faces whose parameter lines cross at a varying
   slant) are remeshed on their facets, onto their carrier where they have
   one. The faces of a scan smaller than the size join their neighbours.
   Edges a region's Delaunay tetrahedralization lacks are split until it
   has them. Periodic faces are moved copies of their partners.
4. **Volume mesh**: each region is filled by its constrained Delaunay
   tetrahedralization and refined by size. Regions are labelled by
   construction, and a layer far thinner than the size takes flat tets
   through it instead of being refined down to its thickness. A large model
   is cut into blocks, each meshed in parallel, and put back together.
5. **Improvement**: flips, vertex moves along the carriers and peels at the
   boundary aimed at the smallest dihedral angle, then a relaxation of the
   surface.

Where the geometry defeats the mesher (features far below the mesh size,
gaps, degenerate faces), it stops with a `MeshError` that says where and
what to repair, instead of handing out a poor mesh.

## Workspace

| Crate | Purpose |
| --- | --- |
| `rsmsh` | The API: geometry, sizing, names, periodic pairs, meshes and their output |
| `rsmsh-runtime` | Worker scheduling, stage timings and run records |
| `rsmsh-exact` | Exact arithmetic: expansions, interval filters, implicit points, staged predicates |
| `rsmsh-geom` | Solid primitives, NURBS, STL/OBJ import, the tagged PLC |
| `rsmsh-csg` | Exact mesh arrangements, boolean expressions |
| `rsmsh-brep` | Non-manifold B-rep between CSG and the mesher |
| `rsmsh-step` | STEP files onto the model: Part 21 reader, geometry, topology |
| `rsmsh-tet` | The mesher: surface and volume stages, sizing fields, improvement |
| `rsmsh-topo` | Mesh topology, element geometry, classification, MSH, VTU and OpenFOAM output |

The Python extension lives in `python/` (PyO3 and maturin).

## License

rsmsh is dual licensed:

- **Open source** under the [GNU Affero General Public License v3.0](LICENSE).
  Software that embeds rsmsh, including software offered over a network,
  has to be released under the AGPL as well.
- **Commercial license** for use in proprietary products and services
  without the AGPL obligations. Contact
  [milanrother.com/consulting](https://milanrother.com/consulting/).

Versions up to 0.6.0 were published under the MIT license.

Contributions are accepted under a contributor license agreement, so that
rsmsh can stay available under both licenses.

Consulting, integration and commercial support:
[milanrother.com/consulting](https://milanrother.com/consulting/)
