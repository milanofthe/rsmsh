# rsmsh

rsmsh generates tetrahedral and surface meshes for finite element and
finite volume solvers. You can build a model from solids and sheets,
combine them with boolean operations or import STEP, STL and OBJ files.

## Material interfaces

rsmsh samples each edge once and triangulates each face on its surface.
At a curved interface, both regions use the same vertices and triangles.
The tetrahedra on opposite sides meet face to face.

![The curved interface has 16 boundary nodes and 8 interior nodes. The same 30 triangles bound both volumes, shown apart on the right.](docs/figures/interface.svg)

A cylindrical surface divides this block into two regions. rsmsh generated
166 tetrahedra above the interface and 144 below it. Each green triangle
is a face of one tetrahedron in each region.

The mesh retains the material of each cell and the orientation of its
edges and faces. You can name ports and boundaries, pair periodic faces
and place the mid-edge nodes of quadratic elements on the original curves
and surfaces.

## Python

The Python package and Rust crate in this release use the name `rapidmesh`.

```sh
python -m pip install rapidmesh
```

This example cuts a through hole of radius 0.8 in a 4 x 4 x 2 block.

```python
import rapidmesh as rm

g = rm.Geometry(maxh=0.4)
g.box(4, 4, 2)
g.cylinder(radius=0.8, height=2, position=(2, 2, 0), void=True)

mesh = g.mesh()
mesh.write_msh("block.msh")
mesh.write_vtu("block.vtu")
```

The [Python API](python/README.md) exposes the points, connectivity,
material tags and named sets as arrays. You can also write an OpenFOAM
case or an input file for CalculiX or Abaqus.

## Rust

The [unit cell example](crates/rapidmesh/examples/unit_cell.rs) places a
conducting patch on a substrate, pairs the opposite sides of the cell
and names the ports. Run it from the repository root.

```sh
cargo run --release -p rapidmesh --example unit_cell
```

## STEP benchmarks

These measurements compare a development build of rsmsh with Gmsh
4.15.2 (HXT) on one thread of an AMD Ryzen 9 9900X. Each time is the
median of three runs from STEP import to arrays of points, tetrahedra
and region labels. The angle is the first percentile of the smallest
dihedral angle in each tetrahedron.

![Time, tetrahedron count and dihedral angles for eight STEP models](docs/figures/step.svg)

Gmsh reported a periodic surface error on USB-C and exceeded the
60 second limit on FTC 07. Both meshers used the same maximum size
for each part. Mesh density and geometric accuracy can differ. The
[benchmark notes](docs/README.md) include a breakdown by meshing stage
and the measurements for each run.

## License

rsmsh is available under the [GNU Affero General Public License v3.0](LICENSE)
or a commercial license. For commercial licensing and support, contact
[Milan Rother](mailto:info@milanrother.com).

Versions up to 0.6.0 were published under the MIT license. Contributions
require a contributor license agreement so that the project can remain
available under both licenses.
