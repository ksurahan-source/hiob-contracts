use crate::{
    classes::instance_method,
    typed_fields::{field_method, imports, model, model_with_validators, schema, FieldMethod},
};
use pyo3::{
    exceptions::{PyTypeError, PyValueError},
    prelude::*,
    types::{PyBool, PyCFunction, PyDict, PyInt, PyList, PySet, PyTuple},
};
type Obj<'p> = Bound<'p, PyAny>;
const PATH: &str = "hiob_contracts.story_script_review_v1";
const REQUEST: &str = "StoryScriptRequestV1";
const PRODUCT: &str = "StoryProductCardV1";
const CHARACTER: &str = "StoryCharacterCardV1";
const BUNDLE: &str = "StoryScriptReviewBundleV1";
#[pyfunction]
fn voice_text_metrics_v1(value: &Obj<'_>) -> PyResult<(usize, usize)> {
    Ok((
        value.len()?,
        value.call_method1("encode", ("utf-8",))?.len()?,
    ))
}
#[pyfunction]
fn story_voice_limits_v1(duration_ms: &Obj<'_>) -> PyResult<(usize, usize, usize)> {
    if duration_ms.is_instance_of::<PyBool>() || !duration_ms.is_instance_of::<PyInt>() {
        return Err(PyTypeError::new_err("duration_ms must be an integer"));
    }
    if duration_ms.lt(1)? || duration_ms.gt(55000)? {
        return Err(PyValueError::new_err(
            "duration_ms must be between 1 and 55000",
        ));
    }
    let d = duration_ms.extract::<usize>()?;
    Ok(((d * 3).div_ceil(1000), d * 12 / 1000, d * 32 / 1000))
}
fn digest<'p>(value: &Obj<'p>, exclude: Option<&str>) -> PyResult<Obj<'p>> {
    let m = value.py().import(PATH)?;
    let kw = PyDict::new(value.py());
    if let Some(f) = exclude {
        kw.set_item("exclude", PySet::new(value.py(), [f])?)?;
    }
    m.call_method("canonical_contract_digest_v1", (value,), Some(&kw))
}
fn assert_value(condition: bool, message: &str) -> PyResult<()> {
    if condition {
        Ok(())
    } else {
        Err(PyValueError::new_err(message.to_owned()))
    }
}
fn bound_digest<'p>(obj: &Obj<'p>, field: &str, msg: &str) -> PyResult<Obj<'p>> {
    assert_value(obj.getattr(field)?.eq(digest(obj, Some(field))?)?, msg)?;
    Ok(obj.clone())
}
#[pyfunction]
fn bind_product<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    bound_digest(
        obj,
        "card_digest",
        "card_digest does not match product card",
    )
}
#[pyfunction]
fn bind_character<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    bound_digest(
        obj,
        "card_digest",
        "card_digest does not match character card",
    )
}
fn calls(py: Python<'_>) -> PyResult<Obj<'_>> {
    py.import(PATH)?.getattr("StoryScriptPaidCallsV1")?.call0()
}
#[pyfunction]
fn bind_intake<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    assert_value(
        obj.getattr("intake_digest")?
            .eq(digest(&obj.getattr("intake")?, None)?)?,
        "intake_digest does not match the exact 13Q",
    )?;
    assert_value(
        obj.getattr("paid_calls")?.eq(calls(obj.py())?)?,
        "Step 1 paid_calls must authorize script only",
    )?;
    Ok(obj.clone())
}
fn default_duration() -> Py<PyAny> {
    Python::attach(|py| 48_i32.into_pyobject(py).unwrap().into_any().unbind())
}
#[pyfunction(signature=(cls,intake,*,target_duration_sec=default_duration()),text_signature="(cls, intake, *, target_duration_sec=48)")]
fn request_from<'p>(
    cls: &Obj<'p>,
    intake: &Obj<'p>,
    target_duration_sec: Py<PyAny>,
) -> PyResult<Obj<'p>> {
    let py = cls.py();
    let typ = py.import(PATH)?.getattr("StoryIntake13QV1")?;
    let intake = if intake.is_instance(&typ)? {
        intake.clone()
    } else {
        typ.call_method1("model_validate", (intake,))?
    };
    let kw = PyDict::new(py);
    kw.set_item("contract_version", "StoryScriptRequest.v1")?;
    kw.set_item("intake", &intake)?;
    kw.set_item("target_duration_sec", target_duration_sec)?;
    kw.set_item("paid_calls", calls(py)?)?;
    kw.set_item("intake_digest", digest(&intake, None)?)?;
    cls.call((), Some(&kw))
}
fn copy_attrs(input: &Obj<'_>, fields: &[&str], out: &Bound<'_, PyDict>) -> PyResult<()> {
    for &f in fields {
        out.set_item(f, input.getattr(f)?)?;
    }
    Ok(())
}
fn sealed<'p>(cls: &Obj<'p>, kw: &Bound<'p, PyDict>, field: &str) -> PyResult<Obj<'p>> {
    kw.set_item(field, digest(kw.as_any(), None)?)?;
    cls.call((), Some(kw))
}
#[pyfunction]
fn product_from<'p>(cls: &Obj<'p>, intake: &Obj<'p>) -> PyResult<Obj<'p>> {
    let kw = PyDict::new(cls.py());
    copy_attrs(
        intake,
        &["identity", "usp", "price", "benefit", "proof"],
        &kw,
    )?;
    sealed(cls, &kw, "card_digest")
}
#[pyfunction(signature=(cls,intake,*,card_id,role,name,age_range,appearance,wardrobe,visual_traits))]
#[allow(clippy::too_many_arguments)]
fn character_from<'p>(
    cls: &Obj<'p>,
    intake: &Obj<'p>,
    card_id: &Obj<'p>,
    role: &Obj<'p>,
    name: &Obj<'p>,
    age_range: &Obj<'p>,
    appearance: &Obj<'p>,
    wardrobe: &Obj<'p>,
    visual_traits: &Obj<'p>,
) -> PyResult<Obj<'p>> {
    let py = cls.py();
    let kw = PyDict::new(py);
    for (k, v) in [
        ("card_id", card_id),
        ("role", role),
        ("name", name),
        ("age_range", age_range),
        ("appearance", appearance),
        ("wardrobe", wardrobe),
    ] {
        kw.set_item(k, v)?;
    }
    kw.set_item(
        "visual_traits",
        py.get_type::<PyList>().call1((visual_traits,))?,
    )?;
    copy_attrs(
        intake,
        &[
            "audience",
            "pain",
            "jtbd",
            "voice_tone",
            "objection",
            "blocker",
        ],
        &kw,
    )?;
    sealed(cls, &kw, "card_digest")
}
#[pyfunction]
fn tuple_inputs<'p>(_cls: &Obj<'p>, value: &Obj<'p>) -> PyResult<Obj<'p>> {
    if value.is_instance_of::<PyList>() {
        value.py().get_type::<PyTuple>().call1((value,))
    } else {
        Ok(value.clone())
    }
}
#[pyfunction]
fn unique_traits<'p>(_cls: &Obj<'p>, value: &Obj<'p>) -> PyResult<Obj<'p>> {
    assert_value(
        value.len()? == value.py().get_type::<PySet>().call1((value,))?.len()?,
        "visual_traits must be unique",
    )?;
    Ok(value.clone())
}
#[pyfunction]
fn bind_beat<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let (chars, bytes) = voice_text_metrics_v1(&obj.getattr("voice_text")?)?;
    assert_value(
        obj.getattr("voice_char_count")?.eq(chars)?,
        "voice_char_count does not match voice_text",
    )?;
    assert_value(
        obj.getattr("voice_utf8_bytes")?.eq(bytes)?,
        "voice_utf8_bytes does not match voice_text",
    )?;
    let (min, max, max_bytes) = story_voice_limits_v1(&obj.getattr("duration_ms")?)?;
    assert_value(
        (min..=max).contains(&chars),
        "voice text exceeds timed speech character limits",
    )?;
    assert_value(
        bytes <= max_bytes,
        "voice text exceeds timed speech UTF-8 limit",
    )?;
    Ok(obj.clone())
}
fn dump<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let kw = PyDict::new(obj.py());
    kw.set_item("mode", "json")?;
    obj.call_method("model_dump", (), Some(&kw))
}
fn dumps<'p>(objs: &Obj<'p>) -> PyResult<Bound<'p, PyList>> {
    let out = PyList::empty(objs.py());
    for row in objs.try_iter()? {
        out.append(dump(&row?)?)?;
    }
    Ok(out)
}
fn total<'p>(rows: &Obj<'p>, field: &str) -> PyResult<Obj<'p>> {
    let mut sum = 0i32.into_pyobject(rows.py())?.into_any();
    for row in rows.try_iter()? {
        sum = sum.add(row?.getattr(field)?)?;
    }
    Ok(sum)
}
#[pyfunction(signature=(cls,*,request,hook,product_card,character_cards,beats))]
fn build<'p>(
    cls: &Obj<'p>,
    request: &Obj<'p>,
    hook: &Obj<'p>,
    product_card: &Obj<'p>,
    character_cards: &Obj<'p>,
    beats: &Obj<'p>,
) -> PyResult<Obj<'p>> {
    let kw = PyDict::new(cls.py());
    kw.set_item("contract_version", "StoryScriptReviewBundle.v1")?;
    kw.set_item("source_intake_digest", request.getattr("intake_digest")?)?;
    kw.set_item("hook", hook)?;
    kw.set_item(
        "target_duration_sec",
        request.getattr("target_duration_sec")?,
    )?;
    kw.set_item("product_card", dump(product_card)?)?;
    kw.set_item("character_cards", dumps(character_cards)?)?;
    kw.set_item("beats", dumps(beats)?)?;
    kw.set_item("paid_calls", dump(&request.getattr("paid_calls")?)?)?;
    kw.set_item("total_voice_char_count", total(beats, "voice_char_count")?)?;
    kw.set_item("total_voice_utf8_bytes", total(beats, "voice_utf8_bytes")?)?;
    sealed(cls, &kw, "bundle_digest")
}
#[pyfunction]
fn bind_review<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let beats = obj.getattr("beats")?;
    assert_value(
        beats.len()? == 16,
        "script review requires exactly 16 beats",
    )?;
    for (i, beat) in beats.try_iter()?.enumerate() {
        assert_value(
            beat?.getattr("beat_index")?.eq(i)?,
            "script review beat indices must be exactly 0..15",
        )?;
    }
    let first = beats.get_item(0)?;
    let hook = obj.getattr("hook")?;
    assert_value(
        first.getattr("script_text")?.eq(&hook)? && first.getattr("voice_text")?.eq(&hook)?,
        "first beat must equal the system hook",
    )?;
    let duration = total(&beats, "duration_ms")?;
    assert_value(
        duration.eq(obj.getattr("target_duration_sec")?.mul(1000)?)?,
        "beat duration must equal target_duration_sec",
    )?;
    let chars = total(&beats, "voice_char_count")?;
    let bytes = total(&beats, "voice_utf8_bytes")?;
    assert_value(
        obj.getattr("total_voice_char_count")?.eq(&chars)?,
        "total_voice_char_count does not match the timed script",
    )?;
    assert_value(
        obj.getattr("total_voice_utf8_bytes")?.eq(&bytes)?,
        "total_voice_utf8_bytes does not match the timed script",
    )?;
    let (min, max, max_bytes) = story_voice_limits_v1(&duration)?;
    assert_value(
        !chars.lt(min)? && !chars.gt(max)?,
        "total script exceeds timed speech character limits",
    )?;
    assert_value(
        !bytes.gt(max_bytes)?,
        "total script exceeds timed speech UTF-8 limit",
    )?;
    let cards = obj.getattr("character_cards")?;
    let ids = PySet::empty(obj.py())?;
    let mut leads = 0;
    for row in cards.try_iter()? {
        let card = row?;
        ids.add(card.getattr("card_id")?)?;
        if card.getattr("role")?.eq("lead")? {
            leads += 1;
        }
    }
    assert_value(
        cards.len()? == ids.len(),
        "character card_id values must be unique",
    )?;
    assert_value(leads == 1, "character cards require exactly one lead")?;
    assert_value(
        obj.getattr("paid_calls")?.eq(calls(obj.py())?)?,
        "script review paid_calls must exclude every media call",
    )?;
    bound_digest(
        obj,
        "bundle_digest",
        "bundle_digest does not match script review bundle",
    )
}
fn class_method(
    m: &Bound<'_, PyModule>,
    class: &str,
    name: &str,
    func: Bound<'_, PyCFunction>,
) -> PyResult<()> {
    let descriptor = instance_method(m, class, name, func.into_any())?;
    m.getattr(class)?.setattr(
        name,
        m.py()
            .import("builtins")?
            .call_method1("classmethod", (descriptor,))?,
    )
}
pub fn install(m: &Bound<'_, PyModule>) -> PyResult<()> {
    imports(m, "typing", &["Any", "Literal", "Mapping"])?;
    imports(
        m,
        "pydantic",
        &["BaseModel", "Field", "field_validator", "model_validator"],
    )?;
    imports(
        m,
        "hiob_contracts.ares_script_revision_v1",
        &[
            "DigestStr",
            "NonBlankStr",
            "NonNegativeInt",
            "_FROZEN_STRICT",
            "canonical_contract_digest_v1",
        ],
    )?;
    m.add("_MIN_VOICE_CHARS_PER_SECOND", 3)?;
    m.add("_MAX_VOICE_CHARS_PER_SECOND", 12)?;
    m.add("_MAX_VOICE_UTF8_BYTES_PER_SECOND", 32)?;
    m.add_function(wrap_pyfunction!(voice_text_metrics_v1, m)?)?;
    m.add_function(wrap_pyfunction!(story_voice_limits_v1, m)?)?;
    let specs = schema(m, include_str!("schema/story_script_review_v1.json"))?;
    for cls in ["StoryIntake13QV1", "StoryScriptPaidCallsV1"] {
        model(m, &specs, cls, None, None)?;
    }
    for (class, name, f) in [
        (REQUEST, "_bind_intake", wrap_pyfunction!(bind_intake, m)?),
        (PRODUCT, "_bind_card", wrap_pyfunction!(bind_product, m)?),
    ] {
        model(m, &specs, class, Some((name, f)), None)?;
    }
    let v = PyDict::new(m.py());
    for (name, mode, f) in [
        (
            "_traits_to_tuple",
            "before",
            wrap_pyfunction!(tuple_inputs, m)?,
        ),
        (
            "_unique_traits",
            "after",
            wrap_pyfunction!(unique_traits, m)?,
        ),
    ] {
        field_method(
            m,
            CHARACTER,
            &v,
            name,
            &["visual_traits"],
            FieldMethod::Validate(mode),
            f,
        )?;
    }
    model_with_validators(
        m,
        &specs,
        CHARACTER,
        Some(("_bind_card", wrap_pyfunction!(bind_character, m)?)),
        &v,
    )?;
    model(
        m,
        &specs,
        "StoryScriptBeatV1",
        Some(("_bind_speech_rate", wrap_pyfunction!(bind_beat, m)?)),
        None,
    )?;
    let v = PyDict::new(m.py());
    field_method(
        m,
        BUNDLE,
        &v,
        "_to_tuple",
        &["character_cards", "beats"],
        FieldMethod::Validate("before"),
        wrap_pyfunction!(tuple_inputs, m)?,
    )?;
    model_with_validators(
        m,
        &specs,
        BUNDLE,
        Some(("_bind_review", wrap_pyfunction!(bind_review, m)?)),
        &v,
    )?;
    for (class, name, f) in [
        (REQUEST, "from_intake", wrap_pyfunction!(request_from, m)?),
        (PRODUCT, "from_intake", wrap_pyfunction!(product_from, m)?),
        (
            CHARACTER,
            "from_intake",
            wrap_pyfunction!(character_from, m)?,
        ),
        (BUNDLE, "build", wrap_pyfunction!(build, m)?),
    ] {
        class_method(m, class, name, f)?;
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reviewed_script_builders_keep_customer_text_and_only_one_script_call() {
        Python::attach(|py| -> PyResult<()> {
            let m = py.import(PATH)?;
            let cases = py.import("json")?.call_method1(
                "loads",
                (include_str!("../tests/native/story-review.json"),),
            )?;
            let mut bundle = None;
            for row in cases.try_iter()? {
                let row = row?;
                if row.get_item("model")?.eq(BUNDLE)?
                    && row.contains("result")?
                    && row
                        .get_item("input")?
                        .get_item("target_duration_sec")?
                        .eq(48)?
                {
                    bundle = Some(row.get_item("input")?);
                    break;
                }
            }
            let source = bundle.unwrap();
            let intake = cases.get_item(0)?.get_item("input")?.get_item("intake")?;
            let request = m
                .getattr(REQUEST)?
                .call_method1("from_intake", (&intake,))?;
            let kw = PyDict::new(py);
            kw.set_item("target_duration_sec", py.None())?;
            assert!(m
                .getattr(REQUEST)?
                .call_method("from_intake", (&intake,), Some(&kw))
                .is_err());
            let intake = request.getattr("intake")?;
            let product = m
                .getattr(PRODUCT)?
                .call_method1("from_intake", (&intake,))?;
            let cards = PyList::empty(py);
            for item in source.get_item("character_cards")?.try_iter()? {
                let c = item?;
                let kw = PyDict::new(py);
                for f in [
                    "card_id",
                    "role",
                    "name",
                    "age_range",
                    "appearance",
                    "wardrobe",
                    "visual_traits",
                ] {
                    kw.set_item(f, c.get_item(f)?)?;
                }
                cards.append(m.getattr(CHARACTER)?.call_method(
                    "from_intake",
                    (&intake,),
                    Some(&kw),
                )?)?;
            }
            let beats = PyList::empty(py);
            for b in source.get_item("beats")?.try_iter()? {
                beats.append(
                    m.getattr("StoryScriptBeatV1")?
                        .call_method1("model_validate", (b?,))?,
                )?;
            }
            let kw = PyDict::new(py);
            kw.set_item("request", request)?;
            kw.set_item("product_card", product)?;
            kw.set_item("character_cards", &cards)?;
            kw.set_item("beats", &beats)?;
            kw.set_item("hook", source.get_item("hook")?)?;
            let rebuilt = m.getattr(BUNDLE)?.call_method("build", (), Some(&kw))?;
            assert!(dump(&rebuilt)?.eq(&source)?);
            let copied = |obj: &Obj<'_>, field: &str, value: &Obj<'_>| -> PyResult<Py<PyAny>> {
                let update = PyDict::new(py);
                update.set_item(field, value)?;
                let kw = PyDict::new(py);
                kw.set_item("update", update)?;
                Ok(obj.call_method("model_copy", (), Some(&kw))?.unbind())
            };
            let dup = PyTuple::new(py, [cards.get_item(0)?, cards.get_item(0)?])?;
            assert!(copied(&rebuilt, "character_cards", dup.as_any())?
                .bind(py)
                .call_method0("_bind_review")
                .unwrap_err()
                .to_string()
                .contains("card_id values must be unique"));
            let paid = PyDict::new(py);
            paid.set_item("image", 1)?;
            let invalid = m.getattr("StoryScriptPaidCallsV1")?.call_method(
                "model_construct",
                (),
                Some(&paid),
            )?;
            assert!(copied(&rebuilt, "paid_calls", &invalid)?
                .bind(py)
                .call_method0("_bind_review")
                .unwrap_err()
                .to_string()
                .contains("exclude every media call"));
            assert!(m
                .call_method1("story_voice_limits_v1", (true,))
                .unwrap_err()
                .is_instance_of::<PyTypeError>(py));
            assert!(m
                .call_method1("story_voice_limits_v1", (55001,))
                .unwrap_err()
                .is_instance_of::<PyValueError>(py));
            Ok(())
        })
        .unwrap()
    }
}
