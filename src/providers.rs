use crate::classes::{instance_method, namespaces};
use pyo3::prelude::*;
use pyo3::types::PyDict;

#[pyfunction(signature=(_self,*,run_id,min_confidence=None),text_signature="(_self, *, run_id, min_confidence=0.75)")]
fn fetch_defect_signals(
    _self: &Bound<'_, PyAny>,
    run_id: &Bound<'_, PyAny>,
    min_confidence: Option<&Bound<'_, PyAny>>,
) {
    let _ = (run_id, min_confidence);
}
#[pyfunction(signature=(_self,*,brand,product,listing,cutoff,limit))]
fn fetch_reel_kpi(
    _self: &Bound<'_, PyAny>,
    brand: &Bound<'_, PyAny>,
    product: &Bound<'_, PyAny>,
    listing: &Bound<'_, PyAny>,
    cutoff: &Bound<'_, PyAny>,
    limit: &Bound<'_, PyAny>,
) {
    let _ = (brand, product, listing, cutoff, limit);
}

fn protocol(
    m: &Bound<'_, PyModule>,
    name: &str,
    method: &str,
    function: Bound<'_, PyAny>,
) -> PyResult<()> {
    let py = m.py();
    let typing = py.import("typing")?;
    for attr in ["Any", "Protocol", "runtime_checkable"] {
        m.add(attr, typing.getattr(attr)?)?;
    }
    let ns = PyDict::new(py);
    ns.set_item(method, instance_method(m, name, method, function)?)?;
    let c = namespaces(m, name, &typing.getattr("Protocol")?, &ns)?;
    typing.call_method1("runtime_checkable", (c,))?;
    Ok(())
}
pub fn defects(m: &Bound<'_, PyModule>) -> PyResult<()> {
    protocol(
        m,
        "DefectSignalProvider",
        "fetch_defect_signals",
        wrap_pyfunction!(fetch_defect_signals, m)?.into_any(),
    )
}
pub fn kpis(m: &Bound<'_, PyModule>) -> PyResult<()> {
    protocol(
        m,
        "ReelKpiProvider",
        "fetch_reel_kpi",
        wrap_pyfunction!(fetch_reel_kpi, m)?.into_any(),
    )
}
