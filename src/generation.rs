use crate::{
    classes::instance_method,
    typed_fields::{field_method, imports, model_with_validators, schema, FieldMethod},
};
use pyo3::{
    exceptions::PyValueError,
    prelude::*,
    types::{PyBool, PyDict, PyFloat, PyInt, PyList, PyString, PyTuple},
};
type Obj<'p> = Bound<'p, PyAny>;
const FIELDS: [&str; 12] = [
    "contract_version",
    "workspace_id",
    "run_id",
    "script_revision_id",
    "plan_revision_id",
    "factory_revision",
    "character_lock",
    "voice_spec",
    "current_character",
    "conflict",
    "adjacent_beat_summaries",
    "memories",
];
const REVISION_ERROR: &str = "factory_revision must be an integer";
const PATTERN:&str="[^\u{0009}-\u{000D}\u{0020}\u{00A0}\u{1680}\u{2000}-\u{200A}\u{2028}\u{2029}\u{202F}\u{205F}\u{3000}\u{FEFF}]";
#[pyfunction]
fn _valid_unicode_scalars<'p>(value: &Obj<'p>) -> PyResult<Obj<'p>> {
    value
        .extract::<String>()
        .map_err(|_| PyValueError::new_err("text must contain valid Unicode scalar values"))?;
    Ok(value.clone())
}
#[pyfunction]
fn _contract_nonblank<'p>(value: &Obj<'p>) -> PyResult<Obj<'p>> {
    if value
        .py()
        .import("hiob_contracts.brand_scope")?
        .call_method1("is_contract_blank", (value,))?
        .is_truthy()?
    {
        return Err(PyValueError::new_err("string must not be blank"));
    }
    Ok(value.clone())
}
#[pyfunction]
fn _assert_json_unicode_scalars(value: &Obj<'_>) -> PyResult<()> {
    if value.is_instance_of::<PyString>() {
        _valid_unicode_scalars(value)?;
    } else if value.is_instance(&value.py().import("collections.abc")?.getattr("Mapping")?)? {
        for pair in value.call_method0("items")?.try_iter()? {
            let pair = pair?;
            _valid_unicode_scalars(pair.get_item(0)?.str()?.as_any())?;
            _assert_json_unicode_scalars(&pair.get_item(1)?)?;
        }
    } else if value.is_instance_of::<PyList>() || value.is_instance_of::<PyTuple>() {
        for item in value.try_iter()? {
            _assert_json_unicode_scalars(&item?)?;
        }
    }
    Ok(())
}
#[pyfunction]
fn _normalize_factory_revision<'p>(value: &Obj<'p>) -> PyResult<Obj<'p>> {
    let err = || PyValueError::new_err(REVISION_ERROR);
    if value.is_instance_of::<PyBool>() {
        return Err(err());
    }
    let v = if value.is_instance_of::<PyFloat>() {
        if !value.call_method0("is_integer")?.is_truthy()? {
            return Err(err());
        }
        value.py().get_type::<PyInt>().call1((value,))?
    } else if value.is_instance_of::<PyInt>() {
        value.clone()
    } else {
        return Err(err());
    };
    if v.lt(0)? || v.gt(2_147_483_647)? {
        return Err(PyValueError::new_err(
            "factory_revision must be an int4 value",
        ));
    }
    Ok(v)
}
fn dump_json<'p>(value: &Obj<'p>) -> PyResult<Obj<'p>> {
    let kw = PyDict::new(value.py());
    kw.set_item("mode", "json")?;
    value.call_method("model_dump", (), Some(&kw))
}
#[pyfunction]
fn derive_ares_script_generation_input_digest_v1<'p>(value: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = value.py();
    let data = if value.is_instance(&py.import("pydantic")?.getattr("BaseModel")?)? {
        dump_json(value)?
    } else {
        py.get_type::<PyDict>().call1((value,))?
    };
    let body = PyDict::new(py);
    for key in FIELDS {
        if !data.contains(key)? {
            return Err(PyValueError::new_err(format!(
                "{key} is required for generation input digest"
            )));
        }
        body.set_item(key, data.get_item(key)?)?;
    }
    body.set_item(
        "factory_revision",
        _normalize_factory_revision(&data.get_item("factory_revision")?)?,
    )?;
    _assert_json_unicode_scalars(body.as_any())?;
    py.import("hiob_contracts.factory")?
        .call_method1("sha256_digest", (body,))
}
#[pyfunction(signature=(*invariants))]
fn _semantic_model_config<'p>(invariants: &Bound<'p, PyTuple>) -> PyResult<Obj<'p>> {
    let py = invariants.py();
    let base = py
        .import("hiob_contracts.ares_script_revision_v1")?
        .getattr("_FROZEN_STRICT")?
        .cast_into::<PyDict>()?
        .copy()?;
    let extra = PyDict::new(py);
    extra.set_item("x-hiob-validation", "pydantic-runtime-required")?;
    extra.set_item(
        "x-hiob-semantic-invariants",
        py.get_type::<PyList>().call1((invariants,))?,
    )?;
    base.set_item("json_schema_extra", extra)?;
    Ok(base.into_any())
}
#[pyfunction]
fn bind_identity<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let kw = PyDict::new(obj.py());
    for (k, s) in [
        ("subject_id", "persona_id"),
        ("face_id", "face_id"),
        ("voice_id", "voice_id"),
        ("identity_binding_digest", "identity_binding_digest"),
    ] {
        kw.set_item(k, obj.getattr(s)?)?;
    }
    let errors = obj
        .py()
        .import("hiob_contracts.character_identity_v1")?
        .call_method("character_identity_binding_errors_v1", (), Some(&kw))?;
    if errors.is_truthy()? {
        return Err(PyValueError::new_err(
            errors.get_item(0)?.extract::<String>()?,
        ));
    }
    Ok(obj.clone())
}
#[pyfunction]
fn bind_voice<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    if !obj.getattr("voice_spec_digest")?.eq(obj
        .py()
        .import("hiob_contracts.voice_spec_v1")?
        .call_method1("derive_voice_spec_digest_v1", (obj,))?)?
    {
        return Err(PyValueError::new_err(
            "voice_spec_digest does not match VoiceSpec content",
        ));
    }
    Ok(obj.clone())
}
#[pyfunction]
fn bind_scope<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    if !obj
        .getattr("voice_spec")?
        .getattr("subject_id")?
        .eq(obj.getattr("character_lock")?.getattr("persona_id")?)?
    {
        return Err(PyValueError::new_err(
            "voice_spec.subject_id must match character_lock.persona_id",
        ));
    }
    if !obj
        .getattr("generation_input_digest")?
        .eq(derive_ares_script_generation_input_digest_v1(obj)?)?
    {
        return Err(PyValueError::new_err(
            "generation_input_digest does not match generation input",
        ));
    }
    Ok(obj.clone())
}
#[pyfunction]
fn tuples<'p>(_cls: &Obj<'p>, value: &Obj<'p>) -> PyResult<Obj<'p>> {
    if value.is_instance_of::<PyList>() {
        value.py().get_type::<PyTuple>().call1((value,))
    } else {
        Ok(value.clone())
    }
}
#[pyfunction]
fn json_integer<'p>(_cls: &Obj<'p>, value: &Obj<'p>) -> PyResult<Obj<'p>> {
    _normalize_factory_revision(value)
}
#[pyfunction(signature=(obj,*,update=None,deep=false))]
fn model_copy<'p>(obj: &Obj<'p>, update: Option<&Obj<'p>>, deep: bool) -> PyResult<Obj<'p>> {
    let py = obj.py();
    let kw = PyDict::new(py);
    if let Some(x) = update {
        if x.is_truthy()? {
            let body = dump_json(obj)?;
            body.call_method1("update", (x,))?;
            kw.set_item("strict", true)?;
            return obj
                .get_type()
                .call_method("model_validate", (body,), Some(&kw));
        }
    }
    kw.set_item("deep", deep)?;
    py.import("pydantic")?
        .getattr("BaseModel")?
        .call_method("model_copy", (obj,), Some(&kw))
}
pub fn install(m: &Bound<'_, PyModule>) -> PyResult<()> {
    imports(m, "typing", &["Annotated", "Any", "Literal", "Mapping"])?;
    imports(
        m,
        "pydantic",
        &[
            "AfterValidator",
            "BaseModel",
            "ConfigDict",
            "Field",
            "StringConstraints",
            "field_validator",
            "model_validator",
        ],
    )?;
    imports(
        m,
        "hiob_contracts.ares_script_revision_v1",
        &["_FROZEN_STRICT"],
    )?;
    imports(
        m,
        "hiob_contracts.character_identity_v1",
        &["character_identity_binding_errors_v1"],
    )?;
    imports(m, "hiob_contracts.brand_scope", &["is_contract_blank"])?;
    imports(m, "hiob_contracts.factory", &["sha256_digest"])?;
    imports(
        m,
        "hiob_contracts.voice_spec_v1",
        &["derive_voice_spec_digest_v1"],
    )?;
    m.add("_DIGEST_FIELDS", PyTuple::new(m.py(), FIELDS)?)?;
    m.add("_CONTRACT_NONBLANK_PATTERN", PATTERN)?;
    m.add("_FACTORY_REVISION_INTEGER_ERROR", REVISION_ERROR)?;
    m.add_function(wrap_pyfunction!(_contract_nonblank, m)?)?;
    m.add_function(wrap_pyfunction!(_valid_unicode_scalars, m)?)?;
    m.add_function(wrap_pyfunction!(_assert_json_unicode_scalars, m)?)?;
    m.add_function(wrap_pyfunction!(_normalize_factory_revision, m)?)?;
    m.add_function(wrap_pyfunction!(_semantic_model_config, m)?)?;
    m.add_function(wrap_pyfunction!(
        derive_ares_script_generation_input_digest_v1,
        m
    )?)?;
    for n in [80, 120, 128, 200, 256, 300, 500, 512] {
        let kw = PyDict::new(m.py());
        kw.set_item("min_length", 1)?;
        kw.set_item("max_length", n)?;
        kw.set_item("pattern", PATTERN)?;
        let a = m.getattr("Annotated")?.get_item((
            m.py().get_type::<PyString>(),
            m.call_method("StringConstraints", (), Some(&kw))?,
            m.call_method1("AfterValidator", (m.getattr("_contract_nonblank")?,))?,
            m.call_method1("AfterValidator", (m.getattr("_valid_unicode_scalars")?,))?,
        ))?;
        m.add(format!("Text{n}"), a)?;
    }
    let raw = include_str!("schema/script_generation_v1.json");
    let specs = schema(m, raw)?;
    for (class, after, fields) in [
        (
            "AresCharacterIdentityProjectionV1",
            Some(("_bind_face_and_voice", wrap_pyfunction!(bind_identity, m)?)),
            &[][..],
        ),
        ("AresProvenanceMemoryV1", None, &[][..]),
        (
            "AresVoiceSpecProjectionV1",
            Some(("_bind_voice_spec", wrap_pyfunction!(bind_voice, m)?)),
            &["vocabulary", "forbidden_phrases", "approved_examples"][..],
        ),
        (
            "AresScriptGenerationInputV1",
            Some(("_bind_scope_and_digest", wrap_pyfunction!(bind_scope, m)?)),
            &["adjacent_beat_summaries", "memories"][..],
        ),
    ] {
        let validators = PyDict::new(m.py());
        if class == "AresScriptGenerationInputV1" {
            field_method(
                m,
                class,
                &validators,
                "_json_integer_parity",
                &["factory_revision"],
                FieldMethod::Validate("before"),
                wrap_pyfunction!(json_integer, m)?,
            )?;
        }
        if !fields.is_empty() {
            field_method(
                m,
                class,
                &validators,
                "_tuples",
                fields,
                FieldMethod::Validate("before"),
                wrap_pyfunction!(tuples, m)?,
            )?;
        }
        model_with_validators(m, &specs, class, after, &validators)?;
    }
    let name = "AresScriptGenerationInputV1";
    m.getattr(name)?.setattr(
        "model_copy",
        instance_method(
            m,
            name,
            "model_copy",
            wrap_pyfunction!(model_copy, m)?.into_any(),
        )?,
    )?;
    crate::typed_fields::finish_exports(m, raw)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn provider_input_keeps_exact_schema_scope_and_digest() {
        Python::attach(|py| -> PyResult<()> {
            let m = py.import("hiob_contracts.planets.ares.script_generation_v1")?;
            let json = py.import("json")?;
            let gold = json.call_method1(
                "loads",
                (include_str!("../tests/native/ares-generation.json"),),
            )?;
            let cls = m.getattr("AresScriptGenerationInputV1")?;
            let copy = py.import("copy")?;
            let original = gold.get_item("payload")?;
            let instance = cls.call_method1("model_validate", (&original,))?;
            assert!(py
                .import("hiob_contracts")?
                .getattr("AresScriptGenerationInputV1")?
                .is(&cls));
            assert!(cls
                .call_method0("model_json_schema")?
                .eq(gold.get_item("schema")?)?);
            assert!(instance
                .getattr("adjacent_beat_summaries")?
                .is_instance_of::<PyTuple>());
            assert!(instance.setattr("conflict", "mutated").is_err());
            assert!(instance.call_method0("model_copy")?.eq(&instance)?);
            let kw = PyDict::new(py);
            let update = PyDict::new(py);
            update.set_item("current_character", "mutated")?;
            kw.set_item("update", update)?;
            assert!(instance.call_method("model_copy", (), Some(&kw)).is_err());
            let digest = |v: &Obj<'_>| -> PyResult<String> {
                m.call_method1("derive_ares_script_generation_input_digest_v1", (v,))?
                    .extract()
            };
            let seal = "sha256:43b376a18dbdb3fda7035ce06bd36188dff58191a2f9cdb6edf1078a6aa21f3f";
            assert_eq!(digest(&instance)?, seal);
            for (parent, key) in [
                ("character_lock", "face_id"),
                ("voice_spec", "subject_id"),
                ("", "current_character"),
            ] {
                let raw = copy.call_method1("deepcopy", (&original,))?;
                let part = if parent.is_empty() {
                    raw.clone()
                } else {
                    raw.get_item(parent)?
                };
                part.set_item(key, "other")?;
                assert!(cls.call_method1("model_validate", (&raw,)).is_err());
                if parent == "voice_spec" {
                    part.set_item(
                        "voice_spec_digest",
                        py.import("hiob_contracts.voice_spec_v1")?
                            .call_method1("derive_voice_spec_digest_v1", (&part,))?,
                    )?;
                    raw.set_item("generation_input_digest", digest(&raw)?)?;
                    let err = cls.call_method1("model_validate", (&raw,)).unwrap_err();
                    assert!(err.to_string().contains("must match character_lock"));
                }
            }
            for (parent, key) in [
                ("", "adjacent_beat_summaries"),
                ("", "memories"),
                ("voice_spec", "contract_version"),
            ] {
                let raw = copy.call_method1("deepcopy", (&original,))?;
                let part = if parent.is_empty() {
                    raw.clone()
                } else {
                    raw.get_item(parent)?
                };
                part.del_item(key)?;
                assert!(cls.call_method1("model_validate", (&raw,)).is_err());
            }
            let raw = copy.call_method1("deepcopy", (&original,))?;
            raw.set_item("production_plan", "extra")?;
            assert!(cls.call_method1("model_validate", (&raw,)).is_err());
            raw.del_item("production_plan")?;
            let prior = raw.get_item("memories")?.get_item(0)?;
            raw.set_item(
                "memories",
                PyList::new(py, [&prior, &prior, &prior, &prior])?,
            )?;
            raw.set_item("generation_input_digest", digest(&raw)?)?;
            assert!(cls.call_method1("model_validate", (&raw,)).is_err());
            let raw = copy.call_method1("deepcopy", (&original,))?;
            for (text, ok) in [
                ("\u{85}".to_owned(), true),
                ("\u{feff}".to_owned(), false),
                ("🐈".repeat(500), true),
                ("🐈".repeat(501), false),
            ] {
                raw.set_item("current_character", text)?;
                raw.set_item("generation_input_digest", digest(&raw)?)?;
                assert_eq!(cls.call_method1("model_validate", (&raw,)).is_ok(), ok);
            }
            assert!(m.call_method1("_contract_nonblank", ("\u{feff}",)).is_err());
            let surrogate = py.import("builtins")?.call_method1("chr", (0xd800,))?;
            raw.set_item("current_character", surrogate)?;
            assert!(digest(&raw)
                .unwrap_err()
                .to_string()
                .contains("Unicode scalar"));
            let raw = copy.call_method1("deepcopy", (&original,))?;
            raw.del_item("run_id")?;
            assert!(digest(&raw)
                .unwrap_err()
                .to_string()
                .contains("run_id is required"));
            let raw = copy.call_method1("deepcopy", (&original,))?;
            for token in ["true", "\"7\"", "7.5", "-1", "2147483648", "7.0", "7e0"] {
                let value = json.call_method1("loads", (token,))?;
                raw.set_item("factory_revision", value)?;
                if token == "7.0" || token == "7e0" {
                    assert_eq!(digest(&raw)?, seal);
                    assert!(cls
                        .call_method1("model_validate", (&raw,))?
                        .getattr("factory_revision")?
                        .is_instance_of::<PyInt>());
                } else {
                    assert!(digest(&raw)
                        .unwrap_err()
                        .to_string()
                        .contains("factory_revision"));
                }
            }
            Ok(())
        })
        .unwrap()
    }
}
