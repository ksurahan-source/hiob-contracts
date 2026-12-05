use crate::classes::{frozen_classes, instance_method, literal, namespaces};
use pyo3::exceptions::{PyNotImplementedError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyString};

#[pyfunction]
fn validate(obj: &Bound<'_, PyAny>) -> PyResult<()> {
    for name in [
        "operation_id",
        "job_id",
        "node_id",
        "contract_version",
        "workspace_id",
        "image_digest",
        "idempotency_key",
        "trace_id",
        "route_snapshot",
    ] {
        let value = obj.getattr(name)?;
        if value.is_none()
            || (value.is_instance_of::<PyString>() && !value.call_method0("strip")?.is_truthy()?)
        {
            return Err(PyValueError::new_err(format!(
                "JobEnvelope missing required field: {value}"
            )));
        }
    }
    Ok(())
}
#[pyfunction]
fn is_configured(_self: &Bound<'_, PyAny>) -> PyResult<()> {
    Err(PyNotImplementedError::new_err(()))
}
#[pyfunction]
fn submit(_self: &Bound<'_, PyAny>, envelope: &Bound<'_, PyAny>) -> PyResult<()> {
    let _ = envelope;
    Err(PyNotImplementedError::new_err(()))
}
#[pyfunction]
fn status(_self: &Bound<'_, PyAny>, operation_id: &Bound<'_, PyAny>) -> PyResult<()> {
    let _ = operation_id;
    Err(PyNotImplementedError::new_err(()))
}
#[pyfunction]
fn cancel(_self: &Bound<'_, PyAny>, operation_id: &Bound<'_, PyAny>) -> PyResult<()> {
    let _ = operation_id;
    Err(PyNotImplementedError::new_err(()))
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    for (modname, fields) in [
        ("typing", &["Any", "Literal"][..]),
        ("datetime", &["datetime"]),
        ("abc", &["ABC", "abstractmethod"]),
        ("dataclasses", &["dataclass", "field"]),
    ] {
        let module = py.import(modname)?;
        for &name in fields {
            m.add(name, module.getattr(name)?)?;
        }
    }
    m.add(
        "OperationStatusType",
        literal(
            py,
            &[
                "queued",
                "running",
                "succeeded",
                "failed",
                "cancel_requested",
                "cancelled",
                "unknown",
            ],
        )?,
    )?;
    frozen_classes(m, include_str!("schema/execution_backend.json"))?;
    m.getattr("JobEnvelope")?.setattr(
        "validate",
        instance_method(
            m,
            "JobEnvelope",
            "validate",
            wrap_pyfunction!(validate, m)?.into_any(),
        )?,
    )?;
    let exc = py.import("builtins")?.getattr("Exception")?;
    let base = namespaces(m, "ExecutionContractError", &exc, &PyDict::new(py))?;
    for n in [
        "ProviderError",
        "IdempotencyError",
        "DeadlineExceededError",
        "UnknownOperationError",
    ] {
        namespaces(m, n, &base, &PyDict::new(py))?;
    }
    let ns = PyDict::new(py);
    for (n, f) in [
        ("is_configured", wrap_pyfunction!(is_configured, m)?),
        ("submit", wrap_pyfunction!(submit, m)?),
        ("status", wrap_pyfunction!(status, m)?),
        ("cancel", wrap_pyfunction!(cancel, m)?),
    ] {
        let method = instance_method(m, "ExecutionBackend", n, f.into_any())?;
        ns.set_item(n, m.call_method1("abstractmethod", (method,))?)?;
    }
    namespaces(m, "ExecutionBackend", &m.getattr("ABC")?, &ns)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn installed_contracts_retain_annotated_callables_and_abstractness() {
        Python::attach(|py| -> PyResult<()> {
            let sdk=py.import("hiob_contracts.execution_backend")?;
            let backend=sdk.getattr("ExecutionBackend")?;
            assert!(backend.call0().is_err());
            let method=backend.getattr("submit")?;
            let hints=py.import("typing")?.call_method1("get_type_hints",(&method,))?;
            assert!(hints.get_item("envelope")?.is(&sdk.getattr("JobEnvelope")?));
            assert!(hints.get_item("return")?.is(&sdk.getattr("OperationRef")?));
            let protocol=py.import("hiob_contracts.defect_signal_provider")?.getattr("DefectSignalProvider")?;
            let fetch=protocol.getattr("fetch_defect_signals")?;
            let signature=py.import("inspect")?.call_method1("signature",(&fetch,))?;
            assert_eq!(signature.str()?.to_str()?,"(self, *, run_id: 'str', min_confidence: 'float' = 0.75) -> 'list[dict[str, Any]]'");
            let kw=PyDict::new(py);
            kw.set_item("self",py.None())?;
            kw.set_item("run_id","synthetic")?;
            kw.set_item("min_confidence","untyped protocol stub")?;
            assert!(fetch.call((),Some(&kw))?.is_none());
            Ok(())
        }).unwrap();
    }
}
