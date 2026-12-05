use crate::classes::{frozen_classes, instance_method};
use pyo3::{
    exceptions::{PyAttributeError, PyTypeError, PyValueError},
    prelude::*,
    types::{PyBool, PyDict, PyFrozenSet, PyInt, PyList, PySet, PyString, PyTuple},
};
type Obj<'p> = Bound<'p, PyAny>;
const MOD: &str = "hiob_contracts.beat_coverage";
const LANE: &str = "BeatLaneTerminalReceiptV1";
const COVER: &str = "BeatCoverageV1";
const LANES: &[&str] = &["athena", "orpheus_vo", "atropos"];
const SCOPE: &[&str] = &["run_id", "workspace_id", "package_digest", "plan_digest"];
fn check(ok: bool, msg: impl Into<String>) -> PyResult<()> {
    if ok {
        Ok(())
    } else {
        Err(PyValueError::new_err(msg.into()))
    }
}
#[pyfunction]
fn _nonblank(value: &Obj<'_>) -> PyResult<bool> {
    Ok(value.is_instance_of::<PyString>() && value.call_method0("strip")?.is_truthy()?)
}
#[pyfunction]
fn _is_array(value: &Obj<'_>) -> bool {
    value.is_instance_of::<PyList>() || value.is_instance_of::<PyTuple>()
}
fn integer(value: &Obj<'_>) -> bool {
    value.is_instance_of::<PyInt>() && !value.is_instance_of::<PyBool>()
}
fn digest(value: &Obj<'_>) -> PyResult<bool> {
    Ok(value.is_instance_of::<PyString>()
        && value
            .py()
            .import(MOD)?
            .call_method1("is_digest", (value,))?
            .is_truthy()?)
}
#[pyfunction(signature=(value,*,name,accepted))]
fn _strict_object<'p>(
    value: &Obj<'p>,
    name: &str,
    accepted: &Obj<'p>,
) -> PyResult<Bound<'p, PyDict>> {
    let d = value
        .cast::<PyDict>()
        .map_err(|_| PyValueError::new_err(format!("{name} must be an object")))?;
    let mut unknown = Vec::new();
    for k in d.keys() {
        if !accepted.contains(&k)? {
            unknown.push(k.repr()?.extract::<String>()?)
        }
    }
    unknown.sort();
    check(
        unknown.is_empty(),
        format!("{name} contains unknown fields: {}", unknown.join(", ")),
    )?;
    d.copy()
}
#[pyfunction(signature=(value,*,name,required))]
fn _require_fields(value: &Obj<'_>, name: &str, required: &Obj<'_>) -> PyResult<()> {
    let mut missing = Vec::new();
    for f in required.try_iter()? {
        let f = f?;
        if !value.contains(&f)? {
            missing.push(f.extract::<String>()?)
        }
    }
    missing.sort();
    check(
        missing.is_empty(),
        format!("{name} is missing required fields: {}", missing.join(", ")),
    )
}
#[pyfunction(signature=(value,*,name,fields_to_check))]
fn _require_string_fields(value: &Obj<'_>, name: &str, fields_to_check: &Obj<'_>) -> PyResult<()> {
    let mut wrong = Vec::new();
    for f in fields_to_check.try_iter()? {
        let f = f?;
        if !value.get_item(&f)?.is_instance_of::<PyString>() {
            wrong.push(f.extract::<String>()?)
        }
    }
    check(
        wrong.is_empty(),
        format!("{name} fields must be strings: {}", wrong.join(", ")),
    )
}
fn strict<'p>(cls: &Obj<'p>, input: &Obj<'p>, name: &str) -> PyResult<Bound<'p, PyDict>> {
    let allowed = cls.getattr("__dataclass_fields__")?;
    _strict_object(input, name, &allowed)
}
fn add_default(d: &Bound<'_, PyDict>, k: &str, v: &Obj<'_>) -> PyResult<()> {
    d.call_method1("setdefault", (k, v))?;
    Ok(())
}
fn req(value: &Obj<'_>, name: &str, fields: &[&str]) -> PyResult<()> {
    _require_fields(value, name, PyTuple::new(value.py(), fields)?.as_any())
}
fn strings(value: &Obj<'_>, name: &str, fields: &[&str]) -> PyResult<()> {
    _require_string_fields(value, name, PyTuple::new(value.py(), fields)?.as_any())
}
fn contextual(py: Python<'_>, err: PyErr, text: String, attr: bool) -> PyErr {
    if !err.is_instance_of::<PyValueError>(py)
        && !err.is_instance_of::<PyTypeError>(py)
        && !(attr && err.is_instance_of::<PyAttributeError>(py))
    {
        return err;
    }
    let e = PyValueError::new_err(text);
    e.set_cause(py, Some(err));
    e
}
fn hash<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    obj.py()
        .import(MOD)?
        .call_method1("sha256_digest", (obj.call_method0("digest_payload")?,))
}
fn checked_create<'p>(
    cls: &Obj<'p>,
    d: &Bound<'p, PyDict>,
    field: &str,
    name: &str,
) -> PyResult<Obj<'p>> {
    d.set_item(field, "")?;
    let draft = cls.call((), Some(d))?;
    let kw = PyDict::new(cls.py());
    kw.set_item(
        field,
        hash(&draft).map_err(|e| {
            contextual(
                cls.py(),
                e,
                format!("{name}.create input cannot be canonically serialized"),
                false,
            )
        })?,
    )?;
    cls.py()
        .import(MOD)?
        .call_method("replace", (draft,), Some(&kw))?
        .call_method0("assert_valid")
}
#[pyfunction]
fn lane_dict<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    obj.py().import(MOD)?.call_method1("asdict", (obj,))
}
#[pyfunction]
fn lane_payload<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let d = lane_dict(obj)?;
    d.del_item("receipt_digest")?;
    Ok(d)
}
#[pyfunction]
fn lane_from<'p>(cls: &Obj<'p>, value: &Obj<'p>) -> PyResult<Obj<'p>> {
    let d = strict(cls, value, LANE)?;
    let py = cls.py();
    d.call_method1("setdefault", ("status", "succeeded"))?;
    d.call_method1("setdefault", ("output_digest", py.None()))?;
    d.call_method1(
        "setdefault",
        ("contract_version", "BeatLaneTerminalReceipt.v1"),
    )?;
    req(
        d.as_any(),
        LANE,
        &[
            "run_id",
            "workspace_id",
            "package_digest",
            "plan_digest",
            "beat_index",
            "lane",
            "receipt_digest",
        ],
    )?;
    strings(
        d.as_any(),
        LANE,
        &[
            "run_id",
            "workspace_id",
            "package_digest",
            "plan_digest",
            "lane",
            "status",
            "receipt_digest",
            "contract_version",
        ],
    )?;
    check(
        integer(&d.as_any().get_item("beat_index")?),
        "BeatLaneTerminalReceiptV1.beat_index must be an integer",
    )?;
    let output = d.as_any().get_item("output_digest")?;
    check(
        output.is_none() || output.is_instance_of::<PyString>(),
        "BeatLaneTerminalReceiptV1.output_digest must be a string or null",
    )?;
    cls.call((), Some(&d))?.call_method0("assert_valid")
}
#[pyfunction(signature=(cls,**values))]
fn lane_create<'p>(cls: &Obj<'p>, values: Option<&Bound<'p, PyDict>>) -> PyResult<Obj<'p>> {
    let d = strict(
        cls,
        values.unwrap_or(&PyDict::new(cls.py())).as_any(),
        &format!("{LANE}.create input"),
    )?;
    checked_create(cls, &d, "receipt_digest", LANE)
}
fn error_if(errors: &Obj<'_>, invalid: bool, msg: impl Into<String>) -> PyResult<()> {
    if invalid {
        errors.call_method1("append", (msg.into(),))?;
    }
    Ok(())
}
fn identity(obj: &Obj<'_>, errors: &Obj<'_>, fields: &[&str]) -> PyResult<()> {
    for k in fields {
        let v = obj.getattr(*k)?;
        if !v.is_instance_of::<PyString>() {
            error_if(errors, true, format!("{k} must be a string"))?
        } else {
            error_if(errors, !_nonblank(&v)?, format!("{k} is required"))?
        }
    }
    Ok(())
}
fn scope_digests(obj: &Obj<'_>, errors: &Obj<'_>) -> PyResult<()> {
    for k in ["package_digest", "plan_digest"] {
        error_if(
            errors,
            !digest(&obj.getattr(k)?)?,
            format!("{k} must be a sha256 digest"),
        )?;
    }
    Ok(())
}
#[pyfunction]
fn lane_identity(obj: &Obj<'_>, errors: &Obj<'_>) -> PyResult<()> {
    identity(obj, errors, &["run_id", "workspace_id", "lane"])
}
#[pyfunction]
fn lane_index(obj: &Obj<'_>, errors: &Obj<'_>) -> PyResult<()> {
    error_if(
        errors,
        !obj.getattr("contract_version")?
            .eq("BeatLaneTerminalReceipt.v1")?,
        "unsupported lane receipt contract_version",
    )?;
    let i = obj.getattr("beat_index")?;
    if !integer(&i) {
        error_if(errors, true, "beat_index must be an integer")
    } else {
        error_if(errors, i.lt(0)?, "beat_index must be non-negative")
    }
}
#[pyfunction]
fn lane_digests(obj: &Obj<'_>, errors: &Obj<'_>) -> PyResult<()> {
    scope_digests(obj, errors)?;
    let output = obj.getattr("output_digest")?;
    error_if(
        errors,
        !output.is_none() && !digest(&output)?,
        "output_digest must be a sha256 digest when present",
    )
}
#[pyfunction]
fn lane_status(obj: &Obj<'_>, errors: &Obj<'_>) -> PyResult<()> {
    let s = obj.getattr("status")?;
    if !s.is_instance_of::<PyString>()
        || !obj
            .py()
            .import(MOD)?
            .getattr("TERMINAL_BEAT_LANE_STATUSES_V1")?
            .contains(&s)?
    {
        error_if(
            errors,
            true,
            format!("status is not terminal: {}", s.repr()?),
        )
    } else {
        error_if(
            errors,
            !s.eq("succeeded")?,
            "lane receipt status must be succeeded",
        )
    }
}
fn validated_digest(
    obj: &Obj<'_>,
    errors: &Obj<'_>,
    field: &str,
    name: &str,
    attr: bool,
) -> PyResult<()> {
    let v = obj.getattr(field)?;
    if !digest(&v)? {
        return error_if(errors, true, format!("{field} must be a sha256 digest"));
    }
    match hash(obj) {
        Ok(expected) => error_if(
            errors,
            !v.eq(expected)?,
            format!("{field} does not match {name} payload"),
        ),
        Err(e)
            if e.is_instance_of::<PyValueError>(obj.py())
                || e.is_instance_of::<PyTypeError>(obj.py())
                || (attr && e.is_instance_of::<PyAttributeError>(obj.py())) =>
        {
            error_if(
                errors,
                true,
                format!("{name} payload cannot be canonically serialized"),
            )
        }
        Err(e) => Err(e),
    }
}
#[pyfunction]
fn lane_seal(obj: &Obj<'_>, errors: &Obj<'_>) -> PyResult<()> {
    validated_digest(obj, errors, "receipt_digest", "lane receipt", false)
}
#[pyfunction]
fn lane_validate<'p>(obj: &Obj<'p>) -> PyResult<Bound<'p, PyList>> {
    let e = PyList::empty(obj.py());
    lane_identity(obj, &e)?;
    lane_index(obj, &e)?;
    lane_digests(obj, &e)?;
    lane_status(obj, &e)?;
    lane_seal(obj, &e)?;
    Ok(e)
}
fn assert_ok<'p>(obj: &Obj<'p>, name: &str) -> PyResult<Obj<'p>> {
    let e = obj.call_method0("validate")?;
    if e.is_truthy()? {
        let errors = PyString::new(obj.py(), "; ").call_method1("join", (e,))?;
        return Err(PyValueError::new_err(format!("{name} invalid: {errors}")));
    }
    Ok(obj.clone())
}
#[pyfunction]
fn lane_assert<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    assert_ok(obj, LANE)
}
#[pyfunction]
fn cov_assert<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    assert_ok(obj, COVER)
}
#[pyfunction]
fn cov_dict<'p>(obj: &Obj<'p>) -> PyResult<Bound<'p, PyDict>> {
    let py = obj.py();
    let d = PyDict::new(py);
    for k in [
        "run_id",
        "workspace_id",
        "package_digest",
        "plan_digest",
        "expected_n_beats",
    ] {
        d.set_item(k, obj.getattr(k)?)?;
    }
    d.set_item(
        "expected_beat_indices",
        py.get_type::<PyList>()
            .call1((obj.getattr("expected_beat_indices")?,))?,
    )?;
    let rows = PyList::empty(py);
    for r in obj.getattr("lane_receipts")?.try_iter()? {
        rows.append(r?.call_method0("to_dict")?)?;
    }
    d.set_item("lane_receipts", rows)?;
    d.set_item(
        "required_lanes",
        py.get_type::<PyList>()
            .call1((obj.getattr("required_lanes")?,))?,
    )?;
    for k in ["coverage_digest", "contract_version"] {
        d.set_item(k, obj.getattr(k)?)?;
    }
    Ok(d)
}
#[pyfunction]
fn order_key<'p>(r: &Obj<'p>) -> PyResult<Bound<'p, PyTuple>> {
    let py = r.py();
    PyTuple::new(
        py,
        [
            py.get_type::<PyInt>().call1((r.get_item("beat_index")?,))?,
            r.get_item("lane")?.str()?.into_any(),
        ],
    )
}
#[pyfunction]
fn cov_payload<'p>(obj: &Obj<'p>) -> PyResult<Bound<'p, PyDict>> {
    let d = cov_dict(obj)?;
    d.del_item("coverage_digest")?;
    let kw = PyDict::new(obj.py());
    kw.set_item("key", wrap_pyfunction!(order_key, obj.py())?)?;
    d.as_any()
        .get_item("lane_receipts")?
        .call_method("sort", (), Some(&kw))?;
    Ok(d)
}
fn coverage_load<'p>(cls: &Obj<'p>, value: &Obj<'p>, create: bool) -> PyResult<Obj<'p>> {
    let py = cls.py();
    let name = if create {
        "BeatCoverageV1.create input"
    } else {
        COVER
    };
    let d = strict(cls, value, name)?;
    let data = d.as_any();
    if create {
        d.call_method1("pop", ("coverage_digest", py.None()))?;
    }
    add_default(&d, "required_lanes", PyTuple::new(py, LANES)?.as_any())?;
    d.call_method1("setdefault", ("contract_version", "BeatCoverage.v1"))?;
    let mut fields = vec![
        "run_id",
        "workspace_id",
        "package_digest",
        "plan_digest",
        "expected_n_beats",
        "expected_beat_indices",
        "lane_receipts",
    ];
    if !create {
        fields.push("coverage_digest")
    }
    req(data, name, &fields)?;
    if !create {
        strings(
            data,
            name,
            &[
                "run_id",
                "workspace_id",
                "package_digest",
                "plan_digest",
                "coverage_digest",
                "contract_version",
            ],
        )?;
        check(
            integer(&data.get_item("expected_n_beats")?),
            "BeatCoverageV1.expected_n_beats must be an integer",
        )?;
    }
    let sep = if create { " " } else { "." };
    for k in ["expected_beat_indices", "lane_receipts", "required_lanes"] {
        check(
            _is_array(&data.get_item(k)?),
            format!("{name}{sep}{k} must be an array"),
        )?;
    }
    if !create {
        for i in data.get_item("expected_beat_indices")?.try_iter()? {
            check(
                integer(&i?),
                "BeatCoverageV1.expected_beat_indices must contain integers",
            )?;
        }
        for l in data.get_item("required_lanes")?.try_iter()? {
            check(
                l?.is_instance_of::<PyString>(),
                "BeatCoverageV1.required_lanes must contain strings",
            )?;
        }
    }
    let lane = py.import(MOD)?.getattr(LANE)?;
    let parse = || -> PyResult<Obj<'p>> {
        let mut rows = vec![];
        for row in data.get_item("lane_receipts")?.try_iter()? {
            let row = row?;
            let item = if row.is_instance(&lane)? {
                if create {
                    row.call_method0("assert_valid")?
                } else {
                    row
                }
            } else if create {
                lane.call_method("create", (), Some(row.cast::<PyDict>()?))?
            } else {
                lane.call_method1("from_dict", (row,))?
            };
            rows.push(item);
        }
        Ok(PyTuple::new(py, rows)?.into_any())
    };
    let rows = parse().map_err(|err| {
        contextual(
            py,
            err,
            if create {
                "BeatCoverageV1.create input lane_receipts are invalid"
            } else {
                "BeatCoverageV1.lane_receipts must contain receipts"
            }
            .to_owned(),
            false,
        )
    })?;
    d.set_item("lane_receipts", rows)?;
    for k in ["expected_beat_indices", "required_lanes"] {
        d.set_item(k, py.get_type::<PyTuple>().call1((data.get_item(k)?,))?)?;
    }
    if create {
        checked_create(cls, &d, "coverage_digest", COVER)
    } else {
        cls.call((), Some(&d))?.call_method0("assert_valid")
    }
}
#[pyfunction]
fn cov_from<'p>(cls: &Obj<'p>, value: &Obj<'p>) -> PyResult<Obj<'p>> {
    coverage_load(cls, value, false)
}
#[pyfunction(signature=(cls,**values))]
fn cov_create<'p>(cls: &Obj<'p>, values: Option<&Bound<'p, PyDict>>) -> PyResult<Obj<'p>> {
    coverage_load(cls, values.unwrap_or(&PyDict::new(cls.py())).as_any(), true)
}
#[pyfunction]
fn cov_scope(obj: &Obj<'_>, errors: &Obj<'_>) -> PyResult<()> {
    identity(obj, errors, &["run_id", "workspace_id"])?;
    let version = obj.getattr("contract_version")?;
    error_if(
        errors,
        !version.is_instance_of::<PyString>()
            || !obj
                .py()
                .import(MOD)?
                .getattr("_COVERAGE_CONTRACT_VERSIONS")?
                .contains(&version)?,
        "unsupported coverage contract_version",
    )?;
    scope_digests(obj, errors)
}
#[pyfunction]
fn count(obj: &Obj<'_>, errors: &Obj<'_>) -> PyResult<usize> {
    let n = obj.getattr("expected_n_beats")?;
    let valid = integer(&n) && n.ge(1)? && n.le(16)?;
    error_if(
        errors,
        !valid,
        "expected_n_beats must be an integer between 1 and 16",
    )?;
    if valid {
        n.extract()
    } else {
        Ok(0)
    }
}
fn array<'p>(obj: &Obj<'p>, errors: &Obj<'p>, k: &str) -> PyResult<Obj<'p>> {
    let v = obj.getattr(k)?;
    if !_is_array(&v) {
        error_if(errors, true, format!("{k} must be an array"))?;
        return Ok(PyTuple::empty(obj.py()).into_any());
    }
    obj.py().get_type::<PyTuple>().call1((v,))
}
#[pyfunction]
fn indices<'p>(obj: &Obj<'p>, errors: &Obj<'p>, valid_n: usize) -> PyResult<Bound<'p, PyList>> {
    let expected = PyList::new(obj.py(), 0..valid_n)?;
    let seq = array(obj, errors, "expected_beat_indices")?;
    let mut valid = seq.len()? == valid_n;
    for (i, v) in seq.try_iter()?.enumerate() {
        let v = v?;
        valid = valid && integer(&v) && v.eq(i)?;
    }
    error_if(errors,!valid,"expected_beat_indices must be exactly 0..N-1 without duplicates, holes, or out-of-range values")?;
    Ok(expected)
}
#[pyfunction]
fn required<'p>(obj: &Obj<'p>, errors: &Obj<'p>) -> PyResult<Obj<'p>> {
    let lanes = array(obj, errors, "required_lanes")?;
    let mut nonblank = lanes.len()? > 0;
    let mut strings = true;
    for l in lanes.try_iter()? {
        let l = l?;
        strings &= l.is_instance_of::<PyString>();
        nonblank &= _nonblank(&l)?;
    }
    error_if(
        errors,
        !nonblank,
        "required_lanes must contain non-blank lane names",
    )?;
    if !strings {
        error_if(errors, true, "required_lanes must contain strings")?
    } else {
        error_if(
            errors,
            lanes.len()? != obj.py().get_type::<PySet>().call1((&lanes,))?.len()?,
            "required_lanes contains duplicate lanes",
        )?
    }
    for k in LANES {
        error_if(
            errors,
            !lanes.contains(*k)?,
            format!("required_lanes must include {k}"),
        )?;
    }
    Ok(lanes)
}
#[pyfunction]
fn receipt_scope(obj: &Obj<'_>, errors: &Obj<'_>, receipt: &Obj<'_>) -> PyResult<()> {
    for k in SCOPE {
        error_if(
            errors,
            !receipt.getattr(*k)?.eq(obj.getattr(*k)?)?,
            format!("lane receipt {k} does not match coverage"),
        )?;
    }
    Ok(())
}
#[pyfunction(signature=(obj,errors,receipt,*,valid_n,seen))]
fn receipt_key(
    obj: &Obj<'_>,
    errors: &Obj<'_>,
    receipt: &Obj<'_>,
    valid_n: usize,
    seen: &Bound<'_, PySet>,
) -> PyResult<()> {
    let i = receipt.getattr("beat_index")?;
    let l = receipt.getattr("lane")?;
    if !integer(&i) || !l.is_instance_of::<PyString>() {
        return Ok(());
    }
    let key = PyTuple::new(obj.py(), [&i, &l])?;
    if seen.contains(&key)? {
        error_if(
            errors,
            true,
            format!("duplicate lane receipt for beat {i} lane {}", l.repr()?),
        )?;
    }
    seen.add(key)?;
    error_if(
        errors,
        i.lt(0)? || i.ge(valid_n)?,
        format!("lane receipt beat_index {i} out of range"),
    )
}
#[pyfunction]
fn lane_receipts<'p>(
    obj: &Obj<'p>,
    errors: &Obj<'p>,
    valid_n: usize,
) -> PyResult<(Bound<'p, PySet>, Obj<'p>)> {
    let rows = array(obj, errors, "lane_receipts")?;
    let seen = PySet::empty(obj.py())?;
    let cls = obj.py().import(MOD)?.getattr(LANE)?;
    for r in rows.try_iter()? {
        let r = r?;
        if !r.is_instance(&cls)? {
            error_if(
                errors,
                true,
                "lane_receipts must contain BeatLaneTerminalReceiptV1",
            )?;
            continue;
        }
        for e in r.call_method0("validate")?.try_iter()? {
            error_if(errors, true, format!("lane receipt: {}", e?))?;
        }
        receipt_scope(obj, errors, &r)?;
        receipt_key(obj, errors, &r, valid_n, &seen)?;
    }
    Ok((seen, rows))
}
#[pyfunction(signature=(errors,*,expected,required,seen,receipt_count))]
fn complete(
    errors: &Obj<'_>,
    expected: &Obj<'_>,
    required: &Obj<'_>,
    seen: &Bound<'_, PySet>,
    receipt_count: usize,
) -> PyResult<()> {
    let py = errors.py();
    let mut typed = true;
    for l in required.try_iter()? {
        typed &= l?.is_instance_of::<PyString>();
    }
    let pairs = PySet::empty(py)?;
    if typed {
        for i in expected.try_iter()? {
            let i = i?;
            for l in required.try_iter()? {
                pairs.add(PyTuple::new(py, [&i, &l?])?)?;
            }
        }
    }
    let missing = py
        .import("builtins")?
        .call_method1("sorted", (pairs.call_method1("difference", (seen,))?,))?;
    if missing.is_truthy()? {
        error_if(errors, true, format!("missing lane receipts: {missing}"))?;
    }
    error_if(
        errors,
        seen.len() != receipt_count,
        "lane receipt coverage contains duplicate keys",
    )
}
#[pyfunction]
fn cov_seal(obj: &Obj<'_>, errors: &Obj<'_>) -> PyResult<()> {
    validated_digest(obj, errors, "coverage_digest", "coverage", true)
}
#[pyfunction]
fn cov_validate<'p>(obj: &Obj<'p>) -> PyResult<Bound<'p, PyList>> {
    let e = PyList::empty(obj.py());
    cov_scope(obj, &e)?;
    let n = count(obj, &e)?;
    let ix = indices(obj, &e, n)?;
    let req = required(obj, &e)?;
    let (seen, rows) = lane_receipts(obj, &e, n)?;
    complete(&e, &ix, &req, &seen, rows.len()?)?;
    cov_seal(obj, &e)?;
    Ok(e)
}

pub fn install(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    for k in ["asdict", "dataclass", "fields", "replace"] {
        m.add(k, py.import("dataclasses")?.getattr(k)?)?;
    }
    m.add("Any", py.import("typing")?.getattr("Any")?)?;
    for k in ["is_digest", "sha256_digest"] {
        m.add(k, py.import("hiob_contracts.factory.digest")?.getattr(k)?)?;
    }
    m.add("MAX_BEAT_COVERAGE_BEATS_V1", 16)?;
    m.add("DEFAULT_BEAT_COVERAGE_LANES_V1", PyTuple::new(py, LANES)?)?;
    m.add(
        "TERMINAL_BEAT_LANE_STATUSES_V1",
        PyFrozenSet::new(
            py,
            ["succeeded", "failed", "cancelled", "blocked", "needs_human"],
        )?,
    )?;
    m.add(
        "_COVERAGE_CONTRACT_VERSIONS",
        PyFrozenSet::new(py, ["BeatCoverage.v1", "SerialFanInReceipt.v1"])?,
    )?;
    m.add("BEAT_COVERAGE_CONTRACT_VERSION_V1", "BeatCoverage.v1")?;
    m.add(
        "SERIAL_FAN_IN_RECEIPT_CONTRACT_VERSION_V1",
        "SerialFanInReceipt.v1",
    )?;
    m.add(
        "BEAT_LANE_TERMINAL_RECEIPT_CONTRACT_VERSION_V1",
        "BeatLaneTerminalReceipt.v1",
    )?;
    m.add_function(wrap_pyfunction!(_nonblank, m)?)?;
    m.add_function(wrap_pyfunction!(_strict_object, m)?)?;
    m.add_function(wrap_pyfunction!(_require_fields, m)?)?;
    m.add_function(wrap_pyfunction!(_require_string_fields, m)?)?;
    m.add_function(wrap_pyfunction!(_is_array, m)?)?;
    frozen_classes(m, include_str!("schema/beat_coverage.json"))?;
    for (c, n, f, d) in [
        (
            "BeatLaneTerminalReceiptV1",
            "digest_payload",
            wrap_pyfunction!(lane_payload, m)?,
            "",
        ),
        (
            "BeatLaneTerminalReceiptV1",
            "to_dict",
            wrap_pyfunction!(lane_dict, m)?,
            "",
        ),
        (
            "BeatLaneTerminalReceiptV1",
            "from_dict",
            wrap_pyfunction!(lane_from, m)?,
            "classmethod",
        ),
        (
            "BeatLaneTerminalReceiptV1",
            "create",
            wrap_pyfunction!(lane_create, m)?,
            "classmethod",
        ),
        (
            "BeatLaneTerminalReceiptV1",
            "_validate_identity",
            wrap_pyfunction!(lane_identity, m)?,
            "",
        ),
        (
            "BeatLaneTerminalReceiptV1",
            "_validate_contract_and_index",
            wrap_pyfunction!(lane_index, m)?,
            "",
        ),
        (
            "BeatLaneTerminalReceiptV1",
            "_validate_payload_digests",
            wrap_pyfunction!(lane_digests, m)?,
            "",
        ),
        (
            "BeatLaneTerminalReceiptV1",
            "_validate_terminal_status",
            wrap_pyfunction!(lane_status, m)?,
            "",
        ),
        (
            "BeatLaneTerminalReceiptV1",
            "_validate_receipt_digest",
            wrap_pyfunction!(lane_seal, m)?,
            "",
        ),
        (
            "BeatLaneTerminalReceiptV1",
            "validate",
            wrap_pyfunction!(lane_validate, m)?,
            "",
        ),
        (
            "BeatLaneTerminalReceiptV1",
            "assert_valid",
            wrap_pyfunction!(lane_assert, m)?,
            "",
        ),
        (
            "BeatCoverageV1",
            "digest_payload",
            wrap_pyfunction!(cov_payload, m)?,
            "",
        ),
        (
            "BeatCoverageV1",
            "to_dict",
            wrap_pyfunction!(cov_dict, m)?,
            "",
        ),
        (
            "BeatCoverageV1",
            "from_dict",
            wrap_pyfunction!(cov_from, m)?,
            "classmethod",
        ),
        (
            "BeatCoverageV1",
            "create",
            wrap_pyfunction!(cov_create, m)?,
            "classmethod",
        ),
        (
            "BeatCoverageV1",
            "_validate_scope",
            wrap_pyfunction!(cov_scope, m)?,
            "",
        ),
        (
            "BeatCoverageV1",
            "_valid_expected_count",
            wrap_pyfunction!(count, m)?,
            "",
        ),
        (
            "BeatCoverageV1",
            "_validate_expected_indices",
            wrap_pyfunction!(indices, m)?,
            "",
        ),
        (
            "BeatCoverageV1",
            "_validate_required_lanes",
            wrap_pyfunction!(required, m)?,
            "",
        ),
        (
            "BeatCoverageV1",
            "_append_receipt_scope_errors",
            wrap_pyfunction!(receipt_scope, m)?,
            "",
        ),
        (
            "BeatCoverageV1",
            "_append_receipt_key",
            wrap_pyfunction!(receipt_key, m)?,
            "",
        ),
        (
            "BeatCoverageV1",
            "_validate_lane_receipts",
            wrap_pyfunction!(lane_receipts, m)?,
            "",
        ),
        (
            "BeatCoverageV1",
            "_validate_complete_pairs",
            wrap_pyfunction!(complete, m)?,
            "staticmethod",
        ),
        (
            "BeatCoverageV1",
            "_validate_coverage_digest",
            wrap_pyfunction!(cov_seal, m)?,
            "",
        ),
        (
            "BeatCoverageV1",
            "validate",
            wrap_pyfunction!(cov_validate, m)?,
            "",
        ),
        (
            "BeatCoverageV1",
            "assert_valid",
            wrap_pyfunction!(cov_assert, m)?,
            "",
        ),
    ] {
        let method = instance_method(m, c, n, f.into_any())?;
        let method = if d.is_empty() {
            method
        } else {
            py.import("builtins")?.call_method1(d, (method,))?
        };
        m.getattr(c)?.setattr(n, method)?;
    }
    m.add("SerialFanInReceiptV1", m.getattr(COVER)?)?;
    m.add("BeatTerminalReceiptV1", m.getattr(LANE)?)?;
    m.add("SerialFanInLaneReceiptV1", m.getattr(LANE)?)?;
    m.add("LaneTerminalReceiptV1", m.getattr(LANE)?)?;
    m.add(
        "create_serial_fan_in_receipt_v1",
        m.getattr(COVER)?.getattr("create")?,
    )?;
    m.add(
        "build_beat_coverage_v1",
        m.getattr(COVER)?.getattr("create")?,
    )?;
    m.add(
        "build_serial_fan_in_receipt_v1",
        m.getattr(COVER)?.getattr("create")?,
    )?;
    m.setattr(
        "__all__",
        PyList::new(
            py,
            [
                "BEAT_COVERAGE_CONTRACT_VERSION_V1",
                "SERIAL_FAN_IN_RECEIPT_CONTRACT_VERSION_V1",
                "BEAT_LANE_TERMINAL_RECEIPT_CONTRACT_VERSION_V1",
                "MAX_BEAT_COVERAGE_BEATS_V1",
                "DEFAULT_BEAT_COVERAGE_LANES_V1",
                "TERMINAL_BEAT_LANE_STATUSES_V1",
                "BeatLaneTerminalReceiptV1",
                "BeatTerminalReceiptV1",
                "SerialFanInLaneReceiptV1",
                "LaneTerminalReceiptV1",
                "BeatCoverageV1",
                "SerialFanInReceiptV1",
                "create_serial_fan_in_receipt_v1",
                "build_beat_coverage_v1",
                "build_serial_fan_in_receipt_v1",
            ],
        )?,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ordered_complete_coverage_binds_lane_receipts_and_scope() {
        Python::attach(|py| -> PyResult<()> {
            let m = py.import(MOD)?;
            let wire = py.import("json")?.call_method1(
                "loads",
                (include_str!("../tests/native/coverage-six.json"),),
            )?;
            let cls = m.getattr(COVER)?;
            let parsed = cls.call_method1("from_dict", (&wire,))?;
            assert!(parsed.call_method0("to_dict")?.eq(&wire)?);
            assert!(m.getattr("SerialFanInReceiptV1")?.is(&cls));
            let input = wire.cast::<PyDict>()?.copy()?;
            let lanes = wire.get_item("lane_receipts")?.cast_into::<PyList>()?;
            let reversed = lanes.call_method0("copy")?;
            reversed.call_method0("reverse")?;
            input.set_item("lane_receipts", reversed)?;
            let built = cls.call_method("create", (), Some(&input))?;
            assert!(built
                .getattr("coverage_digest")?
                .eq(parsed.getattr("coverage_digest")?)?);
            for key in [
                "run_id",
                "workspace_id",
                "package_digest",
                "plan_digest",
                "expected_n_beats",
                "expected_beat_indices",
                "lane_receipts",
                "coverage_digest",
            ] {
                let missing = wire.cast::<PyDict>()?.copy()?;
                missing.del_item(key)?;
                assert!(cls.call_method1("from_dict", (missing,)).is_err());
            }
            let partial = lanes.call_method0("copy")?;
            partial.call_method1("pop", (0,))?;
            input.set_item("lane_receipts", &partial)?;
            assert!(cls.call_method("create", (), Some(&input)).is_err());
            partial.call_method1("append", (partial.get_item(0)?,))?;
            assert!(cls.call_method("create", (), Some(&input)).is_err());
            let fields = lanes.get_item(0)?.cast_into::<PyDict>()?.copy()?;
            for (k, v) in [
                ("workspace_id", "elsewhere"),
                ("lane", "unexpected"),
                ("status", "failed"),
                ("receipt_digest", "wrong"),
            ] {
                let altered = fields.copy()?;
                altered.set_item(k, v)?;
                assert!(m
                    .getattr(LANE)?
                    .call_method1("from_dict", (altered,))
                    .is_err());
            }
            assert!(lane_from(&m.getattr(LANE)?, fields.as_any())?
                .getattr("status")?
                .eq("succeeded")?);
            Ok(())
        })
        .unwrap()
    }
}
