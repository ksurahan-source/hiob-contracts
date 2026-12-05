use crate::classes::instance_method;
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::{PyBool, PyCFunction, PyDict, PyInt, PyString, PyTuple};
type Obj<'p> = Bound<'p, PyAny>;
const OUTPUT: &str = "hiob_contracts.factory.planet_output_builder";
const STAGE: &str = "hiob_contracts.factory.stage_receipt_builder";
fn now<'p>(m: &Bound<'p, PyModule>) -> PyResult<Obj<'p>> {
    let kw = PyDict::new(m.py());
    kw.set_item("tz", m.getattr("timezone")?.getattr("utc")?)?;
    m.getattr("datetime")?
        .call_method("now", (), Some(&kw))?
        .call_method0("isoformat")
}
fn builder<'p>(
    m: &Bound<'p, PyModule>,
    name: &str,
    imports: &[(&str, &[&str])],
    methods: &[(&str, Bound<'p, PyCFunction>)],
) -> PyResult<()> {
    let py = m.py();
    for &(module, names) in imports.iter().chain(
        [
            ("datetime", &["datetime", "timezone"][..]),
            ("typing", &["Any"][..]),
        ]
        .iter(),
    ) {
        let src = py.import(module)?;
        for &key in names {
            m.add(key, src.getattr(key)?)?;
        }
    }
    let attrs = PyDict::new(py);
    attrs.set_item("__module__", m.name()?)?;
    let spec = py
        .import("json")?
        .call_method1("loads", (include_str!("schema/execution_api.json"),))?
        .get_item(name)?;
    attrs.set_item("__doc__", spec.get_item("doc")?)?;
    for (key, func) in methods {
        let meth = instance_method(m, name, key, func.clone().into_any())?;
        let meth = if *key == "verify_output" {
            py.import("builtins")?
                .call_method1("staticmethod", (meth,))?
        } else {
            meth
        };
        attrs.set_item(key, meth)?;
    }
    let cls = py
        .import("builtins")?
        .call_method1("type", (name, PyTuple::empty(py), attrs))?;
    m.add(name, cls)
}
pub fn output_builder(m: &Bound<'_, PyModule>) -> PyResult<()> {
    builder(
        m,
        "PlanetOutputBuilder",
        &[
            (
                "hiob_contracts.factory.planet_output",
                &["PlanetOutput", "ContractRef", "ArtifactRef"],
            ),
            ("hiob_contracts.factory.digest", &["sha256_digest"]),
        ],
        &[
            ("__init__", wrap_pyfunction!(planet_init, m)?),
            ("build_output", wrap_pyfunction!(build_output, m)?),
            ("verify_output", wrap_pyfunction!(verify_output, m)?),
        ],
    )
}
pub fn stage_builder(m: &Bound<'_, PyModule>) -> PyResult<()> {
    builder(
        m,
        "StageReceiptBuilder",
        &[
            (
                "hiob_contracts.factory.stage_receipt",
                &["StageReceipt", "StageError", "StageStatus"],
            ),
            ("hiob_contracts.factory.digest", &["Digest"]),
        ],
        &[
            ("__init__", wrap_pyfunction!(stage_init, m)?),
            ("build_succeeded", wrap_pyfunction!(build_succeeded, m)?),
            ("build_failed", wrap_pyfunction!(build_failed, m)?),
            ("build_blocked", wrap_pyfunction!(build_blocked, m)?),
        ],
    )
}
#[allow(clippy::too_many_arguments)]
#[pyfunction(signature=(obj,*,run_id,workspace_id,trace_id,execution_id,node_id,planet),text_signature="(obj, *, run_id, workspace_id, trace_id, execution_id, node_id, planet)")]
fn planet_init<'p>(
    py: Python<'p>,
    obj: &Obj<'p>,
    run_id: &Obj<'p>,
    workspace_id: &Obj<'p>,
    trace_id: &Obj<'p>,
    execution_id: &Obj<'p>,
    node_id: &Obj<'p>,
    planet: &Obj<'p>,
) -> PyResult<Obj<'p>> {
    obj.setattr("run_id", run_id)?;
    obj.setattr("workspace_id", workspace_id)?;
    obj.setattr("trace_id", trace_id)?;
    obj.setattr("execution_id", execution_id)?;
    obj.setattr("node_id", node_id)?;
    obj.setattr("planet", planet)?;
    Ok(py.None().into_bound(py))
}

#[allow(clippy::too_many_arguments)]
#[pyfunction(signature=(obj,output,*,output_id,producer_revision=Python::attach(|py|PyString::new(py,"1.0.0").into_any().unbind()),contract_name,contract_version,contract_schema_digest,attempt_no=Python::attach(|py|PyInt::new(py,1).into_any().unbind()),artifacts=Python::attach(|py|PyTuple::empty(py).into_any().unbind()),prior_edge_receipt_id=None,factory_revision=Python::attach(|py|PyInt::new(py,0).into_any().unbind())),text_signature="(obj, output, *, output_id, producer_revision='1.0.0', contract_name, contract_version, contract_schema_digest, attempt_no=1, artifacts=(), prior_edge_receipt_id=None, factory_revision=0)")]
fn build_output<'p>(
    py: Python<'p>,
    obj: &Obj<'p>,
    output: &Obj<'p>,
    output_id: &Obj<'p>,
    producer_revision: Py<PyAny>,
    contract_name: &Obj<'p>,
    contract_version: &Obj<'p>,
    contract_schema_digest: &Obj<'p>,
    attempt_no: Py<PyAny>,
    artifacts: Py<PyAny>,
    prior_edge_receipt_id: Option<&Obj<'p>>,
    factory_revision: Py<PyAny>,
) -> PyResult<Obj<'p>> {
    let m = py.import(OUTPUT)?;
    let producer = PyDict::new(py);
    for key in ["planet", "node_id"] {
        producer.set_item(key, obj.getattr(key)?)?;
    }
    producer.set_item("revision", producer_revision.bind(py))?;
    let contract = PyDict::new(py);
    contract.set_item("name", contract_name)?;
    contract.set_item("version", contract_version)?;
    contract.set_item("schema_digest", contract_schema_digest)?;
    let contract = m.getattr("ContractRef")?.call((), Some(&contract))?;
    let kw = PyDict::new(py);
    for key in ["run_id", "workspace_id", "trace_id", "execution_id"] {
        kw.set_item(key, obj.getattr(key)?)?;
    }
    kw.set_item("producer", producer)?;
    kw.set_item("contract", contract)?;
    kw.set_item("emitted_at", now(&m)?)?;
    kw.set_item("payload", py.get_type::<PyDict>().call1((output,))?)?;
    kw.set_item("output_id", output_id)?;
    kw.set_item("attempt_no", attempt_no.bind(py))?;
    kw.set_item("artifacts", artifacts.bind(py))?;
    kw.set_item("prior_edge_receipt_id", prior_edge_receipt_id)?;
    kw.set_item("factory_revision", factory_revision.bind(py))?;
    m.getattr("PlanetOutput")?
        .call_method("build", (), Some(&kw))
}

#[allow(clippy::too_many_arguments)]
#[pyfunction(signature=(planet_output),text_signature="(planet_output)")]
fn verify_output<'p>(planet_output: &Obj<'p>) -> PyResult<Obj<'p>> {
    planet_output.call_method0("verify")
}

#[allow(clippy::too_many_arguments)]
#[pyfunction(signature=(obj,*,operation_id,stage_id,planet,node_id,producer_revision,contract_version),text_signature="(obj, *, operation_id, stage_id, planet, node_id, producer_revision, contract_version)")]
fn stage_init<'p>(
    py: Python<'p>,
    obj: &Obj<'p>,
    operation_id: &Obj<'p>,
    stage_id: &Obj<'p>,
    planet: &Obj<'p>,
    node_id: &Obj<'p>,
    producer_revision: &Obj<'p>,
    contract_version: &Obj<'p>,
) -> PyResult<Obj<'p>> {
    obj.setattr("operation_id", operation_id)?;
    obj.setattr("stage_id", stage_id)?;
    obj.setattr("planet", planet)?;
    obj.setattr("node_id", node_id)?;
    obj.setattr("producer_revision", producer_revision)?;
    obj.setattr("contract_version", contract_version)?;
    Ok(py.None().into_bound(py))
}

#[allow(clippy::too_many_arguments)]
#[pyfunction(signature=(obj,*,output_digests,input_digests=Python::attach(|py|PyTuple::empty(py).into_any().unbind()),attempt_no=Python::attach(|py|PyInt::new(py,1).into_any().unbind()),started_at=None,warnings=Python::attach(|py|PyTuple::empty(py).into_any().unbind()),cost=None,image_digest=None),text_signature="(obj, *, output_digests, input_digests=(), attempt_no=1, started_at=None, warnings=(), cost=None, image_digest=None)")]
fn build_succeeded<'p>(
    py: Python<'p>,
    obj: &Obj<'p>,
    output_digests: &Obj<'p>,
    input_digests: Py<PyAny>,
    attempt_no: Py<PyAny>,
    started_at: Option<&Obj<'p>>,
    warnings: Py<PyAny>,
    cost: Option<&Obj<'p>>,
    image_digest: Option<&Obj<'p>>,
) -> PyResult<Obj<'p>> {
    if !output_digests.is_truthy()? {
        return Err(PyValueError::new_err(
            "succeeded stage must produce at least one output digest",
        ));
    }
    let m = py.import(STAGE)?;
    let kw = PyDict::new(py);
    for key in [
        "operation_id",
        "stage_id",
        "planet",
        "node_id",
        "producer_revision",
        "contract_version",
    ] {
        kw.set_item(key, obj.getattr(key)?)?;
    }
    let now = now(&m)?;
    let started = match started_at {
        Some(x) if x.is_truthy()? => x,
        _ => &now,
    };
    kw.set_item("started_at", started)?;
    kw.set_item("completed_at", now)?;
    kw.set_item("cost", cost)?;
    kw.set_item("image_digest", image_digest)?;
    kw.set_item("attempt_no", attempt_no.bind(py))?;
    kw.set_item("input_digests", input_digests.bind(py))?;
    kw.set_item("output_digests", output_digests)?;
    kw.set_item("warnings", warnings.bind(py))?;
    kw.set_item("status", "succeeded")?;
    kw.set_item("error", py.None())?;
    m.getattr("StageReceipt")?.call((), Some(&kw))
}

#[allow(clippy::too_many_arguments)]
#[pyfunction(signature=(obj,*,error_code,error_message,retryable=Python::attach(|py|PyBool::new(py,false).to_owned().into_any().unbind()),input_digests=Python::attach(|py|PyTuple::empty(py).into_any().unbind()),attempt_no=Python::attach(|py|PyInt::new(py,1).into_any().unbind()),started_at=None,warnings=Python::attach(|py|PyTuple::empty(py).into_any().unbind()),error_details=Python::attach(|py|PyString::new(py,"").into_any().unbind()),cost=None,image_digest=None),text_signature="(obj, *, error_code, error_message, retryable=False, input_digests=(), attempt_no=1, started_at=None, warnings=(), error_details='', cost=None, image_digest=None)")]
fn build_failed<'p>(
    py: Python<'p>,
    obj: &Obj<'p>,
    error_code: &Obj<'p>,
    error_message: &Obj<'p>,
    retryable: Py<PyAny>,
    input_digests: Py<PyAny>,
    attempt_no: Py<PyAny>,
    started_at: Option<&Obj<'p>>,
    warnings: Py<PyAny>,
    error_details: Py<PyAny>,
    cost: Option<&Obj<'p>>,
    image_digest: Option<&Obj<'p>>,
) -> PyResult<Obj<'p>> {
    let m = py.import(STAGE)?;
    let kw = PyDict::new(py);
    for key in [
        "operation_id",
        "stage_id",
        "planet",
        "node_id",
        "producer_revision",
        "contract_version",
    ] {
        kw.set_item(key, obj.getattr(key)?)?;
    }
    let now = now(&m)?;
    let started = match started_at {
        Some(x) if x.is_truthy()? => x,
        _ => &now,
    };
    kw.set_item("started_at", started)?;
    kw.set_item("completed_at", now)?;
    kw.set_item("cost", cost)?;
    kw.set_item("image_digest", image_digest)?;
    kw.set_item("attempt_no", attempt_no.bind(py))?;
    kw.set_item("input_digests", input_digests.bind(py))?;
    kw.set_item("output_digests", PyTuple::empty(py))?;
    let err = PyDict::new(py);
    let _ = error_message;
    kw.set_item("status", "failed")?;
    err.set_item("code", error_code)?;
    err.set_item("retryable", retryable.bind(py))?;
    err.set_item("details", error_details.bind(py))?;
    kw.set_item("warnings", warnings.bind(py))?;
    kw.set_item("error", m.getattr("StageError")?.call((), Some(&err))?)?;
    m.getattr("StageReceipt")?.call((), Some(&kw))
}

#[allow(clippy::too_many_arguments)]
#[pyfunction(signature=(obj,*,input_digests=Python::attach(|py|PyTuple::empty(py).into_any().unbind()),attempt_no=Python::attach(|py|PyInt::new(py,1).into_any().unbind()),started_at=None,reason=Python::attach(|py|PyString::new(py,"Execution was blocked by policy or gate").into_any().unbind()),cost=None,image_digest=None),text_signature="(obj, *, input_digests=(), attempt_no=1, started_at=None, reason='Execution was blocked by policy or gate', cost=None, image_digest=None)")]
fn build_blocked<'p>(
    py: Python<'p>,
    obj: &Obj<'p>,
    input_digests: Py<PyAny>,
    attempt_no: Py<PyAny>,
    started_at: Option<&Obj<'p>>,
    reason: Py<PyAny>,
    cost: Option<&Obj<'p>>,
    image_digest: Option<&Obj<'p>>,
) -> PyResult<Obj<'p>> {
    let m = py.import(STAGE)?;
    let kw = PyDict::new(py);
    for key in [
        "operation_id",
        "stage_id",
        "planet",
        "node_id",
        "producer_revision",
        "contract_version",
    ] {
        kw.set_item(key, obj.getattr(key)?)?;
    }
    let now = now(&m)?;
    let started = match started_at {
        Some(x) if x.is_truthy()? => x,
        _ => &now,
    };
    kw.set_item("started_at", started)?;
    kw.set_item("completed_at", now)?;
    kw.set_item("cost", cost)?;
    kw.set_item("image_digest", image_digest)?;
    kw.set_item("attempt_no", attempt_no.bind(py))?;
    kw.set_item("input_digests", input_digests.bind(py))?;
    kw.set_item("output_digests", PyTuple::empty(py))?;
    let err = PyDict::new(py);
    kw.set_item("status", "cancelled")?;
    err.set_item("code", "BLOCKED")?;
    err.set_item("retryable", false)?;
    err.set_item("details", reason.bind(py))?;
    kw.set_item("warnings", PyTuple::empty(py))?;
    kw.set_item("error", m.getattr("StageError")?.call((), Some(&err))?)?;
    m.getattr("StageReceipt")?.call((), Some(&kw))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stage_and_output_builders_match_fixed_clock_receipts() {
        Python::attach(|py| -> PyResult<()> {
            let json = py.import("json")?;
            let rows = json.call_method1(
                "loads",
                (include_str!("../tests/native/factory-builders.json"),),
            )?;
            let fixed = py
                .import("datetime")?
                .getattr("datetime")?
                .call_method1("fromisoformat", ("2026-07-14T00:00:00+00:00",))?;
            for (class, module) in [
                ("PlanetOutputBuilder", OUTPUT),
                ("StageReceiptBuilder", STAGE),
            ] {
                let m = py.import(module)?;
                let clock = m.getattr("datetime")?;
                let patch = py
                    .import("unittest.mock")?
                    .getattr("patch")?
                    .call_method1("object", (&m, "datetime"))?;
                let mocked = patch.call_method0("start")?;
                mocked.getattr("now")?.setattr("return_value", &fixed)?;
                let result = (|| -> PyResult<()> {
                    let builder = m.getattr(class)?;
                    for row in rows.try_iter()? {
                        let row = row?.cast_into::<PyDict>()?;
                        let field = |k: &str| row.as_any().get_item(k);
                        if !field("builder")?.eq(class)? {
                            continue;
                        }
                        let instance = builder.call((), Some(field("setup")?.cast::<PyDict>()?))?;
                        let args = field("args")?.cast_into::<PyDict>()?.copy()?;
                        if let Some(arts) = args.get_item("artifacts")? {
                            let mut values = Vec::new();
                            for a in arts.try_iter()? {
                                values.push(
                                    m.getattr("ArtifactRef")?
                                        .call((), Some(a?.cast::<PyDict>()?))?,
                                );
                            }
                            args.set_item("artifacts", PyTuple::new(py, values)?)?;
                        }
                        let value = instance.call_method(
                            field("method")?.extract::<String>()?,
                            (),
                            Some(&args),
                        );
                        if let Some(err) = row.get_item("exception")? {
                            assert!(
                                value.unwrap_err().get_type(py).name()?.as_any().eq(err)?,
                                "{row}"
                            );
                        } else {
                            let value = value?;
                            let dump = PyDict::new(py);
                            dump.set_item("mode", "json")?;
                            dump.set_item("by_alias", true)?;
                            assert!(
                                value
                                    .call_method("model_dump", (), Some(&dump))?
                                    .eq(field("out")?)?,
                                "{row}"
                            );
                            if class == "PlanetOutputBuilder" {
                                assert!(builder
                                    .call_method1("verify_output", (&value,))?
                                    .is_truthy()?);
                            } else {
                                assert!(value.getattr("is_terminal")?.is_truthy()?);
                            }
                        }
                    }
                    Ok(())
                })();
                patch.call_method0("stop")?;
                assert!(m.getattr("datetime")?.is(&clock));
                result?;
            }
            Ok(())
        })
        .unwrap();
    }
}
