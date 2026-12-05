use pyo3::{
    exceptions::{PyTypeError, PyValueError},
    prelude::*,
    types::{PyBool, PyDict, PyFloat, PyInt, PyList, PySet, PyString, PyTuple},
};
type Obj<'p> = Bound<'p, PyAny>;
const MOD: &str = "hiob_contracts.ares_script_revision_v1";
fn check(ok: bool, msg: impl Into<String>) -> PyResult<()> {
    if ok {
        Ok(())
    } else {
        Err(PyValueError::new_err(msg.into()))
    }
}
#[pyfunction]
fn _non_blank<'p>(value: &Obj<'p>) -> PyResult<Obj<'p>> {
    check(
        value.call_method0("strip")?.is_truthy()?,
        "string must not be blank",
    )?;
    Ok(value.clone())
}
#[pyfunction]
fn _valid_uuid<'p>(value: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = value.py();
    let parsed = py
        .import(MOD)?
        .getattr("UUID")?
        .call1((value,))
        .map_err(|e| {
            let bad = PyValueError::new_err("identifier must be a UUID");
            bad.set_cause(py, Some(e));
            bad
        })?;
    check(
        value.eq(parsed.str()?)?,
        "identifier must use canonical lowercase UUID form",
    )?;
    Ok(value.clone())
}
#[pyfunction]
fn _valid_digest<'p>(value: &Obj<'p>) -> PyResult<Obj<'p>> {
    check(
        value
            .py()
            .import(MOD)?
            .getattr("_DIGEST_RE")?
            .call_method1("fullmatch", (value,))?
            .is_truthy()?,
        "digest must be sha256:<64 lowercase hex>",
    )?;
    Ok(value.clone())
}
#[pyfunction]
fn _parse_utc<'p>(value: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = value.py();
    let m = py.import(MOD)?;
    check(
        m.getattr("_UTC_RE")?
            .call_method1("fullmatch", (value,))?
            .is_truthy()?,
        "timestamp must be an ISO-8601 UTC value ending in Z",
    )?;
    let s = value.extract::<String>()?;
    m.getattr("datetime")?
        .call_method1("fromisoformat", (format!("{}+00:00", &s[..s.len() - 1]),))
        .map_err(|e| {
            let bad = PyValueError::new_err("timestamp is not a valid calendar value");
            bad.set_cause(py, Some(e));
            bad
        })
}
#[pyfunction]
fn _valid_utc<'p>(value: &Obj<'p>) -> PyResult<Obj<'p>> {
    _parse_utc(value)?;
    Ok(value.clone())
}
#[pyfunction]
fn _assert_json_string(value: &Obj<'_>, path: &str) -> PyResult<()> {
    if let Err(err) = value.call_method1("encode", ("utf-8",)) {
        if err.is_instance_of::<pyo3::exceptions::PyUnicodeEncodeError>(value.py()) {
            return Err(PyValueError::new_err(format!(
                "{path} contains an unpaired Unicode surrogate"
            )));
        }
        return Err(err);
    }
    Ok(())
}
#[pyfunction]
fn _assert_json_integer(value: &Obj<'_>, path: &str) -> PyResult<()> {
    check(
        value.ge(-9_007_199_254_740_991_i64)? && value.le(9_007_199_254_740_991_i64)?,
        format!("{path} contains an integer outside the JSON safe range"),
    )
}
#[pyfunction]
fn _validate_json_sequence(value: &Obj<'_>, path: &str) -> PyResult<()> {
    for (i, item) in value.try_iter()?.enumerate() {
        _validate_json(&item?, &format!("{path}[{i}]"))?;
    }
    Ok(())
}
#[pyfunction]
fn _validate_json_mapping(value: &Obj<'_>, path: &str) -> PyResult<()> {
    for pair in value.call_method0("items")?.try_iter()? {
        let pair = pair?;
        let key = pair.get_item(0)?;
        check(
            key.is_instance_of::<PyString>(),
            format!("{path} contains a non-string key"),
        )?;
        _validate_json(
            &pair.get_item(1)?,
            &format!("{path}.{}", key.str()?.to_string_lossy()),
        )?;
    }
    Ok(())
}
#[pyfunction(signature=(value,path="value"))]
fn _validate_json(value: &Obj<'_>, path: &str) -> PyResult<()> {
    if value.is_none() || value.is_instance_of::<PyBool>() {
        return Ok(());
    }
    if value.is_instance_of::<PyString>() {
        return _assert_json_string(value, path);
    }
    if value.is_instance_of::<PyInt>() {
        return _assert_json_integer(value, path);
    }
    if value.is_instance_of::<PyFloat>() {
        return Err(PyValueError::new_err(format!(
            "{path} contains a float; digest-bearing numbers must be safe integers"
        )));
    }
    if value.is_instance_of::<PyList>() || value.is_instance_of::<PyTuple>() {
        return _validate_json_sequence(value, path);
    }
    if value.is_instance(&value.py().import(MOD)?.getattr("Mapping")?)? {
        return _validate_json_mapping(value, path);
    }
    Err(PyValueError::new_err(format!(
        "{path} contains non-JSON value {}",
        value.get_type().name()?
    )))
}
fn json_tree<'p>(value: &Obj<'p>, freeze: bool) -> PyResult<Obj<'p>> {
    let py = value.py();
    let m = py.import(MOD)?;
    if !freeze && value.is_instance(&m.getattr("BaseModel")?)? {
        let kw = PyDict::new(py);
        kw.set_item("mode", "json")?;
        return value.call_method("model_dump", (), Some(&kw));
    }
    if value.is_instance(&m.getattr("Mapping")?)? {
        let out = PyDict::new(py);
        for pair in value.call_method0("items")?.try_iter()? {
            let pair = pair?;
            out.set_item(pair.get_item(0)?, json_tree(&pair.get_item(1)?, freeze)?)?;
        }
        if freeze {
            return m.getattr("_FrozenMapping")?.call1((out,));
        }
        return Ok(out.into_any());
    }
    if value.is_instance_of::<PyList>() || value.is_instance_of::<PyTuple>() {
        let items = value
            .try_iter()?
            .map(|v| json_tree(&v?, freeze))
            .collect::<PyResult<Vec<_>>>()?;
        return if freeze {
            Ok(PyTuple::new(py, items)?.into_any())
        } else {
            Ok(PyList::new(py, items)?.into_any())
        };
    }
    Ok(value.clone())
}
#[pyfunction]
fn _deep_freeze_json<'p>(value: &Obj<'p>) -> PyResult<Obj<'p>> {
    json_tree(value, true)
}
#[pyfunction]
fn _json_value<'p>(value: &Obj<'p>) -> PyResult<Obj<'p>> {
    json_tree(value, false)
}
fn canonical_input<'p>(
    value: &Obj<'p>,
    exclude: Option<&Obj<'p>>,
    digest: bool,
) -> PyResult<Obj<'p>> {
    let py = value.py();
    let payload = _json_value(value)?;
    let d = payload
        .cast::<PyDict>()
        .map_err(|_| {
            PyTypeError::new_err(if digest {
                "contract digest input must be a model or mapping"
            } else {
                "contract input must be a model or mapping"
            })
        })?
        .copy()?;
    if let Some(exclude) = exclude {
        for key in py.get_type::<PySet>().call1((exclude,))?.try_iter()? {
            d.call_method1("pop", (key?, py.None()))?;
        }
    }
    _validate_json(d.as_any(), "contract")?;
    py.import(MOD)?.call_method1(
        if digest {
            "sha256_digest"
        } else {
            "canonical_json"
        },
        (d,),
    )
}
#[pyfunction(signature=(value,*,exclude=Python::attach(|py|PyTuple::empty(py).into_any().unbind())),text_signature="(value, *, exclude=())")]
fn canonical_contract_json_v1<'p>(value: &Obj<'p>, exclude: Py<PyAny>) -> PyResult<Obj<'p>> {
    canonical_input(value, Some(exclude.bind(value.py())), false)
}
#[pyfunction(signature=(value,*,exclude=Python::attach(|py|PyTuple::empty(py).into_any().unbind())),text_signature="(value, *, exclude=())")]
fn canonical_contract_digest_v1<'p>(value: &Obj<'p>, exclude: Py<PyAny>) -> PyResult<Obj<'p>> {
    canonical_input(value, Some(exclude.bind(value.py())), true)
}
#[pyfunction]
fn frozen_init<'p>(obj: &Obj<'p>, value: &Obj<'p>) -> PyResult<()> {
    let py = obj.py();
    let dict = py.get_type::<PyDict>().call1((value,))?;
    let data = py
        .import(MOD)?
        .getattr("MappingProxyType")?
        .call1((dict,))?;
    py.import("builtins")?
        .getattr("object")?
        .call_method1("__setattr__", (obj, "_data", data))?;
    Ok(())
}
#[pyfunction]
fn frozen_item<'p>(obj: &Obj<'p>, key: &Obj<'p>) -> PyResult<Obj<'p>> {
    obj.getattr("_data")?.get_item(key)
}
#[pyfunction]
fn frozen_iter<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    obj.py()
        .import("builtins")?
        .call_method1("iter", (obj.getattr("_data")?,))
}
#[pyfunction]
fn frozen_len(obj: &Obj<'_>) -> PyResult<usize> {
    obj.getattr("_data")?.len()
}
#[pyfunction]
fn frozen_repr<'p>(obj: &Obj<'p>) -> PyResult<Bound<'p, PyString>> {
    obj.py()
        .get_type::<PyDict>()
        .call1((obj.getattr("_data")?,))?
        .repr()
}
#[pyfunction]
fn frozen_set(_obj: &Obj<'_>, _name: &Obj<'_>, _value: &Obj<'_>) -> PyResult<()> {
    Err(PyTypeError::new_err(
        "frozen contract mapping cannot be mutated",
    ))
}
use crate::{
    classes::instance_method,
    typed_fields::{field_method, imports, model_with_validators, schema, FieldMethod},
};
fn same(a: &Obj<'_>, b: &Obj<'_>, fields: &[&str]) -> PyResult<bool> {
    for k in fields {
        if !a.getattr(*k)?.eq(b.getattr(*k)?)? {
            return Ok(false);
        }
    }
    Ok(true)
}
fn seals(obj: &Obj<'_>, field: &str, desc: &str) -> PyResult<()> {
    let kw = PyDict::new(obj.py());
    kw.set_item("exclude", PySet::new(obj.py(), [field])?)?;
    let expected =
        obj.py()
            .import(MOD)?
            .call_method("canonical_contract_digest_v1", (obj,), Some(&kw))?;
    check(
        obj.getattr(field)?.eq(expected)?,
        format!("{field} does not match {desc}"),
    )
}
#[pyfunction]
fn make_tuple<'p>(_cls: &Obj<'p>, value: &Obj<'p>) -> PyResult<Obj<'p>> {
    if value.is_instance_of::<PyList>() {
        value.py().get_type::<PyTuple>().call1((value,))
    } else {
        Ok(value.clone())
    }
}
fn freeze<'p>(value: &Obj<'p>, k: &str) -> PyResult<Obj<'p>> {
    check(value.is_truthy()?, format!("{k} must not be empty"))?;
    _validate_json(value, k)?;
    _deep_freeze_json(value)
}
#[pyfunction]
fn freeze_master<'p>(_cls: &Obj<'p>, value: &Obj<'p>) -> PyResult<Obj<'p>> {
    freeze(value, "master_sales_script")
}
#[pyfunction]
fn freeze_plan<'p>(_cls: &Obj<'p>, value: &Obj<'p>) -> PyResult<Obj<'p>> {
    freeze(value, "production_plan")
}
#[pyfunction]
fn collisions<'p>(_cls: &Obj<'p>, value: &Obj<'p>) -> PyResult<Obj<'p>> {
    if value.is_instance(&value.py().import(MOD)?.getattr("Mapping")?)? {
        let seen = PySet::empty(value.py())?;
        for key in value.try_iter()? {
            let key = key?;
            if key.is_instance_of::<PyString>() {
                let k = key.call_method0("strip")?;
                check(
                    !seen.contains(&k)?,
                    "pronunciation override keys must be unique after trimming",
                )?;
                seen.add(k)?;
            }
        }
    }
    Ok(value.clone())
}
#[pyfunction]
fn pronunciation<'p>(_cls: &Obj<'p>, value: &Obj<'p>) -> PyResult<Obj<'p>> {
    value
        .py()
        .import(MOD)?
        .getattr("_FrozenMapping")?
        .call1((value,))
}
#[pyfunction]
fn serialize<'p>(_obj: &Obj<'p>, value: &Obj<'p>) -> PyResult<Obj<'p>> {
    _json_value(value)
}
fn ordered(seq: &Obj<'_>, msg: &str) -> PyResult<()> {
    for (i, item) in seq.try_iter()?.enumerate() {
        check(item?.getattr("beat_index")?.eq(i)?, msg)?;
    }
    Ok(())
}
#[pyfunction]
fn script_valid<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let voice = obj.getattr("voice_script")?;
    let cap = obj.getattr("caption_script")?;
    check(
        voice.len()? > 0,
        "voice_script must contain at least one segment",
    )?;
    check(
        cap.len()? == voice.len()?,
        "voice_script and caption_script must have equal length",
    )?;
    for (k, seq) in [("voice_script", &voice), ("caption_script", &cap)] {
        ordered(seq, &format!("{k} beat indices must be exactly 0..N-1"))?;
    }
    for v in voice.try_iter()? {
        check(
            v?.getattr("text")?.call_method0("strip")?.is_truthy()?,
            "voice_script segments must contain non-empty dialogue",
        )?;
    }
    seals(obj, "package_digest", "ScriptPackage payload")?;
    Ok(obj.clone())
}
#[pyfunction]
fn plan_valid<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let beats = obj.getattr("beats")?;
    check(beats.is_truthy()?, "beats must contain at least one beat")?;
    ordered(&beats, "beat indices must be exactly 0..N-1 in array order")?;
    seals(obj, "plan_digest", "BeatPlan payload")?;
    Ok(obj.clone())
}
fn bind_scope(obj: &Obj<'_>, child: &str, fields: &[&str], name: &str) -> PyResult<()> {
    let c = obj.getattr(child)?;
    for f in fields {
        check(
            c.getattr(*f)?.eq(obj.getattr(*f)?)?,
            format!("{child}.{f} does not match {name}"),
        )?;
    }
    Ok(())
}
#[pyfunction]
fn script_rev<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    bind_scope(
        obj,
        "script_package",
        &[
            "workspace_id",
            "run_id",
            "revision_id",
            "factory_revision",
            "candidate_id",
        ],
        "revision",
    )?;
    seals(obj, "revision_digest", "script revision payload")?;
    Ok(obj.clone())
}
#[pyfunction]
fn plan_rev<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    bind_scope(
        obj,
        "beat_plan",
        &[
            "workspace_id",
            "run_id",
            "revision_id",
            "script_revision_id",
            "factory_revision",
        ],
        "plan revision",
    )?;
    check(
        obj.getattr("beat_plan")?
            .getattr("script_package_digest")?
            .eq(obj.getattr("approved_script_package_digest")?)?,
        "beat_plan.script_package_digest does not match approved_script_package_digest",
    )?;
    seals(obj, "revision_digest", "plan revision payload")?;
    Ok(obj.clone())
}
#[pyfunction]
fn binds_script_revision(obj: &Obj<'_>, revision: &Obj<'_>) -> PyResult<bool> {
    let package = revision.getattr("script_package")?;
    let beats = obj.getattr("beat_plan")?.getattr("beats")?;
    let voice = package.getattr("voice_script")?;
    let caption = package.getattr("caption_script")?;
    if !same(
        obj,
        revision,
        &["workspace_id", "run_id", "factory_revision"],
    )? || !obj
        .getattr("script_revision_id")?
        .eq(revision.getattr("revision_id")?)?
        || !obj
            .getattr("approved_script_package_digest")?
            .eq(package.getattr("package_digest")?)?
        || beats.len()? != voice.len()?
        || beats.len()? != caption.len()?
    {
        return Ok(false);
    }
    for (i, b) in beats.try_iter()?.enumerate() {
        let b = b?;
        if !b.getattr("text")?.eq(voice.get_item(i)?.getattr("text")?)?
            || !b
                .getattr("caption")?
                .eq(caption.get_item(i)?.getattr("text")?)?
        {
            return Ok(false);
        }
    }
    Ok(true)
}
const G1: &[&str] = &[
    "target_profile_digest",
    "identity_lock_digest",
    "script_package_digest",
    "beat_plan_digest",
];
#[pyfunction]
fn derive_ares_g1_subject_digest_v1<'p>(
    target_profile_digest: &Obj<'p>,
    identity_lock_digest: &Obj<'p>,
    script_package_digest: &Obj<'p>,
    beat_plan_digest: &Obj<'p>,
) -> PyResult<Obj<'p>> {
    let py = target_profile_digest.py();
    let m = py.import(MOD)?;
    let d = PyDict::new(py);
    for (k, v) in G1.iter().zip([
        target_profile_digest,
        identity_lock_digest,
        script_package_digest,
        beat_plan_digest,
    ]) {
        check(
            m.getattr("_DIGEST_RE")?
                .call_method1("fullmatch", (v,))?
                .is_truthy()?,
            format!("{k} must be sha256:<64 lowercase hex>"),
        )?;
        d.set_item(k, v)?;
    }
    m.call_method1("sha256_digest", (d,))
}
fn g1<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let args = G1
        .iter()
        .map(|k| obj.getattr(*k))
        .collect::<PyResult<Vec<_>>>()?;
    obj.py().import(MOD)?.call_method1(
        "derive_ares_g1_subject_digest_v1",
        PyTuple::new(obj.py(), args)?,
    )
}
fn artifact_binding(obj: &Obj<'_>, receipt: bool) -> PyResult<()> {
    let typ = if receipt { "receipt" } else { "approval" };
    if obj.getattr("approval_kind")?.eq("script")? {
        return check(
            obj.getattr("artifact_digest")?
                .eq(obj.getattr("script_package_digest")?)?
                && obj.getattr("beat_plan_digest")?.is_none()
                && obj.getattr("g1_subject_digest")?.is_none(),
            format!("script {typ} must bind only the ScriptPackage artifact"),
        );
    }
    check(
        !obj.getattr("beat_plan_digest")?.is_none() && !obj.getattr("g1_subject_digest")?.is_none(),
        format!("production {typ} requires BeatPlan and G1 subject digests"),
    )?;
    let g = g1(obj)?;
    check(
        obj.getattr("g1_subject_digest")?.eq(&g)? && obj.getattr("artifact_digest")?.eq(g)?,
        format!("production {typ} artifact must equal the four-digest G1 subject"),
    )
}
#[pyfunction]
fn command_valid<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    artifact_binding(obj, false)?;
    seals(obj, "command_digest", "ApprovalCommand payload")?;
    Ok(obj.clone())
}
#[pyfunction]
fn begin_valid<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    seals(obj, "command_digest", "ApprovalBeginCommand payload")?;
    Ok(obj.clone())
}
#[pyfunction(signature=(obj,revision,*,approved_script_revision=None))]
fn binds_revision(
    obj: &Obj<'_>,
    revision: &Obj<'_>,
    approved_script_revision: Option<&Obj<'_>>,
) -> PyResult<bool> {
    let py = obj.py();
    let m = py.import(MOD)?;
    let expected = if obj.getattr("approval_kind")?.eq("script")? {
        if !revision.is_instance(&m.getattr("AresScriptRevisionV1")?)? {
            return Ok(false);
        }
        let digest = revision
            .getattr("script_package")?
            .getattr("package_digest")?;
        if !obj.getattr("script_package_digest")?.eq(&digest)?
            || !obj.getattr("beat_plan_digest")?.is_none()
            || !obj.getattr("g1_subject_digest")?.is_none()
        {
            return Ok(false);
        }
        digest
    } else {
        if !revision.is_instance(&m.getattr("AresBeatPlanRevisionV1")?)? {
            return Ok(false);
        }
        let Some(script) = approved_script_revision else {
            return Ok(false);
        };
        if !binds_script_revision(revision, script)?
            || !obj
                .getattr("script_package_digest")?
                .eq(revision.getattr("approved_script_package_digest")?)?
            || !obj
                .getattr("beat_plan_digest")?
                .eq(revision.getattr("beat_plan")?.getattr("plan_digest")?)?
        {
            return Ok(false);
        }
        let expected = obj.getattr("g1_subject_digest")?;
        if !expected.eq(g1(obj)?)? {
            return Ok(false);
        }
        expected
    };
    Ok(!expected.is_none()
        && same(
            obj,
            revision,
            &["workspace_id", "run_id", "revision_id", "factory_revision"],
        )?
        && obj.getattr("artifact_digest")?.eq(expected)?)
}
#[pyfunction]
fn assert_artifact_binding(obj: &Obj<'_>) -> PyResult<()> {
    artifact_binding(obj, true)
}
#[pyfunction]
fn assert_window(obj: &Obj<'_>) -> PyResult<()> {
    let a = _parse_utc(&obj.getattr("approved_at_utc")?)?;
    let e = _parse_utc(&obj.getattr("expires_at_utc")?)?;
    check(e.gt(&a)?, "expires_at_utc must follow approved_at_utc")?;
    let revoked = obj.getattr("revoked_at_utc")?;
    if !revoked.is_none() {
        let r = _parse_utc(&revoked)?;
        check(!r.lt(&a)?, "revoked_at_utc cannot precede approved_at_utc")?;
        check(!r.gt(e)?, "revoked_at_utc cannot follow expires_at_utc")?;
    }
    Ok(())
}
#[pyfunction]
fn receipt_valid<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    check(
        obj.getattr("transaction_audit_id")?
            .eq(obj.getattr("receipt_id")?)?,
        "transaction_audit_id must equal receipt_id",
    )?;
    assert_artifact_binding(obj)?;
    assert_window(obj)?;
    seals(obj, "receipt_digest", "ApprovalReceipt payload")?;
    Ok(obj.clone())
}
#[pyfunction(signature=(obj,command,revision,*,approved_script_revision=None))]
fn structurally_binds(
    obj: &Obj<'_>,
    command: &Obj<'_>,
    revision: &Obj<'_>,
    approved_script_revision: Option<&Obj<'_>>,
) -> PyResult<bool> {
    Ok(binds_revision(command, revision, approved_script_revision)?
        && same(
            obj,
            command,
            &[
                "command_id",
                "command_digest",
                "workspace_id",
                "run_id",
                "revision_id",
                "approval_kind",
                "artifact_digest",
                "target_profile_digest",
                "identity_lock_digest",
                "script_package_digest",
                "beat_plan_digest",
                "g1_subject_digest",
                "approver_account_id",
                "policy_version",
                "factory_revision",
            ],
        )?
        && obj
            .getattr("state_revision")?
            .eq(command.getattr("expected_state_revision")?.add(1)?)?)
}
#[pyfunction(signature=(obj,command,revision,*,at_utc,resolver,approved_script_revision=None))]
fn authorizes<'p>(
    obj: &Obj<'p>,
    command: &Obj<'p>,
    revision: &Obj<'p>,
    at_utc: &Obj<'p>,
    resolver: &Obj<'p>,
    approved_script_revision: Option<&Obj<'p>>,
) -> PyResult<Obj<'p>> {
    let py = obj.py();
    let no = || PyBool::new(py, false).to_owned().into_any();
    let m = py.import(MOD)?;
    let canonical = |name: &str, input: &Obj<'p>| -> PyResult<Option<Obj<'p>>> {
        let cls = m.getattr(name)?;
        if !input.is_instance(&cls)? {
            return Ok(None);
        }
        match cls.call_method1("model_validate", (input,)) {
            Ok(value) => Ok(Some(value)),
            Err(err) if err.is_instance_of::<PyValueError>(py) => Ok(None),
            Err(err) => Err(err),
        }
    };
    let Some(receipt) = canonical("AresApprovalReceiptV1", obj)? else {
        return Ok(no());
    };
    let Some(cmd) = canonical("AresApprovalCommandV1", command)? else {
        return Ok(no());
    };
    let kind = if cmd.getattr("approval_kind")?.eq("script")? {
        "AresScriptRevisionV1"
    } else {
        "AresBeatPlanRevisionV1"
    };
    let Some(rev) = canonical(kind, revision)? else {
        return Ok(no());
    };
    let script = if let Some(script) = approved_script_revision {
        let Some(valid) = canonical("AresScriptRevisionV1", script)? else {
            return Ok(no());
        };
        Some(valid)
    } else {
        None
    };
    let (obj, command, revision, approved_script_revision) =
        (&receipt, &cmd, &rev, script.as_ref());
    if !structurally_binds(obj, command, revision, approved_script_revision)? {
        return Ok(no());
    }
    let approved = _parse_utc(&obj.getattr("approved_at_utc")?)?;
    if approved.lt(_parse_utc(&command.getattr("issued_at_utc")?)?)? {
        return Ok(no());
    }
    let at = _parse_utc(at_utc)?;
    if at.lt(approved)?
        || at.ge(_parse_utc(&obj.getattr("expires_at_utc")?)?)?
        || !obj.getattr("revoked_at_utc")?.is_none()
    {
        return Ok(no());
    }
    let kw = PyDict::new(py);
    for k in [
        "receipt_id",
        "command_id",
        "workspace_id",
        "factory_revision",
        "state_revision",
        "policy_version",
        "receipt_digest",
        "command_digest",
        "run_id",
        "revision_id",
        "approval_kind",
        "artifact_digest",
        "approver_account_id",
        "target_profile_digest",
        "identity_lock_digest",
        "script_package_digest",
        "beat_plan_digest",
        "g1_subject_digest",
    ] {
        kw.set_item(k, obj.getattr(k)?)?;
    }
    let decision = resolver.call_method("is_current_approval", (), Some(&kw))?;
    Ok(PyBool::new(py, decision.is(PyBool::new(py, true)))
        .to_owned()
        .into_any())
}
#[allow(clippy::too_many_arguments)]
#[pyfunction(signature=(obj,*,receipt_id,command_id,workspace_id,factory_revision,state_revision,policy_version,receipt_digest,command_digest,run_id,revision_id,approval_kind,artifact_digest,approver_account_id,target_profile_digest,identity_lock_digest,script_package_digest,beat_plan_digest,g1_subject_digest))]
fn protocol_method(
    obj: &Obj<'_>,
    receipt_id: &Obj<'_>,
    command_id: &Obj<'_>,
    workspace_id: &Obj<'_>,
    factory_revision: &Obj<'_>,
    state_revision: &Obj<'_>,
    policy_version: &Obj<'_>,
    receipt_digest: &Obj<'_>,
    command_digest: &Obj<'_>,
    run_id: &Obj<'_>,
    revision_id: &Obj<'_>,
    approval_kind: &Obj<'_>,
    artifact_digest: &Obj<'_>,
    approver_account_id: &Obj<'_>,
    target_profile_digest: &Obj<'_>,
    identity_lock_digest: &Obj<'_>,
    script_package_digest: &Obj<'_>,
    beat_plan_digest: &Obj<'_>,
    g1_subject_digest: &Obj<'_>,
) {
    let _ = (
        obj,
        receipt_id,
        command_id,
        workspace_id,
        factory_revision,
        state_revision,
        policy_version,
        receipt_digest,
        command_digest,
        run_id,
        revision_id,
        approval_kind,
        artifact_digest,
        approver_account_id,
        target_profile_digest,
        identity_lock_digest,
        script_package_digest,
        beat_plan_digest,
        g1_subject_digest,
    );
}
pub fn install(m: &Bound<'_, PyModule>) -> PyResult<()> {
    imports(m, "collections.abc", &["Iterator"])?;
    imports(m, "datetime", &["datetime"])?;
    imports(m, "types", &["MappingProxyType"])?;
    imports(
        m,
        "typing",
        &["Annotated", "Any", "Literal", "Mapping", "Protocol"],
    )?;
    imports(m, "uuid", &["UUID"])?;
    imports(
        m,
        "pydantic",
        &[
            "AfterValidator",
            "BaseModel",
            "ConfigDict",
            "Field",
            "StringConstraints",
            "field_serializer",
            "field_validator",
            "model_validator",
        ],
    )?;
    imports(
        m,
        "hiob_contracts.factory.digest",
        &["canonical_json", "sha256_digest"],
    )?;
    m.add_function(wrap_pyfunction!(_non_blank, m)?)?;
    m.add_function(wrap_pyfunction!(_valid_uuid, m)?)?;
    m.add_function(wrap_pyfunction!(_valid_digest, m)?)?;
    m.add_function(wrap_pyfunction!(_parse_utc, m)?)?;
    m.add_function(wrap_pyfunction!(_valid_utc, m)?)?;
    m.add_function(wrap_pyfunction!(_assert_json_string, m)?)?;
    m.add_function(wrap_pyfunction!(_assert_json_integer, m)?)?;
    m.add_function(wrap_pyfunction!(_validate_json_sequence, m)?)?;
    m.add_function(wrap_pyfunction!(_validate_json_mapping, m)?)?;
    m.add_function(wrap_pyfunction!(_validate_json, m)?)?;
    m.add_function(wrap_pyfunction!(_deep_freeze_json, m)?)?;
    m.add_function(wrap_pyfunction!(_json_value, m)?)?;
    m.add_function(wrap_pyfunction!(canonical_contract_json_v1, m)?)?;
    m.add_function(wrap_pyfunction!(canonical_contract_digest_v1, m)?)?;
    m.add_function(wrap_pyfunction!(derive_ares_g1_subject_digest_v1, m)?)?;
    let py = m.py();
    let re = py.import("re")?;
    m.add("re", &re)?;
    m.add(
        "_UTC_RE",
        re.call_method1(
            "compile",
            (r"^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}(?:\.\d{1,6})?Z$",),
        )?,
    )?;
    m.add(
        "_DIGEST_RE",
        re.call_method1("compile", (r"sha256:[0-9a-f]{64}",))?,
    )?;
    m.add("_PG_INT4_MAX", i32::MAX)?;
    m.add("_JSON_SAFE_INTEGER_MAX", 9_007_199_254_740_991_i64)?;
    for k in ["_non_blank", "_valid_uuid", "_valid_digest", "_valid_utc"] {
        m.add(
            format!("_after{k}"),
            m.call_method1("AfterValidator", (m.getattr(k)?,))?,
        )?;
    }
    let ns = PyDict::new(py);
    ns.set_item("__module__", m.name()?)?;
    ns.set_item("__slots__", PyTuple::new(py, ["_data"])?)?;
    ns.set_item(
        "__doc__",
        "Immutable mapping with no ``dict`` mutation backdoor.",
    )?;
    for (k, f) in [
        ("__init__", wrap_pyfunction!(frozen_init, m)?),
        ("__getitem__", wrap_pyfunction!(frozen_item, m)?),
        ("__iter__", wrap_pyfunction!(frozen_iter, m)?),
        ("__len__", wrap_pyfunction!(frozen_len, m)?),
        ("__repr__", wrap_pyfunction!(frozen_repr, m)?),
        ("__setattr__", wrap_pyfunction!(frozen_set, m)?),
    ] {
        ns.set_item(k, instance_method(m, "_FrozenMapping", k, f.into_any())?)?;
    }
    m.add(
        "_FrozenMapping",
        py.import("builtins")?.call_method1(
            "type",
            (
                "_FrozenMapping",
                PyTuple::new(py, [py.import("collections.abc")?.getattr("Mapping")?])?,
                ns,
            ),
        )?,
    )?;
    let ns = PyDict::new(py);
    ns.set_item("__module__", m.name()?)?;
    m.add(
        "AresApprovalResolverV1",
        py.import("builtins")?.call_method1(
            "type",
            (
                "AresApprovalResolverV1",
                PyTuple::new(py, [m.getattr("Protocol")?])?,
                ns,
            ),
        )?,
    )?;
    let raw = include_str!("schema/ares_script_revision_v1.json");
    let specs = schema(m, raw)?;
    {
        let validators = PyDict::new(m.py());
        model_with_validators(m, &specs, "AresScriptSegmentV1", None, &validators)?;
    }
    {
        let validators = PyDict::new(m.py());
        model_with_validators(m, &specs, "AresSceneDirectionV1", None, &validators)?;
    }
    {
        let validators = PyDict::new(m.py());
        model_with_validators(m, &specs, "AresBeatV1", None, &validators)?;
    }
    {
        let validators = PyDict::new(m.py());
        field_method(
            m,
            "ScriptPackageV1",
            &validators,
            "_segments_to_tuples",
            &["voice_script", "caption_script"],
            FieldMethod::Validate("before"),
            wrap_pyfunction!(make_tuple, m)?,
        )?;
        field_method(
            m,
            "ScriptPackageV1",
            &validators,
            "_validate_and_freeze_master",
            &["master_sales_script"],
            FieldMethod::Validate("after"),
            wrap_pyfunction!(freeze_master, m)?,
        )?;
        field_method(
            m,
            "ScriptPackageV1",
            &validators,
            "_reject_normalized_pronunciation_key_collisions",
            &["pronunciation_overrides"],
            FieldMethod::Validate("before"),
            wrap_pyfunction!(collisions, m)?,
        )?;
        field_method(
            m,
            "ScriptPackageV1",
            &validators,
            "_freeze_pronunciation_overrides",
            &["pronunciation_overrides"],
            FieldMethod::Validate("after"),
            wrap_pyfunction!(pronunciation, m)?,
        )?;
        field_method(
            m,
            "ScriptPackageV1",
            &validators,
            "_serialize_frozen_mappings",
            &["master_sales_script", "pronunciation_overrides"],
            FieldMethod::Serialize,
            wrap_pyfunction!(serialize, m)?,
        )?;
        model_with_validators(
            m,
            &specs,
            "ScriptPackageV1",
            Some(("_bind_content", wrap_pyfunction!(script_valid, m)?)),
            &validators,
        )?;
    }
    {
        let validators = PyDict::new(m.py());
        field_method(
            m,
            "BeatPlanV1",
            &validators,
            "_beats_to_tuple",
            &["beats"],
            FieldMethod::Validate("before"),
            wrap_pyfunction!(make_tuple, m)?,
        )?;
        field_method(
            m,
            "BeatPlanV1",
            &validators,
            "_validate_and_freeze_production_plan",
            &["production_plan"],
            FieldMethod::Validate("after"),
            wrap_pyfunction!(freeze_plan, m)?,
        )?;
        field_method(
            m,
            "BeatPlanV1",
            &validators,
            "_serialize_production_plan",
            &["production_plan"],
            FieldMethod::Serialize,
            wrap_pyfunction!(serialize, m)?,
        )?;
        model_with_validators(
            m,
            &specs,
            "BeatPlanV1",
            Some(("_bind_content", wrap_pyfunction!(plan_valid, m)?)),
            &validators,
        )?;
    }
    {
        let validators = PyDict::new(m.py());
        model_with_validators(
            m,
            &specs,
            "AresScriptRevisionV1",
            Some(("_bind_artifact", wrap_pyfunction!(script_rev, m)?)),
            &validators,
        )?;
    }
    {
        let validators = PyDict::new(m.py());
        model_with_validators(
            m,
            &specs,
            "AresBeatPlanRevisionV1",
            Some(("_bind_artifact", wrap_pyfunction!(plan_rev, m)?)),
            &validators,
        )?;
    }
    {
        let validators = PyDict::new(m.py());
        model_with_validators(
            m,
            &specs,
            "AresApprovalCommandV1",
            Some(("_bind_content", wrap_pyfunction!(command_valid, m)?)),
            &validators,
        )?;
    }
    {
        let validators = PyDict::new(m.py());
        model_with_validators(
            m,
            &specs,
            "AresApprovalBeginCommandV1",
            Some(("_bind_content", wrap_pyfunction!(begin_valid, m)?)),
            &validators,
        )?;
    }
    {
        let validators = PyDict::new(m.py());
        model_with_validators(
            m,
            &specs,
            "AresApprovalReceiptV1",
            Some(("_bind_content", wrap_pyfunction!(receipt_valid, m)?)),
            &validators,
        )?;
    }
    for (c, n, f) in [
        (
            "AresBeatPlanRevisionV1",
            "binds_script_revision",
            wrap_pyfunction!(binds_script_revision, m)?,
        ),
        (
            "AresApprovalCommandV1",
            "binds_revision",
            wrap_pyfunction!(binds_revision, m)?,
        ),
        (
            "AresApprovalResolverV1",
            "is_current_approval",
            wrap_pyfunction!(protocol_method, m)?,
        ),
        (
            "AresApprovalReceiptV1",
            "_assert_artifact_binding",
            wrap_pyfunction!(assert_artifact_binding, m)?,
        ),
        (
            "AresApprovalReceiptV1",
            "_assert_approval_window",
            wrap_pyfunction!(assert_window, m)?,
        ),
        (
            "AresApprovalReceiptV1",
            "structurally_binds",
            wrap_pyfunction!(structurally_binds, m)?,
        ),
        (
            "AresApprovalReceiptV1",
            "authorizes",
            wrap_pyfunction!(authorizes, m)?,
        ),
    ] {
        m.getattr(c)?
            .setattr(n, instance_method(m, c, n, f.into_any())?)?;
    }
    crate::typed_fields::finish_exports(m, raw)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frozen_script_plan_and_durable_approval_identity() {
        Python::attach(|py| -> PyResult<()> {
            let m = py.import(MOD)?;
            crate::model_cases::check(
                &m,
                include_str!("../tests/native/ares-revision-models.json"),
            )?;
            let data = py.import("json")?.call_method1(
                "loads",
                (include_str!("../tests/native/ares-revision-approval.json"),),
            )?;
            let parse = |c: &str, k: &str| {
                m.getattr(c)?
                    .call_method1("model_validate", (data.get_item(k)?,))
            };
            let script = parse("AresScriptRevisionV1", "revision")?;
            let plan = parse("AresBeatPlanRevisionV1", "beat_plan_revision")?;
            assert!(binds_script_revision(&plan, &script)?);
            let frozen = script
                .getattr("script_package")?
                .getattr("master_sales_script")?;
            assert!(frozen.set_item("other", true).is_err());
            assert!(frozen.setattr("_data", PyDict::new(py)).is_err());
            for kind in ["script", "production_plan"] {
                let receipt = parse("AresApprovalReceiptV1", &format!("approval_receipt_{kind}"))?;
                let command = parse("AresApprovalCommandV1", &format!("approval_command_{kind}"))?;
                let revision = if kind == "script" { &script } else { &plan };
                let approved = if kind == "script" {
                    None
                } else {
                    Some(&script)
                };
                let resolver = py.import("unittest.mock")?.call_method0("Mock")?;
                let lookup = resolver.getattr("is_current_approval")?;
                let at = receipt.getattr("approved_at_utc")?;
                lookup.setattr("return_value", true)?;
                assert!(
                    authorizes(&receipt, &command, revision, &at, &resolver, approved)?
                        .is_truthy()?
                );
                let ids = lookup.getattr("call_args")?.getattr("kwargs")?;
                for k in [
                    "receipt_digest",
                    "command_digest",
                    "workspace_id",
                    "factory_revision",
                    "state_revision",
                    "run_id",
                ] {
                    assert!(ids.get_item(k)?.eq(receipt.getattr(k)?)?);
                }
                lookup.setattr("return_value", "yes")?;
                assert!(
                    !authorizes(&receipt, &command, revision, &at, &resolver, approved)?
                        .is_truthy()?
                );
                let opts = PyDict::new(py);
                let changed = PyDict::new(py);
                changed.set_item("expires_at_utc", "2099-01-01T00:00:00Z")?;
                opts.set_item("update", changed)?;
                let forged = receipt.call_method("model_copy", (), Some(&opts))?;
                lookup.call_method0("reset_mock")?;
                assert!(
                    !authorizes(&forged, &command, revision, &at, &resolver, approved)?
                        .is_truthy()?
                );
                lookup.call_method0("assert_not_called")?;
            }
            let package = data
                .get_item("revision")?
                .get_item("script_package")?
                .cast_into::<PyDict>()?
                .copy()?;
            for (lane, text) in [("voice_script", "승인 대사"), ("caption_script", "")] {
                let items = PyList::empty(py);
                for index in 0..10_000 {
                    let item = PyDict::new(py);
                    item.set_item("beat_index", index)?;
                    item.set_item("text", text)?;
                    items.append(item)?;
                }
                package.set_item(lane, items)?;
            }
            let exclude = PyTuple::new(py, ["package_digest"])?;
            package.set_item(
                "package_digest",
                canonical_input(package.as_any(), Some(exclude.as_any()), true)?,
            )?;
            let large = m
                .getattr("ScriptPackageV1")?
                .call_method1("model_validate", (package,))?;
            assert_eq!(large.getattr("voice_script")?.len()?, 10_000);
            let payload = PyDict::new(py);
            payload.set_item("price", 0.5)?;
            assert!(canonical_input(payload.as_any(), None, true).is_err());
            payload.set_item("price", 9_007_199_254_740_992_i64)?;
            assert!(canonical_input(payload.as_any(), None, true).is_err());
            Ok(())
        })
        .unwrap()
    }
}
