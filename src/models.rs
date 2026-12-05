use crate::classes::{instance_method, literal};
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::{PyCFunction, PyDict, PyTuple};
type Obj<'p> = Bound<'p, PyAny>;

fn dictionary<'p>(v: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = v.py();
    if v.is_instance(&py.import("pydantic")?.getattr("BaseModel")?)? {
        let opts = PyDict::new(py);
        opts.set_item("mode", "json")?;
        v.call_method("model_dump", (), Some(&opts))
    } else {
        py.get_type::<PyDict>().call1((v,))
    }
}
const ACCEPTED: &[&str] = &[
    "contract_version",
    "workspace_id",
    "brand_slug",
    "subject_id",
    "source_receipt_ref",
    "source_record_version",
    "state",
    "face_id",
    "voice_id",
];
const VOICE: &[&str] = &[
    "contract_version",
    "workspace_id",
    "run_id",
    "subject_id",
    "face_id",
    "voice_id",
    "identity_binding_digest",
    "voice_spec_digest",
];
fn import(m: &Bound<'_, PyModule>, path: &str, keys: &[&str]) -> PyResult<()> {
    let source = m.py().import(path)?;
    for &key in keys {
        m.add(key, source.getattr(key)?)?;
    }
    Ok(())
}
fn strict<'p>(py: Python<'p>) -> PyResult<Bound<'p, PyDict>> {
    let cfg = PyDict::new(py);
    cfg.set_item("extra", "forbid")?;
    cfg.set_item("frozen", true)?;
    cfg.set_item("strict", true)?;
    cfg.set_item("revalidate_instances", "always")?;
    Ok(cfg)
}
fn required<'p>(fields: &Bound<'p, PyDict>, key: &str, ty: Obj<'p>) -> PyResult<()> {
    fields.set_item(key, (ty, fields.py().Ellipsis()))
}
fn build<'p>(
    m: &Bound<'p, PyModule>,
    class: &str,
    doc: Option<&str>,
    fields: &Bound<'p, PyDict>,
    method: &str,
    validator: Bound<'p, PyCFunction>,
) -> PyResult<Obj<'p>> {
    let py = m.py();
    let pd = py.import("pydantic")?;
    let after = PyDict::new(py);
    after.set_item("mode", "after")?;
    let descriptor = instance_method(m, class, method, validator.into_any())?;
    let decorated = pd
        .call_method("model_validator", (), Some(&after))?
        .call1((descriptor,))?;
    let validators = match fields.get_item("__validators__")? {
        Some(value) => value.cast_into::<PyDict>()?,
        None => PyDict::new(py),
    };
    validators.set_item(method, decorated)?;
    fields.set_item("__module__", m.name()?)?;
    fields.set_item("__doc__", doc)?;
    fields.set_item("__config__", strict(py)?)?;
    fields.set_item("__validators__", validators)?;
    let model = pd.call_method("create_model", (class,), Some(fields))?;
    m.add(class, &model)?;
    Ok(model)
}
#[pyfunction]
fn _bind_success_to_artifact<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let ready = obj.getattr("status")?.eq("ready")?;
    let empty = obj.getattr("output_url")?.is_none();
    if ready && empty {
        return Err(PyValueError::new_err("ready requires output_url"));
    }
    if !ready && !empty {
        return Err(PyValueError::new_err("only ready may set output_url"));
    }
    Ok(obj.clone())
}
#[pyfunction]
fn is_success(obj: &Obj<'_>) -> PyResult<bool> {
    Ok(obj.getattr("status")?.eq("ready")? && !obj.getattr("output_url")?.is_none())
}
pub fn render(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    let ty = py.import("typing")?;
    import(m, "typing", &["Annotated", "Literal"])?;
    import(
        m,
        "pydantic",
        &["BaseModel", "ConfigDict", "Field", "model_validator"],
    )?;
    let fields = PyDict::new(py);
    let str_type = py.import("builtins")?.getattr("str")?;
    let spec = PyDict::new(py);
    spec.set_item("strict", true)?;
    spec.set_item("pattern", r"^https://\S+$")?;
    let url = ty
        .getattr("Annotated")?
        .get_item((str_type, m.call_method("Field", (), Some(&spec))?))?;
    m.add("HttpsUrl", &url)?;
    required(
        &fields,
        "contract_version",
        literal(py, &["RenderPersistence.v1"])?,
    )?;
    required(
        &fields,
        "status",
        literal(py, &["pending", "rendering", "ready", "failed"])?,
    )?;
    fields.set_item(
        "output_url",
        (ty.getattr("Optional")?.get_item(&url)?, py.None()),
    )?;
    let class = "RenderPersistenceV1";
    let model = build(
        m,
        class,
        Some("Persisted render truth; provider transport states never leak through."),
        &fields,
        "_bind_success_to_artifact",
        wrap_pyfunction!(_bind_success_to_artifact, m)?,
    )?;
    let prop = instance_method(
        m,
        class,
        "is_success",
        wrap_pyfunction!(is_success, m)?.into_any(),
    )?;
    model.setattr(
        "is_success",
        py.import("builtins")?.call_method1("property", (prop,))?,
    )?;
    m.add("__all__", vec![class])?;
    Ok(())
}
#[pyfunction]
fn derive_accepted_identity_receipt_digest_v1<'p>(value: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = value.py();
    let m = py.import("hiob_contracts.accepted_identity_receipt_v1")?;
    let data = dictionary(value)?;
    let payload = PyDict::new(py);
    for key in m.getattr("_DIGEST_FIELDS")?.try_iter()? {
        let k = key?;
        payload.set_item(&k, data.get_item(&k)?)?;
    }
    payload.set_item(
        "brand_slug",
        m.call_method1(
            "canonical_brand_slug",
            (payload.as_any().get_item("brand_slug")?,),
        )?,
    )?;
    m.call_method1("sha256_digest", (payload,))
}
#[pyfunction]
fn _bind_identity<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let expected = obj
        .py()
        .import("hiob_contracts.accepted_identity_receipt_v1")?
        .call_method1("derive_accepted_identity_receipt_digest_v1", (obj,))?;
    if !obj.getattr("receipt_digest")?.eq(expected)? {
        return Err(PyValueError::new_err(
            "receipt_digest does not match accepted identity",
        ));
    }
    Ok(obj.clone())
}
pub fn accepted(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    import(m, "typing", &["Any", "Literal", "Mapping"])?;
    import(
        m,
        "pydantic",
        &["BaseModel", "ConfigDict", "model_validator"],
    )?;
    import(
        m,
        "hiob_contracts.ares_script_revision_v1",
        &["DigestStr", "NonBlankStr", "UuidStr"],
    )?;
    import(
        m,
        "hiob_contracts.brand_scope",
        &["CanonicalBrandSlug", "canonical_brand_slug"],
    )?;
    import(m, "hiob_contracts.character_lock_v1", &["PositiveVersion"])?;
    import(m, "hiob_contracts.factory.digest", &["sha256_digest"])?;
    m.add("_DIGEST_FIELDS", PyTuple::new(py, ACCEPTED)?)?;
    m.add_function(wrap_pyfunction!(
        derive_accepted_identity_receipt_digest_v1,
        m
    )?)?;
    let fields = PyDict::new(py);
    required(
        &fields,
        "contract_version",
        literal(py, &["AcceptedIdentityReceipt.v1"])?,
    )?;
    for (k, ty) in [
        ("workspace_id", "UuidStr"),
        ("brand_slug", "CanonicalBrandSlug"),
        ("subject_id", "NonBlankStr"),
        ("source_receipt_ref", "NonBlankStr"),
        ("source_record_version", "PositiveVersion"),
    ] {
        required(&fields, k, m.getattr(ty)?)?;
    }
    required(&fields, "state", literal(py, &["accepted"])?)?;
    for (k, t) in [
        ("face_id", "NonBlankStr"),
        ("voice_id", "NonBlankStr"),
        ("receipt_digest", "DigestStr"),
    ] {
        required(&fields, k, m.getattr(t)?)?;
    }
    build(
        m,
        "AcceptedIdentityReceiptV1",
        None,
        &fields,
        "_bind_identity",
        wrap_pyfunction!(_bind_identity, m)?,
    )?;
    m.add(
        "__all__",
        vec![
            "AcceptedIdentityReceiptV1",
            "derive_accepted_identity_receipt_digest_v1",
        ],
    )?;
    Ok(())
}
#[pyfunction]
fn derive_parzifal_voice_envelope_digest_v1<'p>(value: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = value.py();
    let m = py.import("hiob_contracts.parzifal_voice_envelope_v1")?;
    let data = dictionary(value)?;
    let payload = PyDict::new(py);
    for key in m.getattr("_DIGEST_FIELDS")?.try_iter()? {
        let k = key?;
        if data.contains(&k)? {
            payload.set_item(&k, data.get_item(&k)?)?;
        }
    }
    m.call_method1("canonical_contract_digest_v1", (payload,))
}
#[pyfunction]
fn _digest_matches_content<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = obj.py();
    let m = py.import("hiob_contracts.parzifal_voice_envelope_v1")?;
    let kw = PyDict::new(py);
    for k in [
        "subject_id",
        "face_id",
        "voice_id",
        "identity_binding_digest",
    ] {
        kw.set_item(k, obj.getattr(k)?)?;
    }
    let errors = m.call_method("character_identity_binding_errors_v1", (), Some(&kw))?;
    if errors.is_truthy()? {
        return Err(PyValueError::new_err(errors.get_item(0)?.unbind()));
    }
    if !obj
        .getattr("envelope_digest")?
        .eq(m.call_method1("derive_parzifal_voice_envelope_digest_v1", (obj,))?)?
    {
        return Err(PyValueError::new_err(
            "envelope_digest does not match Parzifal voice envelope content",
        ));
    }
    Ok(obj.clone())
}
pub fn voice(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    import(m, "typing", &["Any", "Literal", "Mapping"])?;
    import(m, "pydantic", &["BaseModel", "model_validator"])?;
    import(
        m,
        "hiob_contracts.ares_script_revision_v1",
        &[
            "DigestStr",
            "NonBlankStr",
            "_FROZEN_STRICT",
            "canonical_contract_digest_v1",
        ],
    )?;
    import(
        m,
        "hiob_contracts.character_identity_v1",
        &["character_identity_binding_errors_v1"],
    )?;
    m.add("_DIGEST_FIELDS", PyTuple::new(py, VOICE)?)?;
    m.add_function(wrap_pyfunction!(
        derive_parzifal_voice_envelope_digest_v1,
        m
    )?)?;
    let fields = PyDict::new(py);
    required(
        &fields,
        "contract_version",
        literal(py, &["ParzifalVoiceEnvelope.v1"])?,
    )?;
    for k in [
        "workspace_id",
        "run_id",
        "subject_id",
        "face_id",
        "voice_id",
    ] {
        required(&fields, k, m.getattr("NonBlankStr")?)?;
    }
    for k in [
        "identity_binding_digest",
        "voice_spec_digest",
        "envelope_digest",
    ] {
        required(&fields, k, m.getattr("DigestStr")?)?;
    }
    build(
        m,
        "ParzifalVoiceEnvelopeV1",
        Some("One sealed character voice. No prompt, DB state, or provider authority."),
        &fields,
        "_digest_matches_content",
        wrap_pyfunction!(_digest_matches_content, m)?,
    )?;
    m.add(
        "__all__",
        vec![
            "ParzifalVoiceEnvelopeV1",
            "derive_parzifal_voice_envelope_digest_v1",
        ],
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sealed_receipt_and_persisted_render_models_match_original_contracts() {
        Python::attach(|py| -> PyResult<()> {
            let cases = py.import("json")?.call_method1(
                "loads",
                (include_str!("../tests/native/receipt-models.json"),),
            )?;
            let sdk = py.import("hiob_contracts")?;
            let json_mode = PyDict::new(py);
            json_mode.set_item("mode", "json")?;
            let additional = py.import("json")?.call_method1(
                "loads",
                (include_str!("../tests/native/character-models.json"),),
            )?;
            cases.call_method1("extend", (additional,))?;
            let reels = py.import("json")?.call_method1(
                "loads",
                (include_str!("../tests/native/reels-receipts.json"),),
            )?;
            cases.call_method1("extend", (reels,))?;
            let evidence = py
                .import("json")?
                .call_method1("loads", (include_str!("../tests/native/evidence.json"),))?;
            cases.call_method1("extend", (evidence,))?;
            let voice = py.import("json")?.call_method1(
                "loads",
                (include_str!("../tests/native/voice-materialization.json"),),
            )?;
            cases.call_method1("extend", (voice,))?;
            let identity = py.import("json")?.call_method1(
                "loads",
                (include_str!("../tests/native/parzifal-identity.json"),),
            )?;
            cases.call_method1("extend", (identity,))?;
            let review = py.import("json")?.call_method1(
                "loads",
                (include_str!("../tests/native/story-review.json"),),
            )?;
            cases.call_method1("extend", (review,))?;
            for case in cases.try_iter()? {
                let case = case?.cast_into::<PyDict>()?;
                let fld = |k: &str| case.as_any().get_item(k);
                let module = match case.get_item("module")? {
                    Some(name) => py.import(name.extract::<String>()?)?,
                    None => sdk.clone(),
                };
                let c = module.getattr(fld("model")?.extract::<String>()?)?;
                let input = fld("input")?;
                let parsed = if case.contains("build")? {
                    c.call_method("build", (), Some(input.cast::<PyDict>()?))
                } else {
                    c.call_method1("model_validate", (input,))
                };
                if let Some(want) = case.get_item("errors")? {
                    let err = parsed.unwrap_err();
                    assert!(
                        err.is_instance(py, &py.import("pydantic")?.getattr("ValidationError")?)
                    );
                    let got = err.value(py).call_method0("errors")?;
                    assert_eq!(got.len()?, want.len()?);
                    for i in 0..want.len()? {
                        let observed = got.get_item(i)?;
                        let expected = want.get_item(i)?;
                        for key in ["type", "msg"] {
                            assert!(
                                observed.get_item(key)?.eq(expected.get_item(key)?)?,
                                "{case}"
                            );
                        }
                        let loc = py
                            .get_type::<pyo3::types::PyList>()
                            .call1((observed.get_item("loc")?,))?;
                        assert!(loc.eq(expected.get_item("loc")?)?, "{case}");
                    }
                    continue;
                }
                let value = parsed?;
                assert!(
                    value
                        .call_method("model_dump", (), Some(&json_mode))?
                        .eq(fld("result")?)?,
                    "{case}"
                );
                if let Some(flag) = case.get_item("success")? {
                    assert!(value.getattr("is_success")?.eq(flag)?);
                }
                assert!(value.setattr("contract_version", "mutated").is_err());
            }
            Ok(())
        })
        .unwrap();
    }
}

fn add_field_rule<'p>(
    m: &Bound<'p, PyModule>,
    class: &str,
    fields: &Bound<'p, PyDict>,
    key: &str,
    target: &[&str],
    when: &str,
    func: Bound<'p, PyCFunction>,
) -> PyResult<()> {
    let py = m.py();
    let validators = PyDict::new(py);
    let options = PyDict::new(py);
    options.set_item("mode", when)?;
    let method = instance_method(m, class, key, func.into_any())?;
    let classmethod = py
        .import("builtins")?
        .call_method1("classmethod", (method,))?;
    let validator = py
        .import("pydantic")?
        .call_method("field_validator", PyTuple::new(py, target)?, Some(&options))?
        .call1((classmethod,))?;
    validators.set_item(key, validator)?;
    fields.set_item("__validators__", validators)
}
fn field<'p>(py: Python<'p>, kwargs: &Bound<'p, PyDict>) -> PyResult<Obj<'p>> {
    py.import("pydantic")?
        .call_method("Field", (), Some(kwargs))
}
fn annotated<'p>(ty: Obj<'p>, constraint: Obj<'p>) -> PyResult<Obj<'p>> {
    ty.py()
        .import("typing")?
        .getattr("Annotated")?
        .get_item((ty, constraint))
}
fn positive<'p>(py: Python<'p>) -> PyResult<Obj<'p>> {
    let kw = PyDict::new(py);
    kw.set_item("gt", 0)?;
    kw.set_item("le", 9007199254740991_i64)?;
    kw.set_item("strict", true)?;
    field(py, &kw)
}
fn projected_digest<'p>(value: &Obj<'p>, module: &str, unicode: bool) -> PyResult<Obj<'p>> {
    let py = value.py();
    let m = py.import(module)?;
    let d = dictionary(value)?;
    let payload = PyDict::new(py);
    for field in m.getattr("_DIGEST_FIELDS")?.try_iter()? {
        let f = field?;
        let mut v = d.get_item(&f)?;
        if (!unicode || v.is_instance_of::<pyo3::types::PyString>()) && f.eq("brand_slug")? {
            v = m.call_method1("canonical_brand_slug", (v,))?;
        } else if unicode && v.is_instance_of::<pyo3::types::PyString>() {
            v = m.call_method1("normalize_unicode_scalars", (v,))?;
        }
        payload.set_item(f, v)?;
    }
    m.call_method1("sha256_digest", (payload,))
}

const CHARACTER_MODULE: &str = "hiob_contracts.character_lock_v1";
const MAKE_MODULE: &str = "hiob_contracts.ares_v3_make_context_v1";
const STYLE_MODULE: &str = "hiob_contracts.voice_spec_v1";
#[pyfunction]
fn derive_character_lock_digest_v1<'p>(value: &Obj<'p>) -> PyResult<Obj<'p>> {
    projected_digest(value, CHARACTER_MODULE, true)
}
#[pyfunction]
fn _valid_unicode<'p>(cls: &Obj<'p>, value: &Obj<'p>) -> PyResult<Obj<'p>> {
    cls.py()
        .import(CHARACTER_MODULE)?
        .call_method1("normalize_unicode_scalars", (value,))
}
fn verify<'p>(
    obj: &Obj<'p>,
    module: &str,
    derive: &str,
    field: &str,
    message: &str,
) -> PyResult<Obj<'p>> {
    if !obj
        .getattr(field)?
        .eq(obj.py().import(module)?.call_method1(derive, (obj,))?)?
    {
        return Err(PyValueError::new_err(message.to_owned()));
    }
    Ok(obj.clone())
}
#[pyfunction]
fn _validate_digest<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    verify(
        obj,
        CHARACTER_MODULE,
        "derive_character_lock_digest_v1",
        "digest",
        "digest does not match CharacterLock payload",
    )
}
pub fn character(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    import(m, "typing", &["Annotated", "Any", "Literal", "Mapping"])?;
    import(
        m,
        "pydantic",
        &[
            "BaseModel",
            "ConfigDict",
            "Field",
            "field_validator",
            "model_validator",
        ],
    )?;
    import(
        m,
        "hiob_contracts.ares_script_revision_v1",
        &["DigestStr", "NonBlankStr"],
    )?;
    import(
        m,
        "hiob_contracts.brand_scope",
        &[
            "CanonicalBrandSlug",
            "canonical_brand_slug",
            "normalize_unicode_scalars",
        ],
    )?;
    import(m, "hiob_contracts.factory.digest", &["sha256_digest"])?;
    m.add("_STRICT_FROZEN", strict(py)?)?;
    let b = py.import("builtins")?;
    let uuid = PyDict::new(py);
    uuid.set_item(
        "pattern",
        r"^[0-9a-f]{8}-[0-9a-f]{4}-[1-5][0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$",
    )?;
    uuid.set_item("strict", true)?;
    m.add("UuidStr", annotated(b.getattr("str")?, field(py, &uuid)?)?)?;
    m.add(
        "PositiveVersion",
        annotated(b.getattr("int")?, positive(py)?)?,
    )?;
    let schema = [
        ("workspace_id", "UuidStr"),
        ("brand_slug", "CanonicalBrandSlug"),
        ("subject_id", "NonBlankStr"),
        ("version", "PositiveVersion"),
        ("face_id", "NonBlankStr"),
        ("voice_id", "NonBlankStr"),
        ("source_receipt_ref", "NonBlankStr"),
        ("source_record_version", "PositiveVersion"),
        ("source_receipt_digest", "DigestStr"),
    ];
    let mut keys = vec!["contract_version"];
    keys.extend(schema.iter().map(|(k, _)| *k));
    m.add("_DIGEST_FIELDS", PyTuple::new(py, keys)?)?;
    m.add_function(wrap_pyfunction!(derive_character_lock_digest_v1, m)?)?;
    let fields = PyDict::new(py);
    required(
        &fields,
        "contract_version",
        literal(py, &["CharacterLock.v1"])?,
    )?;
    for (key, t) in schema {
        required(&fields, key, m.getattr(t)?)?;
    }
    required(&fields, "digest", m.getattr("DigestStr")?)?;
    add_field_rule(
        m,
        "CharacterLockV1",
        &fields,
        "_valid_unicode",
        &["subject_id", "face_id", "voice_id", "source_receipt_ref"],
        "after",
        wrap_pyfunction!(_valid_unicode, m)?,
    )?;
    build(
        m,
        "CharacterLockV1",
        Some("Append-only reusable identity owned by Star, never by a run."),
        &fields,
        "_validate_digest",
        wrap_pyfunction!(_validate_digest, m)?,
    )?;
    m.add(
        "__all__",
        vec!["CharacterLockV1", "derive_character_lock_digest_v1"],
    )?;
    Ok(())
}
#[pyfunction]
fn derive_ares_v3_make_context_digest_v1<'p>(value: &Obj<'p>) -> PyResult<Obj<'p>> {
    projected_digest(value, MAKE_MODULE, false)
}
#[pyfunction]
fn _bind_make_context<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    verify(
        obj,
        MAKE_MODULE,
        "derive_ares_v3_make_context_digest_v1",
        "make_context_digest",
        "make_context_digest does not match server make context",
    )
}
pub fn make_context(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    import(m, "typing", &["Any", "Literal", "Mapping"])?;
    import(m, "pydantic", &["BaseModel", "Field", "model_validator"])?;
    import(
        m,
        "hiob_contracts.ares_script_revision_v1",
        &["DigestStr", "NonBlankStr", "UuidStr", "_FROZEN_STRICT"],
    )?;
    import(
        m,
        "hiob_contracts.brand_scope",
        &["CanonicalBrandSlug", "canonical_brand_slug"],
    )?;
    import(m, "hiob_contracts.factory", &["sha256_digest"])?;
    let schema = [
        ("workspace_id", "UuidStr"),
        ("run_id", "UuidStr"),
        ("brand_slug", "CanonicalBrandSlug"),
        ("subject_id", "NonBlankStr"),
        ("product_id", "NonBlankStr"),
        ("character_lock_digest", "DigestStr"),
        ("character_lock_version", "int"),
        ("product_lock_digest", "DigestStr"),
        ("artemis_approval_receipt_id", "NonBlankStr"),
        ("artemis_approval_receipt_digest", "DigestStr"),
        ("artemis_approval_state_revision", "int"),
    ];
    m.add(
        "_DIGEST_FIELDS",
        PyTuple::new(py, schema.iter().map(|(key, _)| key))?,
    )?;
    m.add_function(wrap_pyfunction!(derive_ares_v3_make_context_digest_v1, m)?)?;
    let fields = PyDict::new(py);
    required(
        &fields,
        "contract_version",
        literal(py, &["AresV3MakeContext.v1"])?,
    )?;
    for (key, t) in schema {
        if t == "int" {
            fields.set_item(key, (py.import("builtins")?.getattr("int")?, positive(py)?))?;
        } else {
            required(&fields, key, m.getattr(t)?)?;
        }
    }
    required(&fields, "make_context_digest", m.getattr("DigestStr")?)?;
    build(
        m,
        "AresV3MakeContextV1",
        Some("The only public make-readiness contract used by Star."),
        &fields,
        "_bind_make_context",
        wrap_pyfunction!(_bind_make_context, m)?,
    )?;
    m.add(
        "__all__",
        vec![
            "AresV3MakeContextV1",
            "derive_ares_v3_make_context_digest_v1",
        ],
    )?;
    Ok(())
}
#[pyfunction]
fn _voice_spec_payload_v1<'p>(value: &Obj<'p>) -> PyResult<Bound<'p, PyDict>> {
    let d = dictionary(value)?;
    let out = PyDict::new(value.py());
    for k in [
        "contract_version",
        "subject_id",
        "rhythm",
        "vocabulary",
        "forbidden_phrases",
        "approved_examples",
    ] {
        if d.contains(k)? {
            out.set_item(k, d.get_item(k)?)?;
        }
    }
    Ok(out)
}
#[pyfunction]
fn derive_voice_spec_digest_v1<'p>(value: &Obj<'p>) -> PyResult<Obj<'p>> {
    let m = value.py().import(STYLE_MODULE)?;
    m.call_method1(
        "canonical_contract_digest_v1",
        (m.call_method1("_voice_spec_payload_v1", (value,))?,),
    )
}
#[pyfunction]
fn _tuples<'p>(cls: &Obj<'p>, value: &Obj<'p>) -> PyResult<Obj<'p>> {
    if value.is_instance_of::<pyo3::types::PyList>() {
        cls.py().get_type::<PyTuple>().call1((value,))
    } else {
        Ok(value.clone())
    }
}
#[pyfunction]
fn voice_digest_check<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    verify(
        obj,
        STYLE_MODULE,
        "derive_voice_spec_digest_v1",
        "voice_spec_digest",
        "voice_spec_digest does not match VoiceSpec content",
    )
}
pub fn voice_spec(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    import(m, "typing", &["Annotated", "Any", "Literal", "Mapping"])?;
    import(
        m,
        "pydantic",
        &["BaseModel", "Field", "field_validator", "model_validator"],
    )?;
    import(
        m,
        "hiob_contracts.ares_script_revision_v1",
        &[
            "DigestStr",
            "NonBlankStr",
            "_FROZEN_STRICT",
            "canonical_contract_digest_v1",
        ],
    )?;
    m.add_function(wrap_pyfunction!(_voice_spec_payload_v1, m)?)?;
    m.add_function(wrap_pyfunction!(derive_voice_spec_digest_v1, m)?)?;
    let fields = PyDict::new(py);
    fields.set_item(
        "contract_version",
        (literal(py, &["VoiceSpec.v1"])?, "VoiceSpec.v1"),
    )?;
    for (key, max) in [
        ("subject_id", 128),
        ("rhythm", 300),
        ("vocabulary", 80),
        ("forbidden_phrases", 120),
        ("approved_examples", 500),
    ] {
        let opts = PyDict::new(py);
        opts.set_item("max_length", max)?;
        let text = annotated(m.getattr("NonBlankStr")?, field(py, &opts)?)?;
        if key == "subject_id" || key == "rhythm" {
            required(&fields, key, text)?;
        } else {
            let limits = PyDict::new(py);
            if key == "approved_examples" {
                limits.set_item("min_length", 3)?;
                limits.set_item("max_length", 5)?;
            } else {
                limits.set_item("max_length", 12)?;
            }
            fields.set_item(
                key,
                (
                    py.get_type::<PyTuple>().get_item((text, py.Ellipsis()))?,
                    field(py, &limits)?,
                ),
            )?;
        }
    }
    required(&fields, "voice_spec_digest", m.getattr("DigestStr")?)?;
    add_field_rule(
        m,
        "VoiceSpecV1",
        &fields,
        "_tuples",
        &["vocabulary", "forbidden_phrases", "approved_examples"],
        "before",
        wrap_pyfunction!(_tuples, m)?,
    )?;
    build(
        m,
        "VoiceSpecV1",
        Some("Bounded style evidence. Parzifal produces it; Ares only consumes it."),
        &fields,
        "_digest_matches_content",
        wrap_pyfunction!(voice_digest_check, m)?,
    )?;
    m.add(
        "__all__",
        vec!["VoiceSpecV1", "derive_voice_spec_digest_v1"],
    )?;
    Ok(())
}

#[cfg(test)]
mod character_lock_tests {
    use super::*;
    #[test]
    fn sealed_version_binds_scope_unicode_and_rejects_extra_fields() {
        Python::attach(|py|->PyResult<()>{
            let sdk=py.import("hiob_contracts")?;let class=sdk.getattr("CharacterLockV1")?;
            let payload=py.import("json")?.call_method1("loads",(r#"{"contract_version":"CharacterLock.v1","workspace_id":"3c8102c6-ec84-4530-9606-1c977b090edc","brand_slug":"viewok","subject_id":"lead","version":1,"face_id":"face-1","voice_id":"voice-1","source_receipt_ref":"parzifal-receipt-1","source_record_version":1}"#,))?.cast_into::<PyDict>()?;
            payload.set_item("source_receipt_digest",format!("sha256:{}","1".repeat(64)))?;
            let digest=sdk.call_method1("derive_character_lock_digest_v1",(&payload,))?;assert!(digest.eq("sha256:56ce7a58420f437d3e3a61c53a4fb2137d19c4528981f35f23e97a29d28f77ed")?);payload.set_item("digest",&digest)?;
            for k in ["workspace_id","brand_slug","face_id","voice_id","source_record_version"]{let d=payload.copy()?;if k=="source_record_version"{d.set_item(k,2)?}else if k=="workspace_id"{d.set_item(k,"1cc18cfb-147d-4ad7-a4a1-f28e36ac2704")?}else{d.set_item(k,"changed")?;}
                assert!(class.call_method1("model_validate",(d,)).unwrap_err().to_string().contains("digest does not match"));}
            for k in ["face_id","voice_id","digest"]{let d=payload.copy()?;d.del_item(k)?;assert!(class.call_method1("model_validate",(d,)).is_err());}
            for (key,text) in [("provider","seedream"),("brand_id","2a86daca-f5f2-4a3d-a868-f283a0a57d84"),("brand_slug"," ")]{let d=payload.copy()?;d.set_item(key,text)?;assert!(class.call_method1("model_validate",(d,)).unwrap_err().to_string().contains(key));}
            for version in [0_i64,9_007_199_254_740_992]{let d=payload.copy()?;d.set_item("version",version)?;assert!(class.call_method1("model_validate",(d,)).unwrap_err().to_string().contains("version"));}
            let valid=payload.copy()?;valid.set_item("brand_slug","히옵-마케팅")?;valid.set_item("digest",sdk.call_method1("derive_character_lock_digest_v1",(&valid,))?)?;assert!(class.call_method1("model_validate",(valid,))?.getattr("brand_slug")?.eq("히옵-마케팅")?);
            let chr=py.import("builtins")?.getattr("chr")?;payload.set_item("subject_id",chr.call1((0xd800,))?)?;assert!(class.call_method1("model_validate",(&payload,)).unwrap_err().to_string().contains("valid Unicode scalar"));
            let parts=py.import("builtins")?.getattr("str")?.call1(("lead-",))?.call_method1("__add__",(chr.call1((0xd83d,))?,))?.call_method1("__add__",(chr.call1((0xde00,))?,))?;payload.set_item("subject_id",parts)?;payload.del_item("digest")?;
            assert!(sdk.call_method1("derive_character_lock_digest_v1",(&payload,))?.eq("sha256:c4254b3b72b36051dc1a18d7ddbd6b9dab25e178a265e9a252e638437f83c351")?);Ok(())
        }).unwrap()
    }
}
