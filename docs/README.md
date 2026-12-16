# From STEP to tetrahedra

The measurements use the December 2026 development build of rsmsh
and Gmsh 4.15.2 with HXT (algorithm 10). The rsmsh build includes the
Rust worker pool and differs from the published RapidMesh 4.0.1 package.

## Time by stage

![Share of elapsed time by meshing stage for each STEP model](figures/stages.svg)

Each bar represents the rsmsh run with the median total time for that
part. Preparation includes geometry assembly, sizing and subdivision
into blocks. Surface meshing includes face triangulation and segment checks.
Volume meshing includes constrained tetrahedralization and refinement.
Improvement covers the element quality pass. The remaining time includes
projection onto the original geometry, indexing and output.

## Measurement setup

Each engine ran three times per model in separate Python 3.12 processes
on Linux, with one thread on an AMD Ryzen 9 9900X. The order alternated.
The timer started at STEP import and stopped when the point coordinates,
tetrahedra and region labels were available as NumPy arrays. It excluded
interpreter startup and angle calculations.

The PCB assembly and motor use maximum element sizes of 1 and 2 in
model units. The two KiCad components and four NIST parts use one
twenty-fifth of the diagonal of the bounding box of their STEP vertices.
Gmsh used OpenCASCADE to fragment touching volumes. Curvature sizing
used 10 elements per full circle with a lower size limit of one eighth
of the maximum.

On the USB-C model Gmsh reported an error while meshing a periodic
surface. For FTC 07 all three Gmsh processes exceeded the 60 second
limit. This limit applied to the whole process, including startup and
the quality calculation. Neither case has a Gmsh time in the
[comparison](figures/step.svg).

The [individual runs](figures/step.csv) include the size cap, elapsed
times in milliseconds and the number of tetrahedra. The columns `min`
and `p1` give the minimum and first percentile of the smallest dihedral
angle per tetrahedron in degrees. The column `lt10` gives the percentage
of tetrahedra below 10 degrees. Equal size caps do not imply equal
discretization error.
