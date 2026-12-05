use crate::classes::{frozen_classes, literal};
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyFrozenSet, PyTuple};
type Obj<'p> = Bound<'p, PyAny>;
const STATE: &str = "hiob_contracts.factory.state";
const EDGES: &str = "hiob_contracts.factory.edge_registry";

#[pyfunction]
fn can_transition(src: &Obj<'_>, dst: &Obj<'_>) -> PyResult<bool> {
    let m = src.py().import(STATE)?;
    let terminal = m.getattr("TERMINAL_STATES")?;
    if terminal.contains(src)? {
        return Ok(false);
    }
    let exceptions = m.getattr("_EXCEPTIONS")?;
    if exceptions.contains(dst)? {
        return Ok(true);
    }
    if src.eq(m.getattr("FactoryState")?.getattr("BLOCKED")?)? {
        return Ok(!terminal.contains(dst)?);
    }
    for table in ["_NEXT", "_REJECT_LOOP"] {
        if m.getattr(table)?.call_method1("get", (src,))?.eq(dst)? {
            return Ok(true);
        }
    }
    Ok(false)
}
#[pyfunction]
fn assert_transition(src: &Obj<'_>, dst: &Obj<'_>) -> PyResult<()> {
    if !src
        .py()
        .import(STATE)?
        .call_method1("can_transition", (src, dst))?
        .is_truthy()?
    {
        return Err(PyValueError::new_err(format!(
            "illegal factory transition: {} → {}",
            src.getattr("value")?,
            dst.getattr("value")?
        )));
    }
    Ok(())
}
pub fn state(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    let enum_cls = py.import("enum")?.getattr("Enum")?;
    m.add("Enum", &enum_cls)?;
    let specs = py
        .import("json")?
        .call_method1("loads", (include_str!("schema/factory_states.json"),))?
        .cast_into::<PyDict>()?;
    for (name, spec) in specs.iter() {
        let kw = PyDict::new(py);
        kw.set_item("type", py.get_type::<pyo3::types::PyString>())?;
        kw.set_item("module", m.name()?)?;
        let cls = enum_cls.call((&name, spec.get_item("members")?), Some(&kw))?;
        cls.setattr("__doc__", spec.get_item("doc")?)?;
        m.add(name.extract::<String>()?, cls)?;
    }
    let state = m.getattr("FactoryState")?;
    for (label, names) in [
        ("TERMINAL_STATES", ["SUCCEEDED", "FAILED", "CANCELLED"]),
        ("_EXCEPTIONS", ["BLOCKED", "FAILED", "CANCELLED"]),
    ] {
        let values = names
            .iter()
            .map(|s| state.getattr(*s))
            .collect::<PyResult<Vec<_>>>()?;
        m.add(label, PyFrozenSet::new(py, values)?)?;
    }
    let mut linear = Vec::new();
    for entry in state.try_iter()? {
        let entry = entry?;
        let end = entry.getattr("name")?.eq("SUCCEEDED")?;
        linear.push(entry);
        if end {
            break;
        }
    }
    m.add("_LINEAR", PyTuple::new(py, &linear)?)?;
    let next = PyDict::new(py);
    for pair in linear.windows(2) {
        next.set_item(&pair[0], &pair[1])?;
    }
    m.add("_NEXT", next)?;
    let rejection = PyDict::new(py);
    for (src, dst) in [
        ("WAITING_SCRIPT_APPROVAL", "PLANNING"),
        ("WAITING_PLAN_APPROVAL", "MEDIA_PLANNING"),
        ("WAITING_FINAL_APPROVAL", "EDITORIAL_REVIEW"),
    ] {
        rejection.set_item(state.getattr(src)?, state.getattr(dst)?)?;
    }
    m.add("_REJECT_LOOP", rejection)?;
    m.add_function(wrap_pyfunction!(can_transition, m)?)?;
    m.add_function(wrap_pyfunction!(assert_transition, m)?)
}
#[pyfunction]
fn get_edge<'p>(py: Python<'p>, edge_id: &Obj<'p>) -> PyResult<Obj<'p>> {
    py.import(EDGES)?
        .getattr("_BY_ID")?
        .call_method1("get", (edge_id,))
}
#[pyfunction]
fn is_registered_edge(source_planet: &Obj<'_>, target_planet: &Obj<'_>) -> PyResult<bool> {
    for row in source_planet
        .py()
        .import(EDGES)?
        .getattr("EDGES")?
        .try_iter()?
    {
        let row = row?;
        let sources = row
            .getattr("source_planet")?
            .call_method1("split", ("+",))?;
        if target_planet.eq(row.getattr("target_planet")?)? && sources.contains(source_planet)? {
            return Ok(true);
        }
    }
    Ok(false)
}
#[pyfunction]
fn required_edges(py: Python<'_>) -> PyResult<Bound<'_, PyTuple>> {
    let mut rows = Vec::new();
    for row in py.import(EDGES)?.getattr("EDGES")?.try_iter()? {
        let row = row?;
        if row.getattr("criticality")?.eq("required")? {
            rows.push(row);
        }
    }
    PyTuple::new(py, rows)
}
pub fn edges(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    m.add("dataclass", py.import("dataclasses")?.getattr("dataclass")?)?;
    m.add("Literal", py.import("typing")?.getattr("Literal")?)?;
    m.add("Criticality", literal(py, &["required", "optional"])?)?;
    m.add("_SCRIPT_PACKAGE_BEAT_PLAN", "ScriptPackage+BeatPlan")?;
    m.add("_A2_MEDIA_POLICY", "policy.a2media")?;
    frozen_classes(m, include_str!("schema/semantic_edge.json"))?;
    let cls = m.getattr("SemanticEdge")?;
    let mut rows = Vec::new();
    let index = PyDict::new(py);
    let src = py
        .import("json")?
        .call_method1("loads", (include_str!("schema/factory_edges.json"),))?;
    for values in src.try_iter()? {
        let values = values?;
        let args = py
            .get_type::<PyTuple>()
            .call1((values,))?
            .cast_into::<PyTuple>()?;
        let row = cls.call1(args)?;
        index.set_item(row.getattr("edge_id")?, &row)?;
        rows.push(row);
    }
    m.add("EDGES", PyTuple::new(py, rows)?)?;
    m.add("_BY_ID", index)?;
    m.add_function(wrap_pyfunction!(get_edge, m)?)?;
    m.add_function(wrap_pyfunction!(is_registered_edge, m)?)?;
    m.add_function(wrap_pyfunction!(required_edges, m)?)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_factory_transitions_match_the_published_workflow() {
        Python::attach(|py| -> PyResult<()> {
            let m = py.import(STATE)?;
            let cls = m.getattr("FactoryState")?;
            let table = py.import("json")?.call_method1(
                "loads",
                (include_str!("../tests/native/factory-transitions.json"),),
            )?;
            for src in cls.try_iter()? {
                let src = src?;
                let allowed = table.get_item(src.getattr("value")?)?;
                for dst in cls.try_iter()? {
                    let dst = dst?;
                    let want = allowed.contains(dst.getattr("value")?)?;
                    assert_eq!(
                        m.call_method1("can_transition", (&src, &dst))?
                            .is_truthy()?,
                        want
                    );
                    let result = m.call_method1("assert_transition", (&src, &dst));
                    if want {
                        assert!(result?.is_none())
                    } else {
                        assert!(result.unwrap_err().is_instance_of::<PyValueError>(py))
                    }
                }
            }
            Ok(())
        })
        .unwrap();
    }
}
