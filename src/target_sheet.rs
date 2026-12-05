use crate::classes::{frozen_classes, instance_method};
use pyo3::{
    prelude::*,
    types::{PyDict, PyInt, PyList, PyString, PyTuple},
};
type Obj<'p> = Bound<'p, PyAny>;
const MOD: &str = "hiob_contracts.target_sheet";
const LAYERS: [(&str, &str); 4] = [
    ("identity", "IdentityLayer"),
    ("grounding", "GroundingLayer"),
    ("persona", "PersonaLayer"),
    ("visual", "CharacterMasterSheet"),
];
fn typed<'p>(py: Python<'p>, name: &str) -> PyResult<Obj<'p>> {
    py.import(MOD)?.getattr(name)
}
fn create<'p>(py: Python<'p>, name: &str, kw: &Bound<'p, PyDict>) -> PyResult<Obj<'p>> {
    typed(py, name)?.call((), Some(kw))
}
fn copy_fields(src: &Obj<'_>, dst: &Bound<'_, PyDict>, fields: &[&str]) -> PyResult<()> {
    for &key in fields {
        dst.set_item(key, src.getattr(key)?)?;
    }
    Ok(())
}
fn data<'p>(d: &Obj<'p>) -> PyResult<Obj<'p>> {
    Ok(if d.is_truthy()? {
        d.clone()
    } else {
        PyDict::new(d.py()).into_any()
    })
}
fn get<'p>(d: &Obj<'p>, key: &str) -> PyResult<Obj<'p>> {
    d.call_method1("get", (key,))
}
fn default_text<'p>(v: &Obj<'p>, default: &str) -> PyResult<Obj<'p>> {
    Ok(if v.is_truthy()? {
        v.str()?.into_any()
    } else {
        PyString::new(v.py(), default).into_any()
    })
}
#[pyfunction(signature=(data,key,default=""))]
fn _text_value<'p>(data: &Obj<'p>, key: &str, default: &str) -> PyResult<Obj<'p>> {
    default_text(&get(data, key)?, default)
}
#[pyfunction]
fn _default_visual(py: Python<'_>) -> PyResult<Obj<'_>> {
    let kw = PyDict::new(py);
    kw.set_item("persona_id", "")?;
    create(py, "CharacterMasterSheet", &kw)
}
fn fields(name: &str) -> &'static [&'static str] {
    match name {
        "IdentityLayer" => IDENTITY_FIELDS,
        "GroundingLayer" => GROUNDING_FIELDS,
        "PersonaLayer" => PERSONA_MEMBERS,
        "ElementLocksProfile" => LOCK_MEMBERS,
        "SourceTag" => TAG_MEMBERS,
        "TargetProfile" => PROFILE_MEMBERS,
        _ => &[],
    }
}
fn ordinary_to<'p>(obj: &Obj<'p>, name: &str) -> PyResult<Bound<'p, PyDict>> {
    let out = PyDict::new(obj.py());
    copy_fields(obj, &out, fields(name))?;
    for key in fields(name) {
        if matches!(*key, "angles" | "expressions" | "source_tags") {
            let list = PyList::empty(obj.py());
            for v in obj.getattr(*key)?.try_iter()? {
                let v = v?;
                list.append(if *key == "source_tags" || v.hasattr("to_dict")? {
                    v.call_method0("to_dict")?
                } else {
                    v
                })?;
            }
            out.set_item(*key, list)?;
        }
    }
    Ok(out)
}
fn ordinary_from<'p>(cls: &Obj<'p>, d: &Obj<'p>, name: &str) -> PyResult<Obj<'p>> {
    let py = cls.py();
    let d = data(d)?;
    let kw = PyDict::new(py);
    for &key in fields(name) {
        let v = get(&d, key)?;
        let val = match key {
            "age" if !v.is_none() => py.get_type::<PyInt>().call1((v,))?,
            "age" => v,
            "source_tags" => {
                let tags = PyList::empty(py);
                if v.is_truthy()? {
                    for tag in v.try_iter()? {
                        tags.append(typed(py, "SourceTag")?.call_method1("from_dict", (tag?,))?)?;
                    }
                }
                tags.into_any()
            }
            "angles" | "expressions" | "wardrobe" => {
                if v.is_truthy()? {
                    v
                } else {
                    PyList::empty(py).into_any()
                }
            }
            "language" => default_text(&v, "ko")?,
            "confidence" | "approval_status" => default_text(&v, "approved")?,
            _ => default_text(&v, "")?,
        };
        kw.set_item(key, val)?;
    }
    cls.call((), Some(&kw))
}
fn vocabulary(
    obj: &Obj<'_>,
    name: &str,
    errors: &mut Vec<String>,
    key: &str,
    values: &[&str],
) -> PyResult<()> {
    let v = obj.getattr(key)?;
    if v.is_truthy()? && !PyTuple::new(obj.py(), values)?.contains(&v)? {
        errors.push(format!("{name}.{key} 미지원: {v}"));
    }
    Ok(())
}
fn layer_errors(obj: &Obj<'_>, name: &str) -> PyResult<Vec<String>> {
    let mut errs = Vec::new();
    match name {
        "IdentityLayer" => {
            for key in ["id", "name"] {
                if !obj.getattr(key)?.is_truthy()? {
                    errs.push(format!("{name}.{key} 없음"));
                }
            }
            vocabulary(
                obj,
                name,
                &mut errs,
                "gender",
                &["female", "male", "neutral"],
            )?;
            vocabulary(
                obj,
                name,
                &mut errs,
                "confidence",
                &["ear_test_pending", "approved"],
            )?;
        }
        "GroundingLayer" => {
            for key in ["pain_points_source", "blocker_source", "jtbd_source"] {
                vocabulary(
                    obj,
                    name,
                    &mut errs,
                    key,
                    &["naver_review", "catalog", "invented"],
                )?;
            }
        }
        _ => {
            vocabulary(
                obj,
                name,
                &mut errs,
                "protagonist_role",
                &["narrator", "hero", "heroine", "opponent"],
            )?;
            vocabulary(
                obj,
                name,
                &mut errs,
                "gender_axis",
                &["female_led", "hero", "neutral"],
            )?;
            vocabulary(
                obj,
                name,
                &mut errs,
                "gaze_mode",
                &["female_gaze", "neutral"],
            )?;
        }
    }
    Ok(errs)
}
#[pyfunction]
fn vivid_summary<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = obj.py();
    let parts = PyList::empty(py);
    let name = obj.getattr("name")?;
    if name.is_truthy()? {
        let age = obj.getattr("age")?;
        parts.append(if age.is_truthy()? {
            format!("{name}, {age}세")
        } else {
            format!("{name}, {}", obj.getattr("age_band")?)
        })?;
    }
    let region = obj.getattr("region")?;
    if region.is_truthy()? {
        parts.append(region)?;
    }
    let pain = obj.getattr("pain_points")?;
    if pain.is_truthy()? {
        parts.append(pain)?;
    }
    let mut summary = PyString::new(py, " / ")
        .call_method1("join", (parts,))?
        .extract::<String>()?;
    let blocker = obj.getattr("blocker")?;
    if blocker.is_truthy()? {
        summary.push_str(&format!(" ({blocker})"));
    }
    let jtbd = obj.getattr("jtbd")?;
    if jtbd.is_truthy()? {
        summary.push_str(&format!(" → {jtbd}"));
    }
    Ok(PyString::new(py, &summary).into_any())
}
#[pyfunction]
fn sheet_validate(obj: &Obj<'_>) -> PyResult<Vec<String>> {
    let mut errors = Vec::new();
    if !obj.getattr("persona_id")?.is_truthy()? {
        errors.push("TargetSheet.persona_id 없음".into());
    }
    for (key, _) in LAYERS {
        errors.extend(
            obj.getattr(key)?
                .call_method0("validate")?
                .extract::<Vec<String>>()?,
        );
    }
    Ok(errors)
}
#[pyfunction]
fn sheet_dict<'p>(obj: &Obj<'p>) -> PyResult<Bound<'p, PyDict>> {
    let out = PyDict::new(obj.py());
    out.set_item("persona_id", obj.getattr("persona_id")?)?;
    for (key, _) in LAYERS {
        out.set_item(key, obj.getattr(key)?.call_method0("to_dict")?)?;
    }
    Ok(out)
}
#[pyfunction]
fn sheet_from<'p>(cls: &Obj<'p>, d: &Obj<'p>) -> PyResult<Obj<'p>> {
    let d = data(d)?;
    let py = cls.py();
    let out = PyDict::new(py);
    out.set_item("persona_id", _text_value(&d, "persona_id", "")?)?;
    for (key, name) in LAYERS {
        out.set_item(
            key,
            typed(py, name)?.call_method1("from_dict", (get(&d, key)?,))?,
        )?;
    }
    cls.call((), Some(&out))
}
#[pyfunction]
fn element_locks_profile<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = obj.py();
    let out = PyDict::new(py);
    let persona = obj.getattr("persona")?;
    out.set_item("persona_id", obj.getattr("persona_id")?)?;
    copy_fields(
        &persona,
        &out,
        &[
            "gender_axis",
            "gaze_mode",
            "voice_persona",
            "protagonist_role",
        ],
    )?;
    let parts = PyList::empty(py);
    for key in ["narrative_arc", "backstory"] {
        let v = persona.getattr(key)?;
        if v.is_truthy()? {
            parts.append(v)?;
        }
    }
    out.set_item(
        "narrative_context",
        PyString::new(py, " → ").call_method1("join", (parts,))?,
    )?;
    copy_fields(
        &obj.getattr("visual")?,
        &out,
        &["angles", "expressions", "wardrobe"],
    )?;
    create(py, "ElementLocksProfile", &out)
}
#[pyfunction]
fn as_target_profile<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = obj.py();
    let target = PyDict::new(py);
    let person = obj.getattr("persona")?;
    let identity = obj.getattr("identity")?;
    let grounding = obj.getattr("grounding")?;
    target.set_item("persona_id", obj.getattr("persona_id")?)?;
    copy_fields(
        &identity,
        &target,
        &["name", "age", "age_band", "gender", "region"],
    )?;
    copy_fields(
        &person,
        &target,
        &["narrative_arc", "voice_persona", "speaking_style"],
    )?;
    let gender = default_text(&identity.getattr("gender")?, "neutral")?;
    let age = default_text(&identity.getattr("age_band")?, "unknown")?;
    target.set_item(
        "profile_image_placeholder",
        format!("avatar/{gender}/{age}/cute"),
    )?;
    let axis = person.getattr("gender_axis")?;
    if axis.is_truthy()? {
        target.set_item("gender_axis", axis)?;
    } else {
        let axis = if gender.eq("female")? || gender.contains("여")? {
            "female_led"
        } else if gender.eq("male")? || gender.contains("남")? {
            "male_led"
        } else {
            ""
        };
        target.set_item("gender_axis", axis)?;
    }
    let tags = PyList::empty(py);
    for key in ["pain_points", "blocker", "jtbd"] {
        let evidence = grounding.getattr(key)?;
        target.set_item(key, &evidence)?;
        if evidence.is_truthy()? {
            let source = grounding.getattr(format!("{key}_source"))?;
            let kw = PyDict::new(py);
            kw.set_item("field_name", key)?;
            kw.set_item(
                "source_type",
                if source.is_truthy()? {
                    source
                } else {
                    PyString::new(py, "invented").into_any()
                },
            )?;
            kw.set_item("evidence", evidence)?;
            tags.append(create(py, "SourceTag", &kw)?)?;
        }
    }
    target.set_item("source_tags", tags)?;
    target.set_item("approval_status", identity.getattr("confidence")?)?;
    create(py, "TargetProfile", &target)
}
#[pyfunction]
fn as_master_sheet<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = obj.py();
    let out = PyDict::new(py);
    let visual = obj.getattr("visual")?;
    let id = visual.getattr("persona_id")?;
    out.set_item(
        "persona_id",
        if id.is_truthy()? {
            id
        } else {
            obj.getattr("persona_id")?
        },
    )?;
    out.set_item(
        "identity",
        obj.getattr("identity")?.call_method0("to_dict")?,
    )?;
    out.set_item(
        "narrow_target",
        obj.getattr("grounding")?.call_method0("to_dict")?,
    )?;
    copy_fields(
        &visual,
        &out,
        &["angles", "expressions", "wardrobe", "role", "kind"],
    )?;
    create(py, "CharacterMasterSheet", &out)
}
#[pyfunction]
fn from_master_sheet<'p>(cls: &Obj<'p>, ms: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = cls.py();
    let kw = PyDict::new(py);
    kw.set_item("persona_id", ms.getattr("persona_id")?)?;
    kw.set_item("visual", ms)?;
    kw.set_item("persona", typed(py, "PersonaLayer")?.call0()?)?;
    for (field, name, from) in [
        ("identity", "IdentityLayer", "identity"),
        ("grounding", "GroundingLayer", "narrow_target"),
    ] {
        kw.set_item(
            field,
            typed(py, name)?.call_method1("from_dict", (ms.getattr(from)?,))?,
        )?;
    }
    cls.call((), Some(&kw))
}
#[pyfunction]
fn identity_from_janus_narrow<'p>(narrow_target: &Obj<'p>) -> PyResult<Obj<'p>> {
    let d = data(narrow_target)?;
    let kw = PyDict::new(d.py());
    for &field in IDENTITY_FIELDS {
        let mut v = get(&d, field)?;
        if matches!(field, "id" | "name") {
            let alias = get(
                &d,
                if field == "id" {
                    "persona_id"
                } else {
                    "profile_name"
                },
            )?;
            if alias.is_truthy()? {
                v = alias;
            }
        }
        kw.set_item(field, v)?;
    }
    ordinary_from(
        &typed(d.py(), "IdentityLayer")?,
        kw.as_any(),
        "IdentityLayer",
    )
}
#[pyfunction]
fn grounding_from_janus_narrow<'p>(narrow_target: &Obj<'p>) -> PyResult<Obj<'p>> {
    ordinary_from(
        &typed(narrow_target.py(), "GroundingLayer")?,
        narrow_target,
        "GroundingLayer",
    )
}
#[pyfunction(signature=(character_dict,protagonist_gender_axis=None))]
fn persona_from_ares_character<'p>(
    character_dict: &Obj<'p>,
    protagonist_gender_axis: Option<&Obj<'p>>,
) -> PyResult<Obj<'p>> {
    let py = character_dict.py();
    let d = data(character_dict)?;
    let kw = PyDict::new(py);
    for &k in PERSONA_MEMBERS {
        kw.set_item(k, _text_value(&d, k, "")?)?;
    }
    kw.set_item(
        "gender_axis",
        if let Some(v) = protagonist_gender_axis {
            default_text(v, "")?
        } else {
            PyString::new(py, "").into_any()
        },
    )?;
    let role = _text_value(&d, "protagonist_role", "")?;
    if !kw.as_any().get_item("gaze_mode")?.is_truthy()?
        && (role.eq("narrator")? || role.eq("opponent")?)
    {
        kw.set_item("gaze_mode", "neutral")?;
    }
    create(py, "PersonaLayer", &kw)
}
#[pyfunction(signature=(persona_id,identity,grounding,persona,visual=None))]
fn build_target_sheet<'p>(
    persona_id: &Obj<'p>,
    identity: &Obj<'p>,
    grounding: &Obj<'p>,
    persona: &Obj<'p>,
    visual: Option<&Obj<'p>>,
) -> PyResult<Obj<'p>> {
    let py = persona_id.py();
    let kw = PyDict::new(py);
    for (k, v) in [
        ("persona_id", persona_id),
        ("identity", identity),
        ("grounding", grounding),
        ("persona", persona),
    ] {
        kw.set_item(k, v)?;
    }
    let visual = match visual {
        Some(v) if v.is_truthy()? => v.clone(),
        _ => _default_visual(py)?,
    };
    kw.set_item("visual", visual)?;
    create(py, "TargetSheet", &kw)
}

const IDENTITY_FIELDS: &[&str] = &[
    "id",
    "name",
    "age",
    "age_band",
    "gender",
    "region",
    "background",
    "language",
    "confidence",
];
const GROUNDING_FIELDS: &[&str] = &[
    "pain_points",
    "pain_points_source",
    "blocker",
    "blocker_source",
    "jtbd",
    "jtbd_source",
    "activity_context",
    "interest",
    "children",
    "demographics",
    "voc_evidence",
];
const PERSONA_MEMBERS: &[&str] = &[
    "protagonist_role",
    "actor_archetype",
    "narrative_arc",
    "voice_persona",
    "voice_concept",
    "speaking_style",
    "logic_structure",
    "tone_and_manner",
    "backstory",
    "gender_axis",
    "gaze_mode",
];
const LOCK_MEMBERS: &[&str] = &[
    "persona_id",
    "gender_axis",
    "gaze_mode",
    "voice_persona",
    "protagonist_role",
    "narrative_context",
    "angles",
    "expressions",
    "wardrobe",
];
const TAG_MEMBERS: &[&str] = &["field_name", "source_type", "evidence"];
const PROFILE_MEMBERS: &[&str] = &[
    "persona_id",
    "name",
    "age",
    "age_band",
    "gender",
    "region",
    "profile_image_placeholder",
    "pain_points",
    "blocker",
    "jtbd",
    "narrative_arc",
    "voice_persona",
    "speaking_style",
    "gender_axis",
    "source_tags",
    "approval_status",
];
const PERSONA_FIELDS: &[&str] = &[
    "protagonist_role",
    "actor_archetype",
    "role_description",
    "narrative_arc",
    "voice_persona",
    "voice_concept",
    "speaking_style",
    "logic_structure",
    "tone_and_manner",
    "backstory",
    "gender_axis",
    "gaze_mode",
];
#[pyfunction]
fn to_identity<'p>(obj: &Obj<'p>) -> PyResult<Bound<'p, PyDict>> {
    ordinary_to(obj, "IdentityLayer")
}
#[pyfunction]
fn from_identity<'p>(cls: &Obj<'p>, d: &Obj<'p>) -> PyResult<Obj<'p>> {
    ordinary_from(cls, d, "IdentityLayer")
}
#[pyfunction]
fn validate_identity(obj: &Obj<'_>) -> PyResult<Vec<String>> {
    layer_errors(obj, "IdentityLayer")
}
#[pyfunction]
fn to_grounding<'p>(obj: &Obj<'p>) -> PyResult<Bound<'p, PyDict>> {
    ordinary_to(obj, "GroundingLayer")
}
#[pyfunction]
fn from_grounding<'p>(cls: &Obj<'p>, d: &Obj<'p>) -> PyResult<Obj<'p>> {
    ordinary_from(cls, d, "GroundingLayer")
}
#[pyfunction]
fn validate_grounding(obj: &Obj<'_>) -> PyResult<Vec<String>> {
    layer_errors(obj, "GroundingLayer")
}
#[pyfunction]
fn to_persona<'p>(obj: &Obj<'p>) -> PyResult<Bound<'p, PyDict>> {
    ordinary_to(obj, "PersonaLayer")
}
#[pyfunction]
fn from_persona<'p>(cls: &Obj<'p>, d: &Obj<'p>) -> PyResult<Obj<'p>> {
    ordinary_from(cls, d, "PersonaLayer")
}
#[pyfunction]
fn validate_persona(obj: &Obj<'_>) -> PyResult<Vec<String>> {
    layer_errors(obj, "PersonaLayer")
}
#[pyfunction]
fn to_lock<'p>(obj: &Obj<'p>) -> PyResult<Bound<'p, PyDict>> {
    ordinary_to(obj, "ElementLocksProfile")
}
#[pyfunction]
fn from_lock<'p>(cls: &Obj<'p>, d: &Obj<'p>) -> PyResult<Obj<'p>> {
    ordinary_from(cls, d, "ElementLocksProfile")
}
#[pyfunction]
fn validate_lock(obj: &Obj<'_>) -> PyResult<Vec<String>> {
    layer_errors(obj, "ElementLocksProfile")
}
#[pyfunction]
fn to_tag<'p>(obj: &Obj<'p>) -> PyResult<Bound<'p, PyDict>> {
    ordinary_to(obj, "SourceTag")
}
#[pyfunction]
fn from_tag<'p>(cls: &Obj<'p>, d: &Obj<'p>) -> PyResult<Obj<'p>> {
    ordinary_from(cls, d, "SourceTag")
}
#[pyfunction]
fn to_profile<'p>(obj: &Obj<'p>) -> PyResult<Bound<'p, PyDict>> {
    ordinary_to(obj, "TargetProfile")
}
#[pyfunction]
fn from_profile<'p>(cls: &Obj<'p>, d: &Obj<'p>) -> PyResult<Obj<'p>> {
    ordinary_from(cls, d, "TargetProfile")
}
pub fn install(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    for (path, names) in [
        ("typing", &["Optional"][..]),
        ("dataclasses", &["dataclass", "field"][..]),
        (
            "hiob_contracts.parzifal_master_sheet",
            &["CharacterMasterSheet", "SheetPanel", "_panels"][..],
        ),
    ] {
        let src = py.import(path)?;
        for &n in names {
            m.add(n, src.getattr(n)?)?;
        }
    }
    for (k, fields) in [
        ("IDENTITY_FIELDS", IDENTITY_FIELDS),
        ("GROUNDING_FIELDS", GROUNDING_FIELDS),
        ("PERSONA_FIELDS", PERSONA_FIELDS),
    ] {
        m.add(k, PyTuple::new(py, fields)?)?;
    }
    m.add_function(wrap_pyfunction!(_default_visual, m)?)?;
    m.add_function(wrap_pyfunction!(_text_value, m)?)?;
    m.add_function(wrap_pyfunction!(identity_from_janus_narrow, m)?)?;
    m.add_function(wrap_pyfunction!(grounding_from_janus_narrow, m)?)?;
    m.add_function(wrap_pyfunction!(persona_from_ares_character, m)?)?;
    m.add_function(wrap_pyfunction!(build_target_sheet, m)?)?;
    frozen_classes(m, include_str!("schema/target_sheet.json"))?;
    for (c, name, func, class_method) in [
        (
            "IdentityLayer",
            "to_dict",
            wrap_pyfunction!(to_identity, m)?,
            false,
        ),
        (
            "IdentityLayer",
            "from_dict",
            wrap_pyfunction!(from_identity, m)?,
            true,
        ),
        (
            "IdentityLayer",
            "validate",
            wrap_pyfunction!(validate_identity, m)?,
            false,
        ),
        (
            "GroundingLayer",
            "to_dict",
            wrap_pyfunction!(to_grounding, m)?,
            false,
        ),
        (
            "GroundingLayer",
            "from_dict",
            wrap_pyfunction!(from_grounding, m)?,
            true,
        ),
        (
            "GroundingLayer",
            "validate",
            wrap_pyfunction!(validate_grounding, m)?,
            false,
        ),
        (
            "PersonaLayer",
            "to_dict",
            wrap_pyfunction!(to_persona, m)?,
            false,
        ),
        (
            "PersonaLayer",
            "from_dict",
            wrap_pyfunction!(from_persona, m)?,
            true,
        ),
        (
            "PersonaLayer",
            "validate",
            wrap_pyfunction!(validate_persona, m)?,
            false,
        ),
        (
            "ElementLocksProfile",
            "to_dict",
            wrap_pyfunction!(to_lock, m)?,
            false,
        ),
        (
            "ElementLocksProfile",
            "from_dict",
            wrap_pyfunction!(from_lock, m)?,
            true,
        ),
        (
            "ElementLocksProfile",
            "validate",
            wrap_pyfunction!(validate_lock, m)?,
            false,
        ),
        ("SourceTag", "to_dict", wrap_pyfunction!(to_tag, m)?, false),
        (
            "SourceTag",
            "from_dict",
            wrap_pyfunction!(from_tag, m)?,
            true,
        ),
        (
            "TargetProfile",
            "to_dict",
            wrap_pyfunction!(to_profile, m)?,
            false,
        ),
        (
            "TargetProfile",
            "from_dict",
            wrap_pyfunction!(from_profile, m)?,
            true,
        ),
        (
            "TargetProfile",
            "vivid_summary",
            wrap_pyfunction!(vivid_summary, m)?,
            false,
        ),
        (
            "TargetSheet",
            "validate",
            wrap_pyfunction!(sheet_validate, m)?,
            false,
        ),
        (
            "TargetSheet",
            "to_dict",
            wrap_pyfunction!(sheet_dict, m)?,
            false,
        ),
        (
            "TargetSheet",
            "from_dict",
            wrap_pyfunction!(sheet_from, m)?,
            true,
        ),
        (
            "TargetSheet",
            "as_master_sheet",
            wrap_pyfunction!(as_master_sheet, m)?,
            false,
        ),
        (
            "TargetSheet",
            "element_locks_profile",
            wrap_pyfunction!(element_locks_profile, m)?,
            false,
        ),
        (
            "TargetSheet",
            "as_target_profile",
            wrap_pyfunction!(as_target_profile, m)?,
            false,
        ),
        (
            "TargetSheet",
            "from_master_sheet",
            wrap_pyfunction!(from_master_sheet, m)?,
            true,
        ),
    ] {
        let f = instance_method(m, c, name, func.into_any())?;
        let f = if class_method {
            py.import("builtins")?.call_method1("classmethod", (f,))?
        } else {
            f
        };
        m.getattr(c)?.setattr(name, f)?;
    }
    if m.hasattr("__all__")? {
        m.delattr("__all__")?;
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    fn materialize<'p>(m: &Bound<'p, PyModule>, v: &Obj<'p>) -> PyResult<Obj<'p>> {
        if let Ok(map) = v.cast::<PyDict>() {
            if let Some(cls) = map.get_item("$cls")? {
                let kw = materialize(m, &v.get_item("$fields")?)?.cast_into::<PyDict>()?;
                return m.getattr(cls.extract::<String>()?)?.call((), Some(&kw));
            }
            let out = PyDict::new(m.py());
            for (k, x) in map {
                out.set_item(k, materialize(m, &x)?)?;
            }
            return Ok(out.into_any());
        }
        if let Ok(list) = v.cast::<PyList>() {
            let out = PyList::empty(m.py());
            for x in list {
                out.append(materialize(m, &x)?)?;
            }
            return Ok(out.into_any());
        }
        Ok(v.clone())
    }
    #[test]
    fn target_layers_round_trip_source_tags_and_preserve_visual_authority() {
        Python::attach(|py| -> PyResult<()> {
            let m = py.import(MOD)?;
            let fixture = py.import("json")?.call_method1(
                "loads",
                (include_str!("../tests/native/target-sheet.json"),),
            )?;
            let pool = fixture.get_item("pool")?;
            let object = |idx: &Obj<'_>| materialize(&m, &pool.get_item(idx.extract::<usize>()?)?);
            for case in fixture.get_item("cases")?.try_iter()? {
                let case = case?;
                let method: String = case.get_item("method")?.extract()?;
                let owner: String = case.get_item("owner")?.extract()?;
                let kind: String = case.get_item("kind")?.extract()?;
                let mut args = case
                    .get_item("args")?
                    .try_iter()?
                    .map(|i| object(&i?))
                    .collect::<PyResult<Vec<_>>>()?;
                let kw = PyDict::new(py);
                for (k, v) in case.get_item("kwargs")?.cast::<PyDict>()? {
                    kw.set_item(k, object(&v)?)?;
                }
                let receiver = match kind.as_str() {
                    "function" => m.clone().into_any(),
                    "class" => m.getattr(&owner)?,
                    _ => args.remove(0),
                };
                let actual = receiver.call_method(&method, PyTuple::new(py, args)?, Some(&kw))?;
                let expected = object(&case.get_item("result")?)?;
                assert!(
                    actual.eq(&expected)?,
                    "{owner}.{method}: {actual} != {expected}"
                );
            }
            let sheet = m.getattr("TargetSheet")?;
            let kw = PyDict::new(py);
            kw.set_item("persona_id", "selected")?;
            kw.set_item("role", "lead")?;
            kw.set_item("kind", "lead_link")?;
            let visual = m.getattr("CharacterMasterSheet")?.call((), Some(&kw))?;
            for (gender, axis) in [("female", "female_led"), ("male", "male_led")] {
                let identity_kw = PyDict::new(py);
                identity_kw.set_item("gender", gender)?;
                let value = PyDict::new(py);
                value.set_item(
                    "identity",
                    m.getattr("IdentityLayer")?.call((), Some(&identity_kw))?,
                )?;
                value.set_item("visual", &visual)?;
                let target = sheet.call((), Some(&value))?;
                assert!(target
                    .call_method0("as_target_profile")?
                    .getattr("gender_axis")?
                    .eq(axis)?);
                let back = target.call_method0("as_master_sheet")?;
                assert!(back.getattr("role")?.eq("lead")?);
                assert!(back.getattr("kind")?.eq("lead_link")?);
            }
            Ok(())
        })
        .unwrap()
    }
}
