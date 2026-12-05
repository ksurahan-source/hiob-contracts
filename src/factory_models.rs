use crate::classes::{instance_method, literal};
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::{PyCFunction, PyDict, PyList, PyString, PyTuple};
type Obj<'p> = Bound<'p, PyAny>;

fn field_type<'py>(m: &Bound<'py, PyModule>, spec: &Obj<'py>) -> PyResult<Obj<'py>> {
    let py = m.py();
    if spec.is_instance_of::<PyString>() {
        let name = spec.extract::<String>()?;
        if name == "..." {
            return Ok(py.Ellipsis().into_bound(py));
        }
        return match m.dict().get_item(&name)? {
            Some(ty) => Ok(ty),
            None => py.import("builtins")?.getattr(name),
        };
    }
    let name = spec.get_item(0)?.extract::<String>()?;
    if name == "literal" {
        return py
            .import("typing")?
            .getattr("Literal")?
            .get_item(spec.get_item(1)?);
    }
    if name == "optional" {
        return py
            .import("typing")?
            .getattr("Optional")?
            .get_item(field_type(m, &spec.get_item(1)?)?);
    }
    let mut args = Vec::new();
    for i in 1..spec.len()? {
        args.push(field_type(m, &spec.get_item(i)?)?);
    }
    py.import("builtins")?
        .getattr(name)?
        .get_item(PyTuple::new(py, args)?)
}
fn config<'p>(m: &Bound<'p, PyModule>) -> PyResult<Bound<'p, PyDict>> {
    let c = PyDict::new(m.py());
    c.set_item("extra", "forbid")?;
    if !m.name()?.to_string().ends_with("lock_registry") {
        c.set_item("frozen", true)?;
    }
    Ok(c)
}
pub(crate) fn model<'p>(
    m: &Bound<'p, PyModule>,
    class: &str,
    rule: Option<(&str, Bound<'p, PyCFunction>)>,
) -> PyResult<Obj<'p>> {
    let py = m.py();
    let pd = py.import("pydantic")?;
    let spec = py
        .import("json")?
        .call_method1("loads", (include_str!("schema/factory_envelopes.json"),))?
        .get_item(class)?;
    let out = PyDict::new(py);
    for f in spec.get_item("fields")?.try_iter()? {
        let f = f?.cast_into::<PyDict>()?;
        let obj = f.as_any();
        let ty = field_type(m, &obj.get_item("type")?)?;
        let default = if let Some(kw) = f.get_item("field")? {
            let kw = kw.cast_into::<PyDict>()?;
            if let Some(factory) = f.get_item("factory")? {
                kw.set_item(
                    "default_factory",
                    py.import("builtins")?
                        .getattr(factory.extract::<String>()?)?,
                )?;
            }
            pd.call_method("Field", (), Some(&kw))?
        } else if f.contains("empty_tuple")? {
            PyTuple::empty(py).into_any()
        } else {
            f.get_item("default")?
                .unwrap_or_else(|| py.Ellipsis().into_bound(py))
        };
        out.set_item(obj.get_item("name")?, (ty, default))?;
    }
    if let Some((name, func)) = rule {
        let opts = PyDict::new(py);
        opts.set_item("mode", "after")?;
        let validators = PyDict::new(py);
        validators.set_item(
            name,
            pd.call_method("model_validator", (), Some(&opts))?
                .call1((instance_method(m, class, name, func.into_any())?,))?,
        )?;
        out.set_item("__validators__", validators)?;
    }
    out.set_item("__module__", m.name()?)?;
    out.set_item("__doc__", spec.get_item("doc")?)?;
    out.set_item("__config__", config(m)?)?;
    let cls = pd.call_method("create_model", (class,), Some(&out))?;
    m.add(class, &cls)?;
    Ok(cls)
}
pub(crate) fn imports(m: &Bound<'_, PyModule>, path: &str, names: &[&str]) -> PyResult<()> {
    let source = m.py().import(path)?;
    for &k in names {
        m.add(k, source.getattr(k)?)?;
    }
    Ok(())
}
pub(crate) fn register(m: &Bound<'_, PyModule>, typing: &[&str], digest: &[&str]) -> PyResult<()> {
    imports(m, "typing", typing)?;
    imports(m, "pydantic", &["BaseModel", "Field", "model_validator"])?;
    imports(m, "hiob_contracts.factory.digest", digest)?;
    m.add("_FROZEN", config(m)?)
}
pub(crate) fn method<'p>(
    m: &Bound<'p, PyModule>,
    class: &str,
    name: &str,
    kind: &str,
    f: Bound<'p, PyCFunction>,
) -> PyResult<()> {
    let obj = instance_method(m, class, name, f.into_any())?;
    m.getattr(class)?.setattr(
        name,
        if kind.is_empty() {
            obj
        } else {
            m.py().import("builtins")?.call_method1(kind, (obj,))?
        },
    )
}
const PLANET: &str = "hiob_contracts.factory.planet_output";
const STAGE: &str = "hiob_contracts.factory.stage_receipt";
const APPROVAL: &str = "hiob_contracts.factory.approval";
const DEGRADE: &str = "hiob_contracts.factory.degradation";
const LOCKS: &str = "hiob_contracts.factory.lock_registry";

#[pyfunction]
fn _check_digest<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    obj.py().import(PLANET)?.call_method1(
        "assert_digest",
        (obj.getattr("schema_digest")?, "contract.schema_digest"),
    )?;
    Ok(obj.clone())
}
pub(crate) fn check_digests(
    m: &Bound<'_, PyModule>,
    obj: &Obj<'_>,
    fields: &[&str],
    prefix: &str,
) -> PyResult<()> {
    for &field in fields {
        for d in obj.getattr(field)?.try_iter()? {
            let d = d?;
            if !m.call_method1("is_digest", (&d,))?.is_truthy()? {
                return Err(PyValueError::new_err(format!("{prefix}: {}", d.repr()?)));
            }
        }
    }
    Ok(())
}
#[pyfunction]
fn _check_digests<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let m = obj.py().import(PLANET)?;
    m.call_method1("assert_digest", (obj.getattr("sha256")?, "artifact.sha256"))?;
    let image = obj.getattr("image_digest")?;
    if !image.is_none() {
        m.call_method1("assert_digest", (image, "artifact.image_digest"))?;
    }
    check_digests(
        &m,
        obj,
        &["source_output_digests", "edge_receipt_digests"],
        "artifact lineage digest malformed",
    )?;
    Ok(obj.clone())
}
#[pyfunction]
fn _compute_output_digest<'p>(out: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = out.py();
    let opts = PyDict::new(py);
    opts.set_item("by_alias", true)?;
    let body = out.call_method("model_dump", (), Some(&opts))?;
    body.call_method1("pop", ("output_digest", py.None()))?;
    py.import(PLANET)?.call_method1("sha256_digest", (body,))
}
#[pyfunction]
fn planet_check<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let m = obj.py().import(PLANET)?;
    let producer = obj.getattr("producer")?;
    for k in ["planet", "node_id", "revision"] {
        if !producer.contains(k)? {
            return Err(PyValueError::new_err(format!(
                "producer missing required key: {k}"
            )));
        }
    }
    if !obj
        .getattr("payload_digest")?
        .eq(m.call_method1("sha256_digest", (obj.getattr("payload")?,))?)?
    {
        return Err(PyValueError::new_err(
            "payload_digest does not match payload",
        ));
    }
    if !obj
        .getattr("output_digest")?
        .eq(m.call_method1("_compute_output_digest", (obj,))?)?
    {
        return Err(PyValueError::new_err(
            "output_digest does not match envelope contents",
        ));
    }
    Ok(obj.clone())
}
#[pyfunction]
fn verify(obj: &Obj<'_>) -> PyResult<bool> {
    let m = obj.py().import(PLANET)?;
    Ok(obj
        .getattr("payload_digest")?
        .eq(m.call_method1("sha256_digest", (obj.getattr("payload")?,))?)?
        && obj
            .getattr("output_digest")?
            .eq(m.call_method1("_compute_output_digest", (obj,))?)?)
}
#[allow(clippy::too_many_arguments)]
#[pyfunction(signature=(cls,*,output_id,run_id,factory_revision,workspace_id,trace_id,execution_id,attempt_no,producer,contract,payload,emitted_at,artifacts=Python::attach(|py| PyTuple::empty(py).into_any().unbind()),prior_edge_receipt_id=None),text_signature="(cls, *, output_id, run_id, factory_revision, workspace_id, trace_id, execution_id, attempt_no, producer, contract, payload, emitted_at, artifacts=(), prior_edge_receipt_id=None)")]
fn build<'p>(
    py: Python<'p>,
    cls: &Obj<'p>,
    output_id: &Obj<'p>,
    run_id: &Obj<'p>,
    factory_revision: &Obj<'p>,
    workspace_id: &Obj<'p>,
    trace_id: &Obj<'p>,
    execution_id: &Obj<'p>,
    attempt_no: &Obj<'p>,
    producer: &Obj<'p>,
    contract: &Obj<'p>,
    payload: &Obj<'p>,
    emitted_at: &Obj<'p>,
    artifacts: Py<PyAny>,
    prior_edge_receipt_id: Option<&Obj<'p>>,
) -> PyResult<Obj<'p>> {
    let m = py.import(PLANET)?;
    let digest = m.call_method1("sha256_digest", (payload,))?;
    let kw = PyDict::new(py);
    kw.set_item("schema_", "hiob.planet-output.v1")?;
    for (k, v) in [
        ("output_id", output_id),
        ("run_id", run_id),
        ("factory_revision", factory_revision),
        ("workspace_id", workspace_id),
        ("trace_id", trace_id),
        ("execution_id", execution_id),
        ("attempt_no", attempt_no),
        ("contract", contract),
        ("emitted_at", emitted_at),
    ] {
        kw.set_item(k, v)?;
    }
    kw.set_item("producer", py.get_type::<PyDict>().call1((producer,))?)?;
    kw.set_item("payload", py.get_type::<PyDict>().call1((payload,))?)?;
    kw.set_item("payload_digest", digest)?;
    kw.set_item("artifacts", py.get_type::<PyTuple>().call1((artifacts,))?)?;
    kw.set_item("output_digest", format!("sha256:{}", "0".repeat(64)))?;
    kw.set_item("prior_edge_receipt_id", prior_edge_receipt_id)?;
    let draft = cls.call_method("model_construct", (), Some(&kw))?;
    let sealed = m.call_method1("_compute_output_digest", (&draft,))?;
    let opts = PyDict::new(py);
    opts.set_item("by_alias", true)?;
    let body = draft.call_method("model_dump", (), Some(&opts))?;
    body.set_item("output_digest", sealed)?;
    cls.call_method1("model_validate", (body,))
}
pub fn planet_output(m: &Bound<'_, PyModule>) -> PyResult<()> {
    register(
        m,
        &["Any"],
        &["Digest", "assert_digest", "is_digest", "sha256_digest"],
    )?;
    model(
        m,
        "ContractRef",
        Some(("_check_digest", wrap_pyfunction!(_check_digest, m)?)),
    )?;
    model(
        m,
        "ArtifactRef",
        Some(("_check_digests", wrap_pyfunction!(_check_digests, m)?)),
    )?;
    model(
        m,
        "PlanetOutput",
        Some(("_check", wrap_pyfunction!(planet_check, m)?)),
    )?;
    method(
        m,
        "PlanetOutput",
        "build",
        "classmethod",
        wrap_pyfunction!(build, m)?,
    )?;
    method(
        m,
        "PlanetOutput",
        "verify",
        "",
        wrap_pyfunction!(verify, m)?,
    )?;
    m.add_function(wrap_pyfunction!(_compute_output_digest, m)?)
}
#[pyfunction]
fn is_terminal(obj: &Obj<'_>) -> PyResult<bool> {
    obj.py()
        .import(STAGE)?
        .getattr("TERMINAL_STAGE_STATUSES")?
        .contains(obj.getattr("status")?)
}
#[pyfunction]
fn is_success(obj: &Obj<'_>) -> PyResult<bool> {
    obj.getattr("status")?.eq("succeeded")
}
#[pyfunction]
fn stage_check<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let m = obj.py().import(STAGE)?;
    check_digests(
        &m,
        obj,
        &["input_digests", "output_digests"],
        "stage receipt digest malformed",
    )?;
    let status = obj.getattr("status")?;
    let terminal = is_terminal(obj)?;
    let completed = obj.getattr("completed_at")?;
    if terminal && completed.is_none() {
        return Err(PyValueError::new_err(format!(
            "terminal status {} requires completed_at",
            status.repr()?
        )));
    }
    if !terminal && !completed.is_none() {
        return Err(PyValueError::new_err(format!(
            "non-terminal status {} must not set completed_at",
            status.repr()?
        )));
    }
    if status.eq("succeeded")? {
        if !obj.getattr("output_digests")?.is_truthy()? {
            return Err(PyValueError::new_err(
                "succeeded stage must produce at least one output digest",
            ));
        }
        if !obj.getattr("error")?.is_none() {
            return Err(PyValueError::new_err(
                "succeeded stage cannot carry an error",
            ));
        }
    }
    if status.eq("failed")? && obj.getattr("error")?.is_none() {
        return Err(PyValueError::new_err(
            "failed stage must carry a structured error",
        ));
    }
    Ok(obj.clone())
}
pub fn stage_receipt(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    register(m, &["Literal"], &["Digest", "is_digest"])?;
    m.add(
        "StageStatus",
        literal(
            py,
            &[
                "accepted",
                "running",
                "succeeded",
                "failed",
                "cancelled",
                "superseded",
            ],
        )?,
    )?;
    m.add(
        "TERMINAL_STAGE_STATUSES",
        py.import("builtins")?.call_method1(
            "frozenset",
            (["succeeded", "failed", "cancelled", "superseded"],),
        )?,
    )?;
    model(m, "StageError", None)?;
    model(
        m,
        "StageReceipt",
        Some(("_check", wrap_pyfunction!(stage_check, m)?)),
    )?;
    method(
        m,
        "StageReceipt",
        "is_terminal",
        "property",
        wrap_pyfunction!(is_terminal, m)?,
    )?;
    method(
        m,
        "StageReceipt",
        "is_success",
        "property",
        wrap_pyfunction!(is_success, m)?,
    )
}
#[pyfunction]
fn approval_check<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    obj.py().import(APPROVAL)?.call_method1(
        "assert_digest",
        (obj.getattr("target_digest")?, "approval.target_digest"),
    )?;
    Ok(obj.clone())
}
#[pyfunction(signature=(obj,target_digest,*,now=None))]
fn authorizes(obj: &Obj<'_>, target_digest: &Obj<'_>, now: Option<&Obj<'_>>) -> PyResult<bool> {
    if !obj.getattr("decision")?.eq("approved")?
        || !obj.getattr("revoked_at")?.is_none()
        || !obj.getattr("target_digest")?.eq(target_digest)?
    {
        return Ok(false);
    }
    let expires = obj.getattr("expires_at")?;
    if let Some(now) = now {
        if !expires.is_none() && now.ge(&expires)? {
            return Ok(false);
        }
    }
    Ok(true)
}
pub fn approval(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    register(m, &["Literal"], &["Digest", "assert_digest"])?;
    m.add(
        "ApprovalKind",
        literal(
            py,
            &[
                "script",
                "production_plan",
                "composition_snapshot",
                "waiver",
            ],
        )?,
    )?;
    m.add("ApprovalDecision", literal(py, &["approved", "rejected"])?)?;
    model(
        m,
        "ApprovalReceipt",
        Some(("_check", wrap_pyfunction!(approval_check, m)?)),
    )?;
    method(
        m,
        "ApprovalReceipt",
        "authorizes",
        "",
        wrap_pyfunction!(authorizes, m)?,
    )
}
#[pyfunction]
fn degradation_check<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let m = obj.py().import(DEGRADE)?;
    let d = obj.getattr("plan_digest")?;
    if !m.call_method1("is_digest", (&d,))?.is_truthy()? {
        return Err(PyValueError::new_err(format!(
            "plan_digest malformed: {}",
            d.repr()?
        )));
    }
    check_digests(
        &m,
        obj,
        &["source_digests"],
        "degradation source digest malformed",
    )?;
    for (k, msg) in [
        (
            "user_impact",
            "degradation must state the user-visible impact",
        ),
        (
            "recovery_action",
            "degradation must state a recovery action",
        ),
        (
            "authorized_by",
            "degradation must name an approver or policy authority",
        ),
    ] {
        if !obj.getattr(k)?.call_method0("strip")?.is_truthy()? {
            return Err(PyValueError::new_err(msg));
        }
    }
    Ok(obj.clone())
}
pub fn degradation(m: &Bound<'_, PyModule>) -> PyResult<()> {
    register(m, &[], &["Digest", "is_digest"])?;
    model(
        m,
        "DegradationReceipt",
        Some(("_check", wrap_pyfunction!(degradation_check, m)?)),
    )?;
    Ok(())
}
#[pyfunction]
fn get<'p>(obj: &Obj<'p>, lock_key: &Obj<'p>) -> PyResult<Obj<'p>> {
    for entry in obj.getattr("locks")?.try_iter()? {
        let e = entry?;
        if e.getattr("lock_key")?.eq(lock_key)? {
            return Ok(e);
        }
    }
    Ok(obj.py().None().into_bound(obj.py()))
}
#[pyfunction]
fn upsert<'p>(obj: &Obj<'p>, entry: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = obj.py();
    let locks = PyList::empty(py);
    for old in obj.getattr("locks")?.try_iter()? {
        let old = old?;
        if !old.getattr("lock_key")?.eq(entry.getattr("lock_key")?)? {
            locks.append(old)?;
        }
    }
    locks.append(entry)?;
    let update = PyDict::new(py);
    update.set_item("locks", locks)?;
    let kw = PyDict::new(py);
    kw.set_item("update", update)?;
    obj.call_method("model_copy", (), Some(&kw))
}
#[pyfunction]
fn lock_registry_from_dict<'p>(data: &Obj<'p>) -> PyResult<Obj<'p>> {
    data.py()
        .import(LOCKS)?
        .getattr("LockRegistry")?
        .call_method1("model_validate", (data,))
}
pub fn lock_registry(m: &Bound<'_, PyModule>) -> PyResult<()> {
    imports(m, "typing", &["Any", "Literal", "Optional"])?;
    imports(m, "pydantic", &["BaseModel", "Field"])?;
    m.add(
        "ForceLevel",
        literal(m.py(), &["advisory", "soft", "hard"])?,
    )?;
    model(m, "LockEntry", None)?;
    model(m, "LockRegistry", None)?;
    method(m, "LockRegistry", "get", "", wrap_pyfunction!(get, m)?)?;
    method(
        m,
        "LockRegistry",
        "upsert",
        "",
        wrap_pyfunction!(upsert, m)?,
    )?;
    m.add_function(wrap_pyfunction!(lock_registry_from_dict, m)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_roundtrip_and_upsert_preserve_unrelated_locks_and_original() {
        Python::attach(|py| -> PyResult<()> {
            let module = py.import(LOCKS)?;
            let input = py.import("json")?.call_method1("loads", (r#"{"run_id":"r1","workspace_id":"w1","locks":[{"lock_key":"environment_lock","owner":"karma","force_level":"hard","value":{"loc":"pool"}},{"lock_key":"face_seed","owner":"parzifal","force_level":"soft"}]}"#,))?;
            let original = module.call_method1("lock_registry_from_dict", (input,))?;
            let back = module.call_method1("lock_registry_from_dict", (original.call_method0("model_dump")?,))?;
            assert!(original.eq(&back)?);
            assert!(back.getattr("run_id")?.eq("r1")?);
            assert!(back.call_method1("get", ("missing",))?.is_none());
            let entry = PyDict::new(py);
            entry.set_item("lock_key", "environment_lock")?;
            entry.set_item("owner", "karma")?;
            entry.set_item("force_level", "advisory")?;
            entry.set_item("value", 1)?;
            let replacement = module.getattr("LockEntry")?.call((), Some(&entry))?;
            let updated = back.call_method1("upsert", (&replacement,))?;
            assert!(back.call_method1("get", ("environment_lock",))?.getattr("force_level")?.eq("hard")?);
            let locks = updated.getattr("locks")?;
            assert_eq!(locks.len()?, 2);
            assert!(locks.get_item(0)?.eq(back.call_method1("get", ("face_seed",))?)?);
            assert!(locks.get_item(1)?.is(&replacement));
            assert!(updated.call_method1("get", ("environment_lock",))?.getattr("force_level")?.eq("advisory")?);
            Ok(())
        }).unwrap();
    }
}
