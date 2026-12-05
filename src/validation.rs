use crate::classes::{frozen_classes, instance_method};
use pyo3::{
    exceptions::{PyException, PyTypeError, PyValueError},
    prelude::*,
    types::{PyDict, PyList, PyString, PyTuple},
};
type Obj<'p> = Bound<'p, PyAny>;
const MODULE: &str = "hiob_contracts.envelope_validation";
const EDGES: &str = "hiob_contracts.factory.edge_registry";
const RECEIPTS: &str = "hiob_contracts.factory.karma_edge";
fn none(py: Python<'_>) -> Obj<'_> {
    py.None().into_bound(py)
}
fn repr(v: &Obj<'_>) -> PyResult<String> {
    v.repr()?.extract()
}
fn message(py: Python<'_>, e: &PyErr) -> PyResult<String> {
    e.value(py).str()?.extract()
}
#[pyfunction]
fn violation(obj: &Obj<'_>, contract: &Obj<'_>, errors: &Obj<'_>) -> PyResult<()> {
    let py = obj.py();
    obj.setattr("contract", contract)?;
    let errs = py.get_type::<PyList>().call1((errors,))?;
    obj.setattr("errors", &errs)?;
    let joined = PyString::new(py, "; ")
        .call_method1("join", (errs,))?
        .extract::<String>()?;
    py.get_type::<PyValueError>().call_method1(
        "__init__",
        (
            obj,
            format!(
                "{contract} 계약 위반: {}",
                if joined.is_empty() {
                    "unknown"
                } else {
                    &joined
                }
            ),
        ),
    )?;
    Ok(())
}
#[pyfunction]
fn _resolve<'p>(name: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = name.py();
    let m = py.import(MODULE)?;
    let entry = m.getattr("_REGISTRY")?.call_method1("get", (name,))?;
    if !entry.is_truthy()? {
        return Ok(none(py));
    }
    let module = entry.get_item(0)?;
    let class = entry.get_item(1)?.extract::<String>()?;
    match m
        .call_method1("import_module", (module,))
        .and_then(|m| m.getattr(class))
    {
        Err(err) if err.is_instance_of::<PyException>(py) => Ok(none(py)),
        res => res,
    }
}
#[pyfunction]
fn _parse<'p>(cls: &Obj<'p>, payload: &Obj<'p>) -> PyResult<Obj<'p>> {
    if payload.is_instance(cls)? {
        return Ok(payload.clone());
    }
    if payload.is_instance_of::<PyList>() {
        if cls.hasattr("from_list")? {
            return cls.call_method1("from_list", (payload,));
        }
        return Err(PyTypeError::new_err(format!(
            "{}: list payload인데 from_list 없음",
            cls.getattr("__name__")?
        )));
    }
    if cls.hasattr("from_dict")? {
        return cls.call_method1("from_dict", (payload,));
    }
    if let Ok(dict) = payload.cast::<PyDict>() {
        return cls.call((), Some(dict));
    }
    Err(PyTypeError::new_err(format!(
        "{}: dict/list/from_dict 없이 파싱 불가 (payload type={})",
        cls.getattr("__name__")?,
        payload.get_type().name()?
    )))
}
fn result<'p>(
    contract: &Obj<'p>,
    errs: &Bound<'p, PyList>,
    value: Option<&Obj<'p>>,
) -> PyResult<Obj<'p>> {
    let py = contract.py();
    py.import(MODULE)?.getattr("ValidationResult")?.call1((
        errs.is_empty(),
        contract,
        py.get_type::<PyTuple>().call1((errs,))?,
        value,
    ))
}
fn invalid<'p>(contract: &Obj<'p>, msg: &str) -> PyResult<Obj<'p>> {
    let errs = PyList::new(contract.py(), [msg])?;
    result(contract, &errs, None)
}
#[pyfunction]
fn validate_payload<'p>(contract: &Obj<'p>, payload: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = contract.py();
    let m = py.import(MODULE)?;
    let cls = m.call_method1("_resolve", (contract,))?;
    if cls.is_none() {
        return invalid(
            contract,
            &format!("unknown/unavailable contract: {contract}"),
        );
    }
    let obj = match m.call_method1("_parse", (cls, payload)) {
        Ok(value) => value,
        Err(e) if e.is_instance_of::<PyException>(py) => {
            return invalid(contract, &format!("parse error: {}", message(py, &e)?))
        }
        Err(e) => return Err(e),
    };
    let errors = PyList::empty(py);
    let check = py
        .import("builtins")?
        .call_method1("getattr", (&obj, "validate", py.None()))?;
    if check.is_callable() && !obj.is_instance(&m.getattr("BaseModel")?)? {
        let validation = check.call0().and_then(|v| {
            if v.is_truthy()? {
                errors.call_method1("extend", (v,)).map(|_| ())
            } else {
                Ok(())
            }
        });
        if let Err(e) = validation {
            if !e.is_instance_of::<PyException>(py) {
                return Err(e);
            }
            errors.call_method0("clear")?;
            errors.append(format!("validate() raised: {}", message(py, &e)?))?;
        }
    }
    result(contract, &errors, Some(&obj))
}
fn ensure<'p>(r: &Obj<'p>) -> PyResult<Obj<'p>> {
    if !r.getattr("ok")?.is_truthy()? {
        let m = r.py().import(MODULE)?;
        let errs = r.py().get_type::<PyList>().call1((r.getattr("errors")?,))?;
        return Err(PyErr::from_value(m.call_method1(
            "ContractViolation",
            (r.getattr("contract")?, errs),
        )?));
    }
    r.getattr("obj")
}
#[pyfunction]
fn ensure_valid<'p>(contract: &Obj<'p>, payload: &Obj<'p>) -> PyResult<Obj<'p>> {
    ensure(
        &contract
            .py()
            .import(MODULE)?
            .call_method1("validate_payload", (contract, payload))?,
    )
}
#[pyfunction]
fn registered_contracts(py: Python<'_>) -> PyResult<Obj<'_>> {
    let sorted = py
        .import("builtins")?
        .call_method1("sorted", (py.import(MODULE)?.getattr("_REGISTRY")?,))?;
    py.get_type::<PyTuple>().call1((sorted,))
}
#[pyfunction]
fn validate_edge_target<'p>(edge_id: &Obj<'p>, payload: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = edge_id.py();
    let m = py.import(MODULE)?;
    let e = py.import(EDGES)?.call_method1("get_edge", (edge_id,))?;
    if e.is_none() {
        return invalid(
            edge_id,
            &format!("unknown edge_id: {edge_id} (not in edge_registry)"),
        );
    }
    let contract = e.getattr("target_contract")?;
    let r = m.call_method1("validate_payload", (&contract, payload))?;
    let ok = r.getattr("ok")?.is_truthy()?;
    m.getattr("ValidationResult")?.call1((
        ok,
        format!("{edge_id}:{contract}"),
        if ok {
            PyTuple::empty(py).into_any()
        } else {
            r.getattr("errors")?
        },
        r.getattr("obj")?,
    ))
}
#[pyfunction]
fn ensure_edge_target<'p>(edge_id: &Obj<'p>, payload: &Obj<'p>) -> PyResult<Obj<'p>> {
    ensure(
        &edge_id
            .py()
            .import(MODULE)?
            .call_method1("validate_edge_target", (edge_id, payload))?,
    )
}
#[pyfunction]
fn edge_target_contracts(py: Python<'_>) -> PyResult<Bound<'_, PyDict>> {
    let out = PyDict::new(py);
    for e in py.import(EDGES)?.getattr("EDGES")?.try_iter()? {
        let e = e?;
        out.set_item(e.getattr("edge_id")?, e.getattr("target_contract")?)?;
    }
    Ok(out)
}
#[pyfunction]
fn unvalidated_edge_targets(py: Python<'_>) -> PyResult<Bound<'_, PyTuple>> {
    let m = py.import(MODULE)?;
    let registry = m.getattr("_REGISTRY")?;
    let mut missing = Vec::new();
    for p in m
        .call_method0("edge_target_contracts")?
        .call_method0("items")?
        .try_iter()?
    {
        let p = p?;
        if !registry.contains(p.get_item(1)?)? {
            missing.push(p.get_item(0)?);
        }
    }
    PyTuple::new(py, missing)
}
fn utc_bound<'p>(m: &Bound<'p, PyModule>, dt: &Obj<'p>) -> PyResult<Obj<'p>> {
    if dt.getattr("tzinfo")?.is_truthy()? {
        return Ok(dt.clone());
    }
    let kw = PyDict::new(m.py());
    kw.set_item("tzinfo", m.getattr("timezone")?.getattr("utc")?)?;
    dt.call_method("replace", (), Some(&kw))
}
#[pyfunction]
fn _parse_iso<'p>(ts: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = ts.py();
    if !ts.is_truthy()? || !ts.is_instance_of::<PyString>() {
        return Ok(none(py));
    }
    let m = py.import(MODULE)?;
    let iso = ts.call_method1("replace", ("Z", "+00:00"))?;
    match m
        .getattr("datetime")?
        .call_method1("fromisoformat", (iso,))
        .and_then(|dt| utc_bound(&m, &dt))
    {
        Err(e) if e.is_instance_of::<PyValueError>(py) => Ok(none(py)),
        res => res,
    }
}
#[pyfunction]
fn _normalized_now<'p>(now: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = now.py();
    let m = py.import(MODULE)?;
    let dt = m.getattr("datetime")?;
    if !now.is_none() {
        if now.is_instance(&dt)? {
            return utc_bound(&m, now);
        }
        let val = m.call_method1("_parse_iso", (now.str()?,))?;
        if val.is_truthy()? {
            return Ok(val);
        }
    }
    dt.call_method1("now", (m.getattr("timezone")?.getattr("utc")?,))
}
fn mismatch(
    errors: &Bound<'_, PyList>,
    field: &str,
    want: &Obj<'_>,
    got: &Obj<'_>,
) -> PyResult<()> {
    if got.ne(want)? {
        errors.append(format!(
            "{field} mismatch: expected {}, got {}",
            repr(want)?,
            repr(got)?
        ))?;
    }
    Ok(())
}
#[pyfunction]
fn _append_karma_target_errors(
    obj: &Obj<'_>,
    edge: &Obj<'_>,
    errors: &Bound<'_, PyList>,
) -> PyResult<()> {
    let py = obj.py();
    let t = obj.getattr("target_contract")?;
    mismatch(
        errors,
        "target_contract.name",
        &edge.getattr("target_contract")?,
        &t.getattr("name")?,
    )?;
    if obj.getattr("edge_id")?.eq("p2a")? {
        mismatch(
            errors,
            "target_contract.version",
            PyString::new(py, "v3").as_any(),
            &t.getattr("version")?,
        )?;
        let signature = py
            .import("hiob_contracts.ares_create_script_v3")?
            .call_method0("ares_p2a_target_projection_v3_schema_digest")?;
        mismatch(
            errors,
            "target_contract.schema_digest",
            &signature,
            &t.getattr("schema_digest")?,
        )?;
    }
    Ok(())
}
#[pyfunction]
fn _append_karma_mapper_errors(obj: &Obj<'_>, errors: &Bound<'_, PyList>) -> PyResult<()> {
    let py = obj.py();
    let mapper = obj.getattr("mapper")?;
    let b = py.import("builtins")?;
    let planet = b.call_method1("getattr", (&mapper, "planet", py.None()))?;
    let node = b.call_method1("getattr", (&mapper, "node_id", py.None()))?;
    if planet.ne("karma")? {
        errors.append(format!(
            "mapper.origin planet must be 'karma', got {}",
            repr(&planet)?
        ))?;
    }
    let want = py.import(MODULE)?.getattr("_KARMA_MAPPER_NODE")?;
    if node.ne(&want)? {
        errors.append(format!(
            "mapper.node_id must be {}, got {}",
            repr(&want)?,
            repr(&node)?
        ))?;
    }
    Ok(())
}
#[pyfunction]
fn _append_source_digest_errors(
    obj: &Obj<'_>,
    expected_source_digests: &Obj<'_>,
    errors: &Bound<'_, PyList>,
) -> PyResult<()> {
    if expected_source_digests.is_none() {
        return Ok(());
    }
    let py = obj.py();
    let ctor = py.get_type::<PyTuple>();
    let got = ctor.call1((obj.getattr("source_output_digests")?,))?;
    let expected = ctor.call1((expected_source_digests,))?;
    if got.eq(&expected)? {
        return Ok(());
    }
    let missing = PyList::empty(py);
    for d in expected.try_iter()? {
        let d = d?;
        if !got.contains(&d)? {
            missing.append(d)?;
        }
    }
    if missing.is_empty() {
        errors.append("source_output_digests order/set mismatch vs expected")?;
    } else {
        errors.append(format!("source_output_digests missing expected: {missing}"))?;
    }
    Ok(())
}
#[pyfunction(signature=(obj,*,max_age_seconds,now,errors))]
fn _append_freshness_errors(
    obj: &Obj<'_>,
    max_age_seconds: &Obj<'_>,
    now: &Obj<'_>,
    errors: &Bound<'_, PyList>,
) -> PyResult<()> {
    if max_age_seconds.is_none() {
        return Ok(());
    }
    let py = obj.py();
    let m = py.import(MODULE)?;
    let ts = obj.getattr("created_at")?;
    let created = m.call_method1("_parse_iso", (&ts,))?;
    if created.is_none() {
        errors.append(format!("created_at unparseable: {}", repr(&ts)?))?;
        return Ok(());
    }
    let age = m
        .call_method1("_normalized_now", (now,))?
        .sub(created)?
        .call_method0("total_seconds")?;
    let builtins = py.import("builtins")?;
    let max_age = builtins
        .call_method1("float", (max_age_seconds,))?
        .extract::<f64>()?;
    if !max_age.is_finite() || max_age < 0.0 {
        errors.append("max_age_seconds must be a finite non-negative number")?;
        return Ok(());
    }
    if age.gt(max_age)? {
        errors.append(format!(
            "receipt stale: age={}s > max_age_seconds={max_age_seconds}",
            builtins.call_method1("format", (&age, ".0f"))?
        ))?;
    }
    if age.lt(-60)? {
        errors.append(format!(
            "receipt created_at in the future (age={}s)",
            builtins.call_method1("format", (&age, ".0f"))?
        ))?;
    }
    Ok(())
}
#[pyfunction]
fn _append_accepted_target_errors(
    obj: &Obj<'_>,
    edge: &Obj<'_>,
    errors: &Bound<'_, PyList>,
) -> PyResult<()> {
    if obj.getattr("decision")?.ne("accepted")? {
        return Ok(());
    }
    let input = obj.getattr("target_input")?;
    if !input.is_truthy()? {
        errors.append("accepted receipt missing target_input")?;
        return Ok(());
    }
    if edge.is_none() {
        return Ok(());
    }
    let r = obj.py().import(MODULE)?.call_method1(
        "validate_payload",
        (edge.getattr("target_contract")?, input),
    )?;
    if !r.getattr("ok")?.is_truthy()? {
        for e in r.getattr("errors")?.try_iter()? {
            errors.append(format!("target_input: {}", e?))?;
        }
    }
    Ok(())
}
fn default_age() -> Py<PyAny> {
    Python::attach(|py| 86400i32.into_pyobject(py).unwrap().into_any().unbind())
}
#[pyfunction(signature=(receipt,*,expected_edge_id=None,expected_source_digests=None,max_age_seconds=default_age(),now=None),text_signature="(receipt, *, expected_edge_id=None, expected_source_digests=None, max_age_seconds=86400, now=None)")]
fn verify_karma_edge_receipt<'p>(
    receipt: &Obj<'p>,
    expected_edge_id: Option<&Obj<'p>>,
    expected_source_digests: Option<&Obj<'p>>,
    max_age_seconds: Py<PyAny>,
    now: Option<&Obj<'p>>,
) -> PyResult<Obj<'p>> {
    let py = receipt.py();
    let contract = PyString::new(py, "KarmaEdgeReceipt");
    let rmod = py.import(RECEIPTS)?;
    let cls = rmod.getattr("KarmaEdgeReceipt")?;
    let errs = PyList::empty(py);
    let obj = if receipt.is_instance(&cls)? {
        // Validate a plain field snapshot so updated or nested mutable SDK models face
        // the same receipt checks as incoming JSON. Keep valid caller object identity.
        let validated = receipt
            .call_method0("model_dump")
            .and_then(|data| cls.call_method1("model_validate", (data,)));
        if let Err(e) = validated {
            if !e.is_instance_of::<PyException>(py) {
                return Err(e);
            }
            return invalid(
                contract.as_any(),
                &format!("parse error: {}", message(py, &e)?),
            );
        }
        receipt.clone()
    } else if receipt.is_instance_of::<PyDict>() {
        match cls.call_method1("model_validate", (receipt,)) {
            Ok(v) => v,
            Err(e) if e.is_instance_of::<PyException>(py) => {
                return invalid(
                    contract.as_any(),
                    &format!("parse error: {}", message(py, &e)?),
                )
            }
            Err(e) => return Err(e),
        }
    } else {
        return invalid(
            contract.as_any(),
            &format!("unsupported receipt type: {}", receipt.get_type().name()?),
        );
    };
    let id = obj.getattr("edge_id")?;
    let edge = py.import(EDGES)?.call_method1("get_edge", (&id,))?;
    if edge.is_none() {
        errs.append(format!("unknown edge_id: {id}"))?;
    } else {
        _append_karma_target_errors(&obj, &edge, &errs)?;
    }
    if let Some(expected) = expected_edge_id {
        mismatch(&errs, "edge_id", expected, &id)?;
    }
    _append_karma_mapper_errors(&obj, &errs)?;
    _append_source_digest_errors(&obj, expected_source_digests.unwrap_or(&none(py)), &errs)?;
    _append_freshness_errors(
        &obj,
        max_age_seconds.bind(py),
        now.unwrap_or(&none(py)),
        &errs,
    )?;
    _append_accepted_target_errors(&obj, &edge, &errs)?;
    result(contract.as_any(), &errs, Some(&obj))
}
#[pyfunction(signature=(receipt,**kwargs))]
fn ensure_karma_edge_receipt<'p>(
    receipt: &Obj<'p>,
    kwargs: Option<&Bound<'p, PyDict>>,
) -> PyResult<Obj<'p>> {
    ensure(&receipt.py().import(MODULE)?.call_method(
        "verify_karma_edge_receipt",
        (receipt,),
        kwargs,
    )?)
}
pub fn install(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    for (path, names) in [
        ("typing", &["Any"][..]),
        ("dataclasses", &["dataclass"][..]),
        ("datetime", &["datetime", "timezone"][..]),
        ("importlib", &["import_module"][..]),
        ("pydantic", &["BaseModel"][..]),
    ] {
        let src = py.import(path)?;
        for &n in names {
            m.add(n, src.getattr(n)?)?;
        }
    }
    let attrs = PyDict::new(py);
    attrs.set_item("__module__", m.name()?)?;
    attrs.set_item(
        "__init__",
        instance_method(
            m,
            "ContractViolation",
            "__init__",
            wrap_pyfunction!(violation, m)?.into_any(),
        )?,
    )?;
    m.add(
        "ContractViolation",
        py.import("builtins")?.call_method1(
            "type",
            ("ContractViolation", (py.get_type::<PyValueError>(),), attrs),
        )?,
    )?;
    frozen_classes(m, include_str!("schema/envelope_validation.json"))?;
    for (n, v) in [
        ("_ALL_BEAT_VIDEO_MODULE", "hiob_contracts.all_beat_video"),
        (
            "_STORYBOARD_TWO_STAGE_MODULE",
            "hiob_contracts.storyboard_two_stage_v1",
        ),
        (
            "_EDGE_TARGET_INPUTS_MODULE",
            "hiob_contracts.edge_target_inputs",
        ),
        (
            "_PLANET_ENVELOPES_MODULE",
            "hiob_contracts.planet_envelopes",
        ),
        ("_KARMA_MAPPER_NODE", "karma.edge.refine"),
    ] {
        m.add(n, v)?;
    }
    m.add("_DEFAULT_MAX_AGE_SECONDS", 86400)?;
    let registry = PyDict::new(py);
    let source = py
        .import("json")?
        .call_method1("loads", (include_str!("schema/contract_registry.json"),))?
        .cast_into::<PyDict>()?;
    for (k, v) in source.iter() {
        registry.set_item(k, py.get_type::<PyTuple>().call1((v,))?)?;
    }
    m.add("_REGISTRY", registry)?;
    m.add_function(wrap_pyfunction!(_resolve, m)?)?;
    m.add_function(wrap_pyfunction!(_parse, m)?)?;
    m.add_function(wrap_pyfunction!(validate_payload, m)?)?;
    m.add_function(wrap_pyfunction!(ensure_valid, m)?)?;
    m.add_function(wrap_pyfunction!(registered_contracts, m)?)?;
    m.add_function(wrap_pyfunction!(validate_edge_target, m)?)?;
    m.add_function(wrap_pyfunction!(ensure_edge_target, m)?)?;
    m.add_function(wrap_pyfunction!(edge_target_contracts, m)?)?;
    m.add_function(wrap_pyfunction!(unvalidated_edge_targets, m)?)?;
    m.add_function(wrap_pyfunction!(_parse_iso, m)?)?;
    m.add_function(wrap_pyfunction!(_append_karma_target_errors, m)?)?;
    m.add_function(wrap_pyfunction!(_append_karma_mapper_errors, m)?)?;
    m.add_function(wrap_pyfunction!(_append_source_digest_errors, m)?)?;
    m.add_function(wrap_pyfunction!(_normalized_now, m)?)?;
    m.add_function(wrap_pyfunction!(_append_freshness_errors, m)?)?;
    m.add_function(wrap_pyfunction!(_append_accepted_target_errors, m)?)?;
    m.add_function(wrap_pyfunction!(verify_karma_edge_receipt, m)?)?;
    m.add_function(wrap_pyfunction!(ensure_karma_edge_receipt, m)?)?;
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_registered_edge_checks_its_payload_and_reports_receipt_scope_and_freshness() {
        Python::attach(|py| -> PyResult<()> {
            let m = py.import(MODULE)?;
            let fixture = py.import("json")?.call_method1(
                "loads",
                (include_str!("../tests/native/validation-adapter.json"),),
            )?;
            let list = py.get_type::<PyList>();
            assert!(list
                .call1((m.call_method0("registered_contracts")?,))?
                .eq(fixture.get_item("registry")?)?);
            assert!(m
                .call_method0("edge_target_contracts")?
                .eq(fixture.get_item("contracts")?)?);
            assert_eq!(m.call_method0("unvalidated_edge_targets")?.len()?, 0);
            for row in fixture.get_item("payloads")?.try_iter()? {
                let row = row?;
                let api = row.get_item("api")?.extract::<String>()?;
                let name = row.get_item("name")?;
                let data = row.get_item("input")?;
                let result = m.call_method1(&api, (&name, &data))?;
                assert!(
                    result.getattr("ok")?.eq(row.get_item("ok")?)?
                        && result.getattr("contract")?.eq(row.get_item("contract")?)?
                );
                assert!(list
                    .call1((result.getattr("errors")?,))?
                    .eq(row.get_item("errors")?)?);
                let check = m.call_method1(
                    if api == "validate_payload" {
                        "ensure_valid"
                    } else {
                        "ensure_edge_target"
                    },
                    (&name, &data),
                );
                if row.get_item("ok")?.is_truthy()? {
                    assert!(check.is_ok());
                } else {
                    assert!(check
                        .unwrap_err()
                        .is_instance(py, &m.getattr("ContractViolation")?));
                }
            }
            for row in fixture.get_item("receipts")?.try_iter()? {
                let row = row?;
                let payload = row.get_item("input")?;
                let kw = row.get_item("kwargs")?.cast_into::<PyDict>()?;
                let result = m.call_method("verify_karma_edge_receipt", (&payload,), Some(&kw))?;
                assert!(result.getattr("ok")?.eq(row.get_item("ok")?)?, "{row}");
                assert!(
                    list.call1((result.getattr("errors")?,))?
                        .eq(row.get_item("errors")?)?,
                    "{row}"
                );
            }
            let case = fixture.get_item("receipts")?.get_item(0)?;
            let payload = case.get_item("input")?;
            let receipt = py
                .import(RECEIPTS)?
                .getattr("KarmaEdgeReceipt")?
                .call_method1("model_validate", (payload,))?;
            let kw = case.get_item("kwargs")?.cast_into::<PyDict>()?;
            assert!(m
                .call_method("ensure_karma_edge_receipt", (&receipt,), Some(&kw))?
                .is(&receipt));
            let update = PyDict::new(py);
            update.set_item("target_input_digest", format!("sha256:{}", "0".repeat(64)))?;
            let copy = PyDict::new(py);
            copy.set_item("update", update)?;
            let modified = receipt.call_method("model_copy", (), Some(&copy))?;
            let denied = m.call_method("verify_karma_edge_receipt", (modified,), Some(&kw))?;
            assert!(!denied.getattr("ok")?.is_truthy()?);
            assert!(denied
                .getattr("errors")?
                .str()?
                .extract::<String>()?
                .contains("target_input_digest does not match target_input"));
            for (field, invalid) in [
                ("workspace_id", PyString::new(py, "").into_any()),
                ("source_output_digests", PyTuple::empty(py).into_any()),
            ] {
                let update = PyDict::new(py);
                update.set_item(field, invalid)?;
                let copy = PyDict::new(py);
                copy.set_item("update", update)?;
                let changed = receipt.call_method("model_copy", (), Some(&copy))?;
                assert!(!m
                    .call_method("verify_karma_edge_receipt", (changed,), Some(&kw))?
                    .getattr("ok")?
                    .is_truthy()?);
            }
            let kw = kw.copy()?;
            kw.set_item("max_age_seconds", f64::NAN)?;
            assert!(!m
                .call_method("verify_karma_edge_receipt", (receipt,), Some(&kw))?
                .getattr("ok")?
                .is_truthy()?);
            Ok(())
        })
        .unwrap()
    }
}
