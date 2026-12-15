//! A mesh records into the rsprobe context of the thread that calls it: its
//! scopes, counts, stage times and events, beside the run's own log.
#![cfg(feature = "probe")]

use rsmsh::shapes::Cuboid;
use rsmsh::{Geometry, MeshOptions};
use rsprobe::{Buffer, Context, Level};

#[test]
fn a_mesh_records_into_the_current_context() {
    let events = Buffer::default();
    let ctx = Context::builder()
        .threshold(Level::DEBUG)
        .sink(events.clone())
        .build();
    let mesh = {
        let _on = ctx.enter();
        let mut g = Geometry::new(Some(0.5));
        g.add(Cuboid::new([1.0, 1.0, 1.0])).unwrap();
        let pool = std::sync::Arc::new(rsmsh::rspool::Workers::new(2).unwrap());
        rsmsh::rspool::install(pool, || g.mesh(&MeshOptions::default())).unwrap()
    };
    let r = ctx.record_threads();
    let id = |path: &[&str]| r.find(path).unwrap_or_else(|| panic!("no scope {path:?}"));

    assert!(r.nodes.iter().any(|node| node.get("sections") > 0));
    let run = &r.nodes[id(&["mesh"]) as usize];
    assert_eq!(run.get("calls"), 1);
    assert_eq!(run.get("tets"), mesh.tets.len() as u64);
    assert_eq!(run.get("points"), mesh.points.len() as u64);
    for stage in ["assemble.total", "mesh.total"] {
        assert_eq!(r.nodes[id(&["mesh", stage]) as usize].get("calls"), 1);
    }

    for (name, _) in &mesh.run.timings {
        assert!(
            r.sites.iter().any(|(_, site)| site.name == name.as_str()),
            "missing scope {name}"
        );
    }

    let mut kept = Vec::new();
    events.drain(|e, path| kept.push((e.level, path.to_string(), e.kind.to_string())));
    let metrics: Vec<_> = mesh
        .run
        .log
        .iter()
        .filter(|e| e.stage == "metrics")
        .collect();
    assert!(!metrics.is_empty());
    for e in metrics {
        let text = format!("{}: {}", e.stage, e.message);
        assert!(
            kept.iter()
                .any(|k| k.0.name() == e.level.lower() && k.1 == "mesh" && k.2 == text),
            "{text} is not a message at mesh"
        );
    }
}
