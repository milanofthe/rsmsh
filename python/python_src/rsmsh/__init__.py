"""rsmsh: pure-Rust conforming tetrahedral and surface mesher for FEM and FVM.

.. code-block:: python

    import rsmsh as rm

    g = rm.Geometry(maxh=0.9)
    air = g.box(4, 4, 4)
    diel = g.box(2, 2, 1, position=(1, 1, 1), maxh=0.45)
    mesh = g.mesh()
"""

from .geometry import (Geometry, Mesh, SurfaceMesh, Solid, Sheet, Spline, Step, load_msh,
                       polygon_union, read_step)
from . import adapt
from .adapt import dorfler_mark, refine_dorfler
from ._native import MeshError, set_log_level, set_threads

try:
    from importlib.metadata import version as _version
    __version__ = _version("rsmsh")
except Exception:  # not installed as a package (a source checkout)
    __version__ = "0.0.0"
__all__ = [
    "Geometry",
    "Mesh",
    "SurfaceMesh",
    "Solid",
    "Sheet",
    "load_msh",
    "read_step",
    "Step",
    "Spline",
    "polygon_union",
    "adapt",
    "dorfler_mark",
    "refine_dorfler",
    "set_log_level",
    "set_threads",
    "MeshError",
]
