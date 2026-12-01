//! Graphviz process execution and geometry decoding. Ordering is supplied by projection.
use super::GraphView;
use anyhow::{Context, Result, bail, ensure};
use codecallnavigator::graphviz::{coordinates, spline_points};
use serde_json::Value;
use std::{collections::BTreeMap, path::Path, sync::atomic::AtomicBool};

#[path = "geometry_dot.rs"]
pub(super) mod dot;
use dot::{cluster_name, input as dot_input};

pub fn layout(view: GraphView, dot: &Path) -> Result<GraphView> {
    layout_cancellable(view, dot, &AtomicBool::new(false))
}

pub(crate) fn layout_cancellable(
    mut view: GraphView,
    dot: &Path,
    cancel: &AtomicBool,
) -> Result<GraphView> {
    if view.boundary_overview.is_some() {
        return super::boundary_overview::layout(view, cancel);
    }
    if view.nodes.is_empty() {
        view.size = [400.0, 300.0];
        return Ok(view);
    }
    let output = run(dot, &dot_input(&view), cancel)?;
    decode(&mut view, &output)?;
    Ok(view)
}

pub(super) fn run(dot: &Path, source: &str, cancel: &AtomicBool) -> Result<Value> {
    Ok(serde_json::from_slice(
        &codecallnavigator::graphviz::run_cancellable(dot, source, cancel)?,
    )?)
}

pub(super) fn decode(view: &mut GraphView, output: &Value) -> Result<()> {
    let bounds = coordinates(output["bb"].as_str().context("Graphviz omitted bounds")?)?;
    if bounds.len() != 4 {
        bail!("Invalid Graphviz bounds")
    }
    view.size = [bounds[2] + 32.0, bounds[3] + 32.0];
    let objects = output["objects"]
        .as_array()
        .context("Graphviz omitted node geometry")?;
    let positioned = position_nodes(view, objects, bounds[3])?;
    position_edges(view, &output["edges"], bounds[3])?;
    if view.connection_overview {
        ensure!(
            positioned == view.nodes.len(),
            "Graphviz did not position every overview node"
        );
        ensure!(
            view.edges.iter().all(|edge| !edge.points.is_empty()),
            "Graphviz did not position every overview connection"
        );
    }
    position_boxes(view, objects, bounds[3])?;
    Ok(())
}

fn position_nodes(view: &mut GraphView, objects: &[Value], height: f32) -> Result<usize> {
    let mut positioned = 0;
    for object in objects {
        let Some(name) = object["name"]
            .as_str()
            .and_then(|name| name.strip_prefix('n'))
        else {
            continue;
        };
        let index: usize = name.parse()?;
        let node = view
            .nodes
            .get_mut(index)
            .context("Graphviz node index out of range")?;
        let position = coordinates(
            object["pos"]
                .as_str()
                .context("Graphviz node has no position")?,
        )?;
        if position.len() != 2 {
            bail!("Invalid node position")
        }
        node.size = [
            node.size[0].max(super::card_metrics::WIDTH),
            node.size[1].max(super::card_metrics::HEIGHT),
        ];
        node.position = [
            position[0] - node.size[0] / 2.0 + 16.0,
            height - position[1] - node.size[1] / 2.0 + 16.0,
        ];
        positioned += 1;
    }
    Ok(positioned)
}

fn position_edges(view: &mut GraphView, output_edges: &Value, height: f32) -> Result<()> {
    for geometry in output_edges.as_array().into_iter().flatten() {
        let Some(identity) = geometry["id"].as_str() else {
            continue;
        };
        let index: usize = identity.trim_start_matches('e').parse()?;
        let edge = view
            .edges
            .get_mut(index)
            .context("Graphviz relationship index out of range")?;
        edge.points = spline_points(geometry, height);
    }
    Ok(())
}

fn position_boxes(view: &mut GraphView, objects: &[Value], height: f32) -> Result<()> {
    if !view.connection_overview {
        for group in &mut view.boundary_boxes {
            group.measure(&view.nodes);
        }
        return Ok(());
    }
    let clusters: BTreeMap<_, _> = objects
        .iter()
        .filter_map(|object| Some((object["name"].as_str()?, object["bb"].as_str()?)))
        .collect();
    for group in &mut view.boundary_boxes {
        let name = cluster_name(group);
        let raw = clusters
            .get(name.as_str())
            .context("Graphviz omitted overview boundary bounds")?;
        let [left, bottom, right, top]: [f32; 4] = coordinates(raw)?
            .try_into()
            .map_err(|_| anyhow::anyhow!("Invalid Graphviz boundary bounds"))?;
        group.position = [left + 16.0, height - top + 16.0];
        group.size = [right - left, top - bottom];
    }
    Ok(())
}
