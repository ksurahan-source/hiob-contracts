use crate::classes::{frozen_classes, instance_method};
use pyo3::{
    prelude::*,
    types::{PyDict, PyInt, PyList, PyString, PyTuple},
};
type Obj<'p> = Bound<'p, PyAny>;
#[pyfunction]
fn _as_list<'p>(value: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = value.py();
    if value.is_none() {
        return Ok(PyList::empty(py).into_any());
    }
    if value.is_instance_of::<PyList>() {
        return Ok(value.clone());
    }
    if value.is_instance_of::<PyTuple>() {
        return py.get_type::<PyList>().call1((value,));
    }
    Ok(PyList::new(py, [value])?.into_any())
}
#[pyfunction]
fn _as_dict<'p>(value: &Obj<'p>) -> Obj<'p> {
    if value.is_instance_of::<PyDict>() {
        value.clone()
    } else {
        PyDict::new(value.py()).into_any()
    }
}
fn mapping<'p>(raw: &Obj<'p>) -> PyResult<Obj<'p>> {
    Ok(if raw.is_truthy()? {
        raw.clone()
    } else {
        PyDict::new(raw.py()).into_any()
    })
}
fn get<'p>(d: &Obj<'p>, f: &str) -> PyResult<Obj<'p>> {
    d.call_method1("get", (f,))
}
fn text<'p>(v: &Obj<'p>, fallback: &str) -> PyResult<Obj<'p>> {
    Ok(if v.is_truthy()? {
        v.str()?.into_any()
    } else {
        PyString::new(v.py(), fallback).into_any()
    })
}
fn number<'p>(v: &Obj<'p>) -> PyResult<Obj<'p>> {
    if v.is_truthy()? {
        v.py().get_type::<PyInt>().call1((v,))
    } else {
        Ok(0i32.into_pyobject(v.py())?.into_any())
    }
}
fn sequence(v: &Obj<'_>) -> bool {
    v.is_instance_of::<PyList>() || v.is_instance_of::<PyTuple>()
}
fn seq<'p>(v: &Obj<'p>) -> PyResult<Obj<'p>> {
    if sequence(v) {
        v.py().get_type::<PyTuple>().call1((v,))
    } else {
        Ok(PyTuple::empty(v.py()).into_any())
    }
}
fn fallback<'p>(d: &Obj<'p>, first: &str, second: &str) -> PyResult<Obj<'p>> {
    let v = get(d, first)?;
    if v.is_truthy()? {
        Ok(v)
    } else {
        get(d, second)
    }
}
#[pyfunction]
fn as_dict<'p>(obj: &Obj<'p>) -> PyResult<Obj<'p>> {
    obj.py()
        .import("dataclasses")?
        .call_method1("asdict", (obj,))
}
#[pyfunction]
fn athena_validate(obj: &Obj<'_>) -> PyResult<Vec<String>> {
    let plan = obj.getattr("beat_plan")?;
    if !plan.is_instance_of::<PyDict>() {
        return Ok(vec!["AthenaPlanInput.beat_plan must be a dict".into()]);
    }
    let beats = get(&plan, "beats")?;
    Ok(if beats.is_none() && !plan.is_truthy()? {
        vec!["AthenaPlanInput.beat_plan 필수 (beats 또는 비어있지 않은 plan)".into()]
    } else if !beats.is_none() && !sequence(&beats) {
        vec!["AthenaPlanInput.beat_plan.beats must be a list".into()]
    } else {
        Vec::new()
    })
}
#[pyfunction]
fn orpheus_validate(obj: &Obj<'_>) -> PyResult<Vec<String>> {
    let mut errs = vec![];
    let target = obj.getattr("target_ms")?;
    let music = obj.getattr("music_vibe")?.is_truthy()?
        || target.gt(0)?
        || obj.getattr("music_pool")?.is_truthy()?;
    let voice = obj.getattr("voice_persona")?.is_truthy()?
        || obj.getattr("voice_concept")?.is_truthy()?
        || obj.getattr("source_text")?.is_truthy()?;
    if !music && !voice {
        errs.push("OrpheusPlanInput: music (vibe/target_ms/pool) 또는 voice (persona/concept/text) 중 최소 1개 필요".into());
    }
    if target.lt(0)? {
        errs.push("OrpheusPlanInput.target_ms must be >= 0".into());
    }
    if obj.getattr("music_bpm")?.lt(0)? {
        errs.push("OrpheusPlanInput.music_bpm must be >= 0".into());
    }
    Ok(errs)
}
#[pyfunction]
fn apollo_validate(obj: &Obj<'_>) -> PyResult<Vec<String>> {
    let cues = obj.getattr("cues")?;
    if !sequence(&cues) {
        return Ok(vec!["ApolloPlanInput.cues must be a list/tuple".into()]);
    }
    let mut errs = Vec::new();
    for (i, c) in cues.try_iter()?.enumerate() {
        let c = c?;
        if !c.is_instance_of::<PyDict>() {
            errs.push(format!("ApolloPlanInput.cues[{i}] must be a dict"));
        } else if get(&c, "beat_index")?.is_none()
            && !get(&c, "text")?.is_truthy()?
            && !get(&c, "cue")?.is_truthy()?
        {
            errs.push(format!(
                "ApolloPlanInput.cues[{i}]: beat_index/text/cue 중 하나 필요"
            ));
        }
    }
    Ok(errs)
}
#[pyfunction]
fn draft_validate(obj: &Obj<'_>) -> PyResult<Vec<String>> {
    let mut errs = Vec::new();
    if !obj.getattr("run_id")?.is_truthy()? {
        errs.push("AtroposDraftInput.run_id 필수".into());
    }
    if !obj.getattr("media")?.is_truthy()? && !obj.getattr("audio")?.is_truthy()? {
        errs.push("AtroposDraftInput: media 또는 audio 중 최소 1개 필요".into());
    }
    Ok(errs)
}
#[pyfunction]
fn apply_validate(obj: &Obj<'_>) -> PyResult<Vec<String>> {
    let mut errs = Vec::new();
    if !obj.getattr("run_id")?.is_truthy()? {
        errs.push("AtroposApplyInput.run_id 필수".into());
    }
    if !obj.getattr("accepted_proposals")?.is_truthy()?
        && !obj.getattr("approval_receipt_ref")?.is_truthy()?
    {
        errs.push("AtroposApplyInput: accepted_proposals 또는 approval_receipt_ref 필요".into());
    }
    Ok(errs)
}
#[pyfunction]
fn render_validate(obj: &Obj<'_>) -> PyResult<Vec<String>> {
    let mut errs = Vec::new();
    let py = obj.py();
    let snap = obj.getattr("snapshot")?;
    let run = obj.getattr("run_id")?;
    let snap_run = if snap.is_instance_of::<PyDict>() {
        text(&get(&snap, "run_id")?, "")?
    } else {
        PyString::new(py, "").into_any()
    };
    if !run.is_truthy()? && !snap_run.is_truthy()? {
        errs.push("HephaestusRenderInput.run_id 필수 (top-level 또는 snapshot.run_id)".into());
    } else if run.is_truthy()? && snap_run.is_truthy()? && run.ne(&snap_run)? {
        errs.push("HephaestusRenderInput.snapshot.run_id must match run_id".into());
    }
    if !snap.is_instance_of::<PyDict>() || !snap.is_truthy()? {
        errs.push("HephaestusRenderInput.snapshot 필수 (CompositionSnapshot-like)".into());
    }
    if obj.getattr("mode")?.eq("final")? {
        let r = obj.getattr("approval_receipt_ref")?;
        if !r.is_instance_of::<PyString>() || !r.call_method0("strip")?.is_truthy()? {
            errs.push(
                "HephaestusRenderInput: mode=final 이면 approval_receipt_ref(G3) 필수".into(),
            );
        }
    }
    Ok(errs)
}
#[pyfunction]
fn event_validate(obj: &Obj<'_>) -> PyResult<Vec<String>> {
    let mut errs = vec![];
    if !obj.getattr("event_name")?.is_truthy()? {
        errs.push("CAPIEvent.event_name 필수".into());
    }
    if !obj.getattr("event_id")?.is_truthy()? {
        errs.push("CAPIEvent.event_id 필수 (dedup key)".into());
    }
    if !obj.getattr("user_data")?.is_instance_of::<PyDict>() {
        errs.push("CAPIEvent.user_data must be a dict".into());
    }
    Ok(errs)
}
#[pyfunction]
fn payload_validate(obj: &Obj<'_>) -> PyResult<Vec<String>> {
    let mut errs = vec![];
    for f in ["install_id", "event_name", "event_id"] {
        if !obj.getattr(f)?.is_truthy()? {
            errs.push(format!("CAPIPayload.{f} 필수"));
        }
    }
    if !obj.getattr("pipa_consent")?.is_truthy()? {
        errs.push("CAPIPayload.pipa_consent must be True for dispatch".into());
    }
    Ok(errs)
}
#[pyfunction]
fn review_validate(obj: &Obj<'_>) -> PyResult<Vec<String>> {
    let mut errors = Vec::new();
    let status = obj.getattr("render_status")?;
    if !obj.getattr("run_id")?.is_truthy()? {
        errors.push("ArtemisReviewInput.run_id 필수".into());
    }
    if !PyTuple::new(obj.py(), ["pending", "rendering", "completed", "failed"])?
        .contains(&status)?
    {
        errors.push(format!("ArtemisReviewInput.render_status 미지원: {status}"));
    }
    if (status.eq("rendering")? || status.eq("completed")?)
        && !obj.getattr("gate_passed")?.is_truthy()?
    {
        errors.push("ArtemisReviewInput: render_status in progress but gate_passed=False".into());
    }
    if status.eq("completed")? && !obj.getattr("output_url")?.is_truthy()? {
        errors.push("ArtemisReviewInput: render_status=completed but no output_url".into());
    }
    Ok(errors)
}

#[pyfunction]
fn athena_from<'p>(cls: &Obj<'p>, d: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = cls.py();
    let d = mapping(d)?;
    let kw = PyDict::new(py);
    kw.set_item("beat_plan", {
        let v = get(&d, "beat_plan")?;
        if v.is_instance_of::<PyList>() {
            let p = PyDict::new(py);
            p.set_item("beats", v)?;
            p.into_any()
        } else {
            _as_dict(&v)
        }
    })?;
    kw.set_item("context", _as_dict(&get(&d, "context")?))?;
    kw.set_item("beat_personas", {
        let v = get(&d, "beat_personas")?;
        if v.is_instance_of::<PyDict>() {
            v
        } else {
            py.None().into_bound(py)
        }
    })?;
    kw.set_item("element_locks", _as_dict(&get(&d, "element_locks")?))?;
    cls.call((), Some(&kw))
}

#[pyfunction]
fn orpheus_from<'p>(cls: &Obj<'p>, d: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = cls.py();
    let d = mapping(d)?;
    let kw = PyDict::new(py);
    kw.set_item("music_vibe", text(&get(&d, "music_vibe")?, "")?)?;
    kw.set_item("target_ms", number(&get(&d, "target_ms")?)?)?;
    kw.set_item("voice_persona", text(&get(&d, "voice_persona")?, "")?)?;
    kw.set_item("voice_concept", text(&get(&d, "voice_concept")?, "")?)?;
    kw.set_item("source_text", text(&get(&d, "source_text")?, "")?)?;
    kw.set_item("beat_index", {
        let v = get(&d, "beat_index")?;
        if v.is_none() {
            v
        } else {
            py.get_type::<PyInt>().call1((v,))?
        }
    })?;
    kw.set_item("music_bpm", number(&get(&d, "music_bpm")?)?)?;
    kw.set_item("music_pool", seq(&get(&d, "music_pool")?)?)?;
    cls.call((), Some(&kw))
}

#[pyfunction]
fn apollo_from<'p>(cls: &Obj<'p>, d: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = cls.py();
    let d = mapping(d)?;
    let kw = PyDict::new(py);
    kw.set_item("cues", seq(&get(&d, "cues")?)?)?;
    kw.set_item("asset_pool", seq(&get(&d, "asset_pool")?)?)?;
    kw.set_item("shot_list_digest", text(&get(&d, "shot_list_digest")?, "")?)?;
    cls.call((), Some(&kw))
}

#[pyfunction]
fn draft_from<'p>(cls: &Obj<'p>, d: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = cls.py();
    let d = mapping(d)?;
    let kw = PyDict::new(py);
    kw.set_item("run_id", text(&get(&d, "run_id")?, "")?)?;
    kw.set_item(
        "media",
        py.get_type::<PyTuple>()
            .call1((_as_list(&get(&d, "media")?)?,))?,
    )?;
    kw.set_item(
        "audio",
        py.get_type::<PyTuple>()
            .call1((_as_list(&get(&d, "audio")?)?,))?,
    )?;
    cls.call((), Some(&kw))
}

#[pyfunction]
fn review_from<'p>(cls: &Obj<'p>, d: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = cls.py();
    let d = mapping(d)?;
    let kw = PyDict::new(py);
    kw.set_item("run_id", text(&get(&d, "run_id")?, "")?)?;
    kw.set_item("selection", _as_dict(&get(&d, "selection")?))?;
    kw.set_item(
        "render_status",
        text(&get(&d, "render_status")?, "pending")?,
    )?;
    kw.set_item("output_url", get(&d, "output_url")?)?;
    kw.set_item("preview_artifact_id", get(&d, "preview_artifact_id")?)?;
    kw.set_item("final_artifact_id", get(&d, "final_artifact_id")?)?;
    kw.set_item("share_token", get(&d, "share_token")?)?;
    kw.set_item(
        "gate_passed",
        d.call_method1("get", ("gate_passed", false))?.is_truthy()?,
    )?;
    kw.set_item("rendered_at", get(&d, "rendered_at")?)?;
    kw.set_item("beat_count", number(&get(&d, "beat_count")?)?)?;
    kw.set_item("expected_media", _as_dict(&get(&d, "expected_media")?))?;
    kw.set_item("defect_signals", {
        let v = get(&d, "defect_signals")?;
        if v.is_truthy()? {
            py.get_type::<PyList>().call1((v,))?
        } else {
            PyList::empty(py).into_any()
        }
    })?;
    kw.set_item("prior_revisions", number(&get(&d, "prior_revisions")?)?)?;
    kw.set_item("approval_digest", get(&d, "approval_digest")?)?;
    cls.call((), Some(&kw))
}

#[pyfunction]
fn apply_from<'p>(cls: &Obj<'p>, d: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = cls.py();
    let d = mapping(d)?;
    let kw = PyDict::new(py);
    kw.set_item("run_id", text(&get(&d, "run_id")?, "")?)?;
    kw.set_item("accepted_proposals", {
        let v = fallback(&d, "accepted_proposals", "proposals")?;
        if v.is_truthy()? {
            py.get_type::<PyTuple>().call1((_as_list(&v)?,))?
        } else {
            PyTuple::empty(py).into_any()
        }
    })?;
    kw.set_item("approval_receipt_ref", get(&d, "approval_receipt_ref")?)?;
    cls.call((), Some(&kw))
}

#[pyfunction]
fn render_from<'p>(cls: &Obj<'p>, d: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = cls.py();
    let d = mapping(d)?;
    let kw = PyDict::new(py);
    let mut snap = get(&d, "snapshot")?;
    if !snap.is_instance_of::<PyDict>() {
        let flat = PyDict::new(py);
        if d.contains("selection")? || d.contains("render_status")? || d.contains("gate_passed")? {
            for f in [
                "run_id",
                "selection",
                "render_status",
                "output_url",
                "gate_passed",
                "preview_artifact_id",
                "final_artifact_id",
            ] {
                if d.contains(f)? {
                    flat.set_item(f, d.get_item(f)?)?;
                }
            }
        }
        snap = flat.into_any();
    }
    kw.set_item("run_id", {
        let id = get(&d, "run_id")?;
        if id.is_truthy()? {
            id.str()?.into_any()
        } else {
            text(&get(&snap, "run_id")?, "")?
        }
    })?;
    kw.set_item("snapshot", snap)?;
    kw.set_item("approval_receipt_ref", get(&d, "approval_receipt_ref")?)?;
    kw.set_item("render_job_id", text(&get(&d, "render_job_id")?, "")?)?;
    kw.set_item("mode", text(&get(&d, "mode")?, "final")?)?;
    cls.call((), Some(&kw))
}

#[pyfunction]
fn event_from<'p>(cls: &Obj<'p>, d: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = cls.py();
    let d = mapping(d)?;
    let kw = PyDict::new(py);
    kw.set_item("event_name", text(&get(&d, "event_name")?, "")?)?;
    kw.set_item(
        "event_id",
        text(&fallback(&d, "event_id", "order_id")?, "")?,
    )?;
    kw.set_item("event_time", number(&get(&d, "event_time")?)?)?;
    kw.set_item("user_data", _as_dict(&get(&d, "user_data")?))?;
    kw.set_item("custom_data", _as_dict(&get(&d, "custom_data")?))?;
    kw.set_item("event_source_url", get(&d, "event_source_url")?)?;
    kw.set_item(
        "action_source",
        text(&get(&d, "action_source")?, "website")?,
    )?;
    cls.call((), Some(&kw))
}

#[pyfunction]
fn payload_from<'p>(cls: &Obj<'p>, d: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = cls.py();
    let d = mapping(d)?;
    let kw = PyDict::new(py);
    kw.set_item("install_id", text(&get(&d, "install_id")?, "")?)?;
    kw.set_item("event_name", text(&get(&d, "event_name")?, "")?)?;
    kw.set_item("event_id", text(&get(&d, "event_id")?, "")?)?;
    kw.set_item(
        "matched_session",
        d.call_method1("get", ("matched_session", false))?
            .is_truthy()?,
    )?;
    kw.set_item("event_source_url", get(&d, "event_source_url")?)?;
    kw.set_item("recovered_via", get(&d, "recovered_via")?)?;
    kw.set_item("params_sent", seq(&get(&d, "params_sent")?)?)?;
    kw.set_item(
        "pipa_consent",
        d.call_method1("get", ("pipa_consent", true))?.is_truthy()?,
    )?;
    cls.call((), Some(&kw))
}
pub fn install(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    for (path, names) in [
        ("dataclasses", &["asdict", "dataclass", "field"][..]),
        ("typing", &["Any", "Optional"][..]),
    ] {
        let src = py.import(path)?;
        for &n in names {
            m.add(n, src.getattr(n)?)?;
        }
    }
    frozen_classes(m, include_str!("schema/edge_target_inputs.json"))?;
    m.add_function(wrap_pyfunction!(_as_list, m)?)?;
    m.add_function(wrap_pyfunction!(_as_dict, m)?)?;
    for (class, reader, validator) in [
        (
            "AthenaPlanInput",
            wrap_pyfunction!(athena_from, m)?,
            wrap_pyfunction!(athena_validate, m)?,
        ),
        (
            "OrpheusPlanInput",
            wrap_pyfunction!(orpheus_from, m)?,
            wrap_pyfunction!(orpheus_validate, m)?,
        ),
        (
            "ApolloPlanInput",
            wrap_pyfunction!(apollo_from, m)?,
            wrap_pyfunction!(apollo_validate, m)?,
        ),
        (
            "AtroposDraftInput",
            wrap_pyfunction!(draft_from, m)?,
            wrap_pyfunction!(draft_validate, m)?,
        ),
        (
            "ArtemisReviewInput",
            wrap_pyfunction!(review_from, m)?,
            wrap_pyfunction!(review_validate, m)?,
        ),
        (
            "AtroposApplyInput",
            wrap_pyfunction!(apply_from, m)?,
            wrap_pyfunction!(apply_validate, m)?,
        ),
        (
            "HephaestusRenderInput",
            wrap_pyfunction!(render_from, m)?,
            wrap_pyfunction!(render_validate, m)?,
        ),
        (
            "CAPIEvent",
            wrap_pyfunction!(event_from, m)?,
            wrap_pyfunction!(event_validate, m)?,
        ),
        (
            "CAPIPayload",
            wrap_pyfunction!(payload_from, m)?,
            wrap_pyfunction!(payload_validate, m)?,
        ),
    ] {
        let t = m.getattr(class)?;
        for (name, func) in [
            ("to_dict", wrap_pyfunction!(as_dict, m)?),
            ("validate", validator),
            ("from_dict", reader),
        ] {
            let method = instance_method(m, class, name, func.into_any())?;
            t.setattr(
                name,
                if name == "from_dict" {
                    py.import("builtins")?
                        .call_method1("classmethod", (method,))?
                } else {
                    method
                },
            )?;
        }
    }
    m.setattr(
        "__all__",
        vec![
            "AthenaPlanInput",
            "OrpheusPlanInput",
            "ApolloPlanInput",
            "AtroposDraftInput",
            "ArtemisReviewInput",
            "AtroposApplyInput",
            "HephaestusRenderInput",
            "CAPIEvent",
            "CAPIPayload",
        ],
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn edge_inputs_keep_typed_results_and_reject_incomplete_render_and_sound_requests() {
        Python::attach(|py| -> PyResult<()> {
            let m = py.import("hiob_contracts.edge_target_inputs")?;
            let json = py.import("json")?;
            let cases =
                json.call_method1("loads", (include_str!("../tests/native/edge-inputs.json"),))?;
            for row in cases.try_iter()? {
                let row = row?;
                let class = m.getattr(row.get_item("cls")?.extract::<String>()?)?;
                let raw = row.get_item("raw")?;
                let value = if row.get_item("direct")?.is_truthy()? {
                    class.call((), Some(raw.cast::<PyDict>()?))?
                } else {
                    class.call_method1("from_dict", (raw,))?
                };
                assert!(value
                    .call_method0("validate")?
                    .eq(row.get_item("errors")?)?);
                let dict = value.call_method0("to_dict")?;
                let normalized =
                    json.call_method1("loads", (json.call_method1("dumps", (dict,))?,))?;
                assert!(normalized.eq(row.get_item("result")?)?, "{row}");
            }
            let cls = m.getattr("HephaestusRenderInput")?;
            let kw = PyDict::new(py);
            let snap = PyDict::new(py);
            snap.set_item("run_id", "r")?;
            kw.set_item("snapshot", &snap)?;
            kw.set_item("run_id", "r")?;
            kw.set_item("approval_receipt_ref", "  ")?;
            let invalid = cls.call_method1("from_dict", (&kw,))?;
            assert!(invalid.call_method0("validate")?.contains(
                "HephaestusRenderInput: mode=final 이면 approval_receipt_ref(G3) 필수"
            )?);
            kw.set_item("approval_receipt_ref", "g3-approved")?;
            assert_eq!(
                cls.call_method1("from_dict", (&kw,))?
                    .call_method0("validate")?
                    .len()?,
                0
            );
            snap.set_item("run_id", "other")?;
            assert!(cls
                .call_method1("from_dict", (&kw,))?
                .call_method0("validate")?
                .contains("HephaestusRenderInput.snapshot.run_id must match run_id")?);
            let cue = PyDict::new(py);
            cue.set_item("text", "")?;
            let kw = PyDict::new(py);
            kw.set_item("cues", PyList::new(py, [&cue])?)?;
            for class in [
                m.getattr("ApolloPlanInput")?,
                py.import("hiob_contracts.planet_envelopes")?
                    .getattr("SFXRequest")?,
            ] {
                assert_eq!(
                    class
                        .call_method1("from_dict", (&kw,))?
                        .call_method0("validate")?
                        .len()?,
                    1
                );
            }
            Ok(())
        })
        .unwrap()
    }
}
