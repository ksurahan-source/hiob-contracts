use crate::{
    classes::instance_method,
    typed_fields::{imports, model, model_with_validators, schema},
};
use pyo3::{exceptions::PyValueError, prelude::*, types::PyDict};
use std::collections::HashSet;
type Obj<'p> = Bound<'p, PyAny>;
fn check(ok: bool, message: &str) -> PyResult<()> {
    if ok {
        Ok(())
    } else {
        Err(PyValueError::new_err(message.to_owned()))
    }
}
fn attr(o: &Obj<'_>, k: &str) -> PyResult<String> {
    o.getattr(k)?.extract()
}
fn number(o: &Obj<'_>, k: &str) -> PyResult<i64> {
    o.getattr(k)?.extract()
}
fn items<'p>(o: &Obj<'p>, k: &str) -> PyResult<Vec<Obj<'p>>> {
    o.getattr(k)?.try_iter()?.collect()
}
fn ids(o: &Obj<'_>, collection: &str, id: &str) -> PyResult<HashSet<String>> {
    items(o, collection)?.iter().map(|v| attr(v, id)).collect()
}
fn strings(o: &Obj<'_>, k: &str) -> PyResult<HashSet<String>> {
    o.getattr(k)?
        .extract::<Vec<String>>()
        .map(|v| v.into_iter().collect())
}
#[pyfunction]
fn legacy_shape<'p>(obj: &Obj<'p>, serialize: &Obj<'p>) -> PyResult<Obj<'p>> {
    let v = serialize.call1((obj,))?;
    for (key, default) in [
        ("narrator", None),
        ("audio_mode", Some("dialogue")),
        ("narration", Some("")),
        ("creative_context", None),
        ("creative_direction", None),
        ("intent", None),
    ] {
        if let Some(field) = v.cast::<PyDict>()?.get_item(key)? {
            if match default {
                Some(s) => field.eq(s)?,
                None => field.is_none(),
            } {
                v.del_item(key)?;
            }
        }
    }
    Ok(v)
}
#[pyfunction]
fn role_count<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    check(
        obj.getattr("character_roles")?.len()? as i64 == number(obj, "recommended_cast_count")?,
        "direction character roles must match its recommended cast",
    )?;
    check(
        strings(obj, "product_fact_ids")?.len() == obj.getattr("product_fact_ids")?.len()?,
        "direction product fact IDs must be unique",
    )?;
    Ok(obj.clone())
}
#[pyfunction]
fn distinct_directions<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let ds = items(obj, "directions")?;
    let keys = ids(obj, "directions", "direction_id")?;
    check(
        keys.len() == ds.len() && keys.contains(&attr(obj, "recommended_direction_id")?),
        "directions require unique IDs and a valid recommendation",
    )?;
    let mut approaches = HashSet::<String>::new();
    for d in ds {
        check(
            approaches.insert(
                d.getattr("narrative_approach")?
                    .call_method0("casefold")?
                    .extract()?,
            ),
            "directions must offer distinct narrative approaches",
        )?;
    }
    Ok(obj.clone())
}
#[pyfunction]
fn source_scope<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let known = ids(obj, "product_facts", "fact_id")?;
    check(
        known.len() == obj.getattr("product_facts")?.len()?,
        "product fact IDs must be unique",
    )?;
    check(
        attr(obj, "observation_kind")? != "external_observation"
            || attr(obj, "observation_source")?.starts_with("https://"),
        "external observation requires its source URL",
    )?;
    let answers = obj.getattr("intake_13q")?.cast_into::<PyDict>()?;
    check(answers.len() <= 13, "13Q input is too large")?;
    for (_, v) in answers {
        check(v.len()? <= 4000, "13Q input is too large")?;
    }
    let dir = obj.getattr("creative_direction")?;
    if !dir.is_none() {
        check(
            !obj.getattr("creative_context")?.is_none(),
            "creative direction requires customer context",
        )?;
        check(
            strings(&dir, "product_fact_ids")?.is_subset(&known),
            "direction cites an unknown product fact",
        )?;
    }
    Ok(obj.clone())
}
#[pyfunction]
fn unique_people<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    check(
        ids(obj, "cast", "character_id")?.len() == obj.getattr("cast")?.len()?,
        "character IDs must be unique",
    )?;
    Ok(obj.clone())
}
#[pyfunction]
fn speakable<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let dur = obj.getattr("end_ms")?.sub(obj.getattr("start_ms")?)?;
    check(
        dur.ge(300)? && dur.mul(8)?.ge(obj.getattr("text")?.len()? * 1000)?,
        "dialogue needs natural speaking time",
    )?;
    Ok(obj.clone())
}
#[pyfunction]
fn timing<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    let mode = attr(obj, "audio_mode")?;
    let has_sentence = obj
        .getattr("narration")?
        .call_method0("strip")?
        .is_truthy()?;
    let lines = items(obj, "dialogue")?;
    check(
        (mode == "dialogue" || lines.is_empty()) && (!has_sentence || mode == "narration"),
        "audio mode conflicts with native dialogue or external narration",
    )?;
    check(
        mode != "narration" || has_sentence,
        "narration audio mode requires its planned sentence",
    )?;
    let cast = strings(obj, "cast_ids")?;
    check(
        !cast.is_empty()
            || (attr(obj, "product_role")? != "none"
                && obj.getattr("product_fact_ids")?.is_truthy()?),
        "product cutaway requires product facts",
    )?;
    check(
        cast.len() == obj.getattr("cast_ids")?.len()?,
        "scene cast must be unique",
    )?;
    let duration = number(obj, "duration_ms")?;
    check(
        obj.getattr("trim_start_ms")?
            .le(number(obj, "source_duration_sec")? * 1000 - duration)?,
        "edit cannot exceed generated source duration",
    )?;
    let mut end = 0;
    for line in lines {
        check(
            cast.contains(&attr(&line, "character_id")?),
            "speaker must belong to the scene cast",
        )?;
        check(
            line.getattr("start_ms")?.ge(end)? && line.getattr("end_ms")?.le(duration)?,
            "dialogue must be ordered, non-overlapping and inside the edit",
        )?;
        end = number(&line, "end_ms")?;
    }
    Ok(obj.clone())
}
fn total(obj: &Obj<'_>, key: &str) -> PyResult<i64> {
    items(obj, "scenes")?.iter().map(|s| number(s, key)).sum()
}
#[pyfunction]
fn source_duration_sec(obj: &Obj<'_>) -> PyResult<i64> {
    total(obj, "source_duration_sec")
}
#[pyfunction]
fn whole_story<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    check(
        total(obj, "duration_ms")? == number(obj, "target_duration_ms")?,
        "scene durations must sum to the exact target",
    )?;
    let scenes = items(obj, "scenes")?;
    let cast = ids(obj, "cast", "character_id")?;
    check(
        ids(obj, "scenes", "scene_id")?.len() == scenes.len(),
        "scene IDs must be unique",
    )?;
    let directed = !obj.getattr("creative_direction")?.is_none();
    let narrator = !obj.getattr("narrator")?.is_none();
    let mut speakers = HashSet::new();
    let mut visible = HashSet::new();
    let mut narration = false;
    for scene in scenes {
        check(
            !directed || !scene.getattr("intent")?.is_none(),
            "a directed story requires observable intent for every scene",
        )?;
        let people = strings(&scene, "cast_ids")?;
        check(
            people.is_subset(&cast),
            "scene contains an unknown character",
        )?;
        speakers.extend(ids(&scene, "dialogue", "character_id")?);
        visible.extend(people);
        if attr(&scene, "audio_mode")? == "narration" {
            check(
                narrator,
                "external narration requires a selected guide narrator",
            )?;
            narration = true;
        }
    }
    check(
        narrator || speakers == cast,
        "every character must contribute dialogue",
    )?;
    check(
        !narrator || visible == cast,
        "every character must contribute visible action",
    )?;
    check(
        !narrator || narration,
        "selected narrator requires a planned narration scene",
    )?;
    check(
        ids(obj, "scenes", "setting")?.len() >= 2,
        "story needs a situation change",
    )?;
    Ok(obj.clone())
}
#[pyfunction]
fn bind_brief<'p>(obj: &Obj<'p>, brief: &Obj<'p>) -> PyResult<Obj<'p>> {
    check(
        obj.getattr("creative_direction")?
            .eq(brief.getattr("creative_direction")?)?,
        "story does not match the selected creative direction",
    )?;
    check(
        obj.getattr("cast")?.len()? as i64 == number(brief, "cast_count")?
            && number(obj, "target_duration_ms")? == number(brief, "target_duration_ms")?
            && obj.getattr("narrator")?.eq(brief.getattr("narrator")?)?,
        "story does not match the approved brief",
    )?;
    let known = ids(brief, "product_facts", "fact_id")?;
    for scene in items(obj, "scenes")? {
        check(
            strings(&scene, "product_fact_ids")?.is_subset(&known),
            "story cites a product fact outside the approved source",
        )?;
    }
    Ok(obj.clone())
}
pub fn install(m: &Bound<'_, PyModule>) -> PyResult<()> {
    imports(m, "typing", &["Annotated", "Literal"])?;
    imports(
        m,
        "pydantic",
        &[
            "BaseModel",
            "ConfigDict",
            "Field",
            "StringConstraints",
            "model_validator",
            "model_serializer",
        ],
    )?;
    let specs = schema(m, include_str!("schema/ensemble_story_v1.json"))?;
    let validators = PyDict::new(m.py());
    let kw = PyDict::new(m.py());
    kw.set_item("mode", "wrap")?;
    let method = instance_method(
        m,
        "StrictValue",
        "preserve_legacy_shape",
        wrap_pyfunction!(legacy_shape, m)?.into_any(),
    )?;
    validators.set_item(
        "preserve_legacy_shape",
        m.call_method("model_serializer", (), Some(&kw))?
            .call1((method,))?,
    )?;
    model_with_validators(m, &specs, "StrictValue", None, &validators)?;
    for (name, rule) in [
        ("ProductFact", None),
        ("GuideNarrator", None),
        ("CreativeContext", None),
        (
            "CreativeDirection",
            Some(("role_count", wrap_pyfunction!(role_count, m)?)),
        ),
        (
            "CreativeDirections",
            Some((
                "distinct_directions",
                wrap_pyfunction!(distinct_directions, m)?,
            )),
        ),
        ("SceneIntent", None),
        (
            "EnsembleBriefV1",
            Some(("source_scope", wrap_pyfunction!(source_scope, m)?)),
        ),
        ("EnsembleCharacter", None),
        (
            "EnsembleCastV1",
            Some(("unique_people", wrap_pyfunction!(unique_people, m)?)),
        ),
        (
            "DialogueTurn",
            Some(("speakable", wrap_pyfunction!(speakable, m)?)),
        ),
        (
            "EnsembleScene",
            Some(("timing", wrap_pyfunction!(timing, m)?)),
        ),
        ("HookVariant", None),
        ("EnsembleNarrativeV1", None),
        (
            "EnsembleStoryV1",
            Some(("whole_story", wrap_pyfunction!(whole_story, m)?)),
        ),
    ] {
        model(m, &specs, name, rule, None)?;
    }
    let name = "EnsembleStoryV1";
    let story = m.getattr(name)?;
    story.setattr(
        "source_duration_sec",
        m.py().import("builtins")?.call_method1(
            "property",
            (instance_method(
                m,
                name,
                "source_duration_sec",
                wrap_pyfunction!(source_duration_sec, m)?.into_any(),
            )?,),
        )?,
    )?;
    story.setattr(
        "bind_brief",
        instance_method(
            m,
            name,
            "bind_brief",
            wrap_pyfunction!(bind_brief, m)?.into_any(),
        )?,
    )?;
    // The original module has no explicit __all__.
    if m.hasattr("__all__")? {
        m.delattr("__all__")?;
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    use pyo3::types::{PyList, PyTuple};
    #[test]
    fn ensemble_cast_dialogue_sources_and_immutable_receipts() {
        Python::attach(|py| -> PyResult<()> {
            let m = py.import("hiob_contracts.ensemble_story_v1")?;
            let fixture = py
                .import("json")?
                .call_method1("loads", (include_str!("../tests/native/ensemble.json"),))?;
            let copy = py.import("copy")?;
            let objects = PyList::empty(py);
            for item in fixture.get_item("objects")?.try_iter()? {
                let item = item?.cast_into::<PyDict>()?;
                let value = if let Some(v) = item.get_item("value")? {
                    v
                } else {
                    let v = copy.call_method1(
                        "deepcopy",
                        (objects.get_item(item.get_item("base")?.unwrap().extract()?)?,),
                    )?;
                    for edit in item.get_item("set")?.unwrap().try_iter()? {
                        let edit = edit?;
                        let path = edit.get_item(0)?.cast_into::<PyList>()?;
                        let mut parent = v.clone();
                        for i in 0..path.len() - 1 {
                            parent = parent.get_item(path.get_item(i)?)?;
                        }
                        parent.set_item(path.get_item(path.len() - 1)?, edit.get_item(1)?)?;
                    }
                    v
                };
                objects.append(value)?;
            }
            let dump_options = PyDict::new(py);
            dump_options.set_item("mode", "json")?;
            for case in fixture.get_item("cases")?.try_iter()? {
                let case = case?.cast_into::<PyDict>()?;
                let lookup = |field: &str| -> PyResult<Obj<'_>> {
                    objects.get_item(case.as_any().get_item(field)?.extract::<usize>()?)
                };
                if let Some(cls) = case.get_item("class")? {
                    let v = m
                        .getattr(cls.extract::<String>()?)?
                        .call_method1("model_validate", (lookup("input")?,));
                    if let Some(errors) = case.get_item("errors")? {
                        let actual = v.unwrap_err().value(py).call_method0("errors")?;
                        assert_eq!(actual.len()?, errors.len()?);
                        for i in 0..errors.len()? {
                            let (want, got) = (errors.get_item(i)?, actual.get_item(i)?);
                            assert!(got.get_item("msg")?.eq(want.get_item("msg")?)?);
                            assert!(got.get_item("loc")?.eq(PyTuple::new(
                                py,
                                want.get_item("loc")?
                                    .try_iter()?
                                    .collect::<PyResult<Vec<_>>>()?
                            )?)?);
                        }
                    } else {
                        let v = v?;
                        assert!(v
                            .call_method("model_dump", (), Some(&dump_options))?
                            .eq(lookup("dump")?)?);
                        if let Some(s) = case.get_item("seconds")? {
                            assert!(v.getattr("source_duration_sec")?.eq(s)?);
                        }
                    }
                } else {
                    let story = m
                        .getattr("EnsembleStoryV1")?
                        .call_method1("model_validate", (lookup("story")?,))?;
                    let brief = m
                        .getattr("EnsembleBriefV1")?
                        .call_method1("model_validate", (lookup("brief")?,))?;
                    let bound = story.call_method1("bind_brief", (brief,));
                    if let Some(error) = case.get_item("error")? {
                        assert!(bound.unwrap_err().value(py).str()?.as_any().eq(error)?);
                    } else {
                        assert!(bound?.is(&story));
                    }
                }
            }
            Ok(())
        })
        .unwrap()
    }
}
