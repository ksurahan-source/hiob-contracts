use crate::classes::literal;
use crate::factory_models::{check_digests, imports, method, model, register};
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyList};
type Obj<'p> = Bound<'p, PyAny>;
const MODULE: &str = "hiob_contracts.factory.karma_edge";

#[pyfunction(signature=(*,run_id,factory_revision,edge_id,source_output_digests,target_schema_digest,policy_digest))]
fn derive_idempotency_key<'p>(
    py: Python<'p>,
    run_id: &Obj<'p>,
    factory_revision: &Obj<'p>,
    edge_id: &Obj<'p>,
    source_output_digests: &Obj<'p>,
    target_schema_digest: &Obj<'p>,
    policy_digest: &Obj<'p>,
) -> PyResult<String> {
    let m = py.import(MODULE)?;
    let sources = py.get_type::<PyList>().call1((source_output_digests,))?;
    let material = PyList::new(
        py,
        [
            run_id,
            factory_revision,
            edge_id,
            &sources,
            target_schema_digest,
            policy_digest,
        ],
    )?;
    let bytes = m
        .call_method1("canonical_json", (material,))?
        .call_method1("encode", ("utf-8",))?;
    let hex = m
        .getattr("hashlib")?
        .call_method1("sha256", (bytes,))?
        .call_method0("hexdigest")?;
    Ok(format!("sha256:{hex}"))
}
fn digest<'p>(obj: &Obj<'p>, name: &str, label: &str) -> PyResult<Obj<'p>> {
    obj.py()
        .import(MODULE)?
        .call_method1("assert_digest", (obj.getattr(name)?, label))?;
    Ok(obj.clone())
}
#[pyfunction]
fn policy<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    digest(obj, "digest", "policy.digest")
}
#[pyfunction]
fn transform<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    digest(obj, "value_digest", "transform.value_digest")
}
#[pyfunction]
fn mapper<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    digest(obj, "policy_digest", "mapper.policy_digest")
}

#[pyfunction]
fn refine<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = obj.py();
    let sources = obj.getattr("sources")?;
    if !sources.is_truthy()? {
        return Err(PyValueError::new_err(
            "refine request requires at least one source output",
        ));
    }
    let digests = PyList::empty(py);
    for src in sources.try_iter()? {
        digests.append(src?.getattr("output_digest")?)?
    }
    let kw = PyDict::new(py);
    for field in ["run_id", "factory_revision", "edge_id"] {
        kw.set_item(field, obj.getattr(field)?)?;
    }
    kw.set_item("source_output_digests", digests)?;
    kw.set_item(
        "target_schema_digest",
        obj.getattr("target")?
            .getattr("input_contract")?
            .getattr("schema_digest")?,
    )?;
    kw.set_item("policy_digest", obj.getattr("policy")?.getattr("digest")?)?;
    let expected = py
        .import(MODULE)?
        .call_method("derive_idempotency_key", (), Some(&kw))?;
    if !obj.getattr("idempotency_key")?.eq(expected)? {
        return Err(PyValueError::new_err(
            "idempotency_key does not match derived key for this edge",
        ));
    }
    Ok(obj.clone())
}
#[pyfunction]
fn _assert_source_output_digests(obj: &Obj<'_>) -> PyResult<()> {
    if !obj.getattr("source_output_digests")?.is_truthy()? {
        return Err(PyValueError::new_err(
            "receipt must reference at least one source output digest",
        ));
    }
    check_digests(
        &obj.py().import(MODULE)?,
        obj,
        &["source_output_digests"],
        "source_output_digest malformed",
    )
}
#[pyfunction]
fn _assert_decision_payload(obj: &Obj<'_>) -> PyResult<()> {
    let mut has_error = false;
    for violation in obj.getattr("violations")?.try_iter()? {
        if violation?.getattr("severity")?.eq("error")? {
            has_error = true;
            break;
        }
    }
    let decision = obj.getattr("decision")?;
    let data = obj.getattr("target_input")?;
    let digest = obj.getattr("target_input_digest")?;
    if decision.eq("accepted")? {
        if has_error {
            return Err(PyValueError::new_err(
                "accepted receipt cannot carry error-severity violations",
            ));
        }
        if data.is_none() || digest.is_none() {
            return Err(PyValueError::new_err(
                "accepted receipt must carry target_input + target_input_digest",
            ));
        }
        if !digest.eq(obj
            .py()
            .import(MODULE)?
            .call_method1("sha256_digest", (data,))?)?
        {
            return Err(PyValueError::new_err(
                "target_input_digest does not match target_input",
            ));
        }
    } else if !data.is_none() || !digest.is_none() {
        return Err(PyValueError::new_err(format!(
            "{decision} receipt must not carry a target_input projection"
        )));
    }
    Ok(())
}
#[pyfunction]
fn receipt<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    if !obj
        .getattr("workspace_id")?
        .call_method0("strip")?
        .is_truthy()?
    {
        return Err(PyValueError::new_err(
            "receipt workspace_id must not be blank",
        ));
    }
    obj.call_method0("_assert_source_output_digests")?;
    obj.call_method0("_assert_decision_payload")?;
    Ok(obj.clone())
}
#[pyfunction]
fn authorizes(obj: &Obj<'_>, target_input_digest: &Obj<'_>) -> PyResult<bool> {
    if !obj.getattr("decision")?.eq("accepted")? {
        return Ok(false);
    }
    let digest = obj.getattr("target_input_digest")?;
    Ok(!digest.is_none() && digest.eq(target_input_digest)?)
}
pub fn karma_edge(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    register(
        m,
        &["Any", "Literal"],
        &[
            "Digest",
            "assert_digest",
            "canonical_json",
            "is_digest",
            "sha256_digest",
        ],
    )?;
    m.add("hashlib", py.import("hashlib")?)?;
    imports(
        m,
        "hiob_contracts.factory.planet_output",
        &["ContractRef", "PlanetOutput"],
    )?;
    for (label, values) in [
        ("EdgeDecision", &["accepted", "blocked", "needs_human"][..]),
        (
            "TransformOp",
            &["copy", "rename", "normalize", "derive", "drop"][..],
        ),
        (
            "TransformOrigin",
            &[
                "source",
                "deterministic_rule",
                "karma_inference",
                "human_override",
            ][..],
        ),
        ("ViolationSeverity", &["error", "warning"][..]),
    ] {
        m.add(label, literal(py, values)?)?;
    }
    m.add_function(wrap_pyfunction!(derive_idempotency_key, m)?)?;
    for (class, rule) in [
        ("TargetRef", None),
        ("PolicyRef", Some(wrap_pyfunction!(policy, m)?)),
        ("KarmaRefineRequest", Some(wrap_pyfunction!(refine, m)?)),
        ("TransformLogEntry", Some(wrap_pyfunction!(transform, m)?)),
        ("EdgeViolation", None),
        ("MapperRef", Some(wrap_pyfunction!(mapper, m)?)),
        ("KarmaEdgeReceipt", Some(wrap_pyfunction!(receipt, m)?)),
    ] {
        model(m, class, rule.map(|f| ("_check", f)))?;
    }
    for (name, func) in [
        (
            "_assert_source_output_digests",
            wrap_pyfunction!(_assert_source_output_digests, m)?,
        ),
        (
            "_assert_decision_payload",
            wrap_pyfunction!(_assert_decision_payload, m)?,
        ),
        ("authorizes", wrap_pyfunction!(authorizes, m)?),
    ] {
        method(m, "KarmaEdgeReceipt", name, "", func)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use pyo3::types::PyTuple;
    #[test]
    fn historical_factory_models_and_authority_decisions() {
        Python::attach(|py| -> PyResult<()> {
            let sdk = py.import("hiob_contracts.factory")?;
            let json = py.import("json")?;
            let cases = json.call_method1(
                "loads",
                (include_str!("../tests/native/factory-models.json"),),
            )?;
            let dump = PyDict::new(py);
            dump.set_item("by_alias", true)?;
            dump.set_item("mode", "json")?;
            for item in cases.try_iter()? {
                let case = item?.cast_into::<PyDict>()?;
                let field = |key: &str| case.as_any().get_item(key);
                let class = field("class")?.extract::<String>()?;
                let cls = sdk.getattr(&class)?;
                let result = cls.call_method1("model_validate", (field("input")?,));
                if let Some(errors) = case.get_item("errors")? {
                    let exc = result.unwrap_err();
                    assert!(
                        exc.is_instance(py, &py.import("pydantic")?.getattr("ValidationError")?)
                    );
                    let actual = exc.value(py).call_method0("errors")?;
                    assert_eq!(actual.len()?, errors.len()?, "{case}");
                    for i in 0..errors.len()? {
                        let a = actual.get_item(i)?;
                        let e = errors.get_item(i)?;
                        for k in ["type", "msg"] {
                            assert!(a.get_item(k)?.eq(e.get_item(k)?)?, "{case}");
                        }
                        let loc = py.get_type::<PyList>().call1((a.get_item("loc")?,))?;
                        assert!(loc.eq(e.get_item("loc")?)?, "{case}");
                    }
                    continue;
                }
                let value = result?;
                assert!(
                    value
                        .call_method("model_dump", (), Some(&dump))?
                        .eq(field("output")?)?,
                    "{case}"
                );
                if let Some(calls) = case.get_item("calls")? {
                    for call in calls.try_iter()? {
                        let call = call?;
                        let args = py
                            .get_type::<PyTuple>()
                            .call1((call.get_item("args")?,))?
                            .cast_into::<PyTuple>()?;
                        let kw = call.get_item("kw")?.cast_into::<PyDict>()?;
                        assert!(value
                            .call_method("authorizes", args, Some(&kw))?
                            .eq(call.get_item("result")?)?);
                    }
                }
                if let Some(props) = case.get_item("properties")? {
                    for (k, v) in props.cast::<PyDict>()? {
                        assert!(value.getattr(k.extract::<String>()?)?.eq(v)?);
                    }
                }
                if let Some(verify) = case.get_item("verify")? {
                    assert!(value.call_method0("verify")?.eq(verify)?);
                    let kw = field("input")?.cast_into::<PyDict>()?.copy()?;
                    for k in ["output_digest", "payload_digest", "schema"] {
                        kw.del_item(k)?;
                    }
                    kw.set_item("contract", value.getattr("contract")?)?;
                    let rebuilt = cls.call_method("build", (), Some(&kw))?;
                    assert!(rebuilt.eq(&value)?);
                    kw.set_item("producer", PyDict::new(py))?;
                    assert!(cls.call_method("build", (), Some(&kw)).is_err());
                }
            }
            let rows = json.call_method1(
                "loads",
                (include_str!("../tests/native/factory-edges.json"),),
            )?;
            let edges = sdk.getattr("EDGES")?;
            assert_eq!(rows.len()?, edges.len()?);
            let required = sdk.call_method0("required_edges")?;
            for i in 0..edges.len()? {
                let row = edges.get_item(i)?;
                assert!(py
                    .import("dataclasses")?
                    .call_method1("asdict", (&row,))?
                    .eq(rows.get_item(i)?)?);
                assert!(sdk
                    .call_method1("get_edge", (row.getattr("edge_id")?,))?
                    .is(&row));
                assert_eq!(
                    required.contains(&row)?,
                    row.getattr("criticality")?.eq("required")?
                );
                for source in row
                    .getattr("source_planet")?
                    .call_method1("split", ("+",))?
                    .try_iter()?
                {
                    assert!(sdk
                        .call_method1(
                            "is_registered_edge",
                            (source?, row.getattr("target_planet")?)
                        )?
                        .is_truthy()?);
                }
            }
            for pair in [("janus", "hephaestus"), ("ares", "atropos")] {
                assert!(!sdk.call_method1("is_registered_edge", pair)?.is_truthy()?);
            }
            let kw = PyDict::new(py);
            for k in ["run_id", "edge_id", "policy_digest", "target_schema_digest"] {
                kw.set_item(k, k)?;
            }
            kw.set_item("factory_revision", 0)?;
            kw.set_item("source_output_digests", ["a", "b"])?;
            let k = sdk.call_method("derive_idempotency_key", (), Some(&kw))?;
            assert!(sdk.call_method1("is_digest", (&k,))?.is_truthy()?);
            assert!(k.eq(sdk.call_method("derive_idempotency_key", (), Some(&kw))?)?);
            kw.set_item("source_output_digests", ["b", "a"])?;
            assert!(!k.eq(sdk.call_method("derive_idempotency_key", (), Some(&kw))?)?);
            let unordered = json.call_method1("loads", (r#"{"b":1,"a":{"y":2,"x":1}}"#,))?;
            assert!(sdk
                .call_method1("canonical_json", (unordered,))?
                .eq(r#"{"a":{"x":1,"y":2},"b":1}"#)?);
            assert!(!sdk
                .call_method1("canonical_json", ([3, 1, 2],))?
                .eq(sdk.call_method1("canonical_json", ([1, 2, 3],))?)?);
            for n in [f64::INFINITY, f64::NAN] {
                let err = sdk.call_method1("canonical_json", ([n],)).unwrap_err();
                assert!(err.is_instance(
                    py,
                    &py.import("hiob_contracts.factory.digest")?
                        .getattr("DigestError")?
                ));
            }
            Ok(())
        })
        .unwrap();
    }
}
