use pyo3::{
    exceptions::PyValueError,
    prelude::*,
    types::{PyBool, PyDict, PyInt, PyTuple},
};
type Obj<'p> = Bound<'p, PyAny>;

fn check(ok: bool, message: &str) -> PyResult<()> {
    if ok {
        Ok(())
    } else {
        Err(PyValueError::new_err(message.to_owned()))
    }
}
fn count(v: Option<&Obj<'_>>, label: &str) -> PyResult<i32> {
    if let Some(v) = v {
        if v.is_instance_of::<PyInt>() && !v.is_instance_of::<PyBool>() && v.ge(1)? && v.le(16)? {
            return v.extract();
        }
    }
    Err(PyValueError::new_err(format!(
        "{label} must be an integer from 1 to 16"
    )))
}
fn counts(py: Python<'_>, lanes: [i32; 5], full: bool) -> PyResult<Bound<'_, PyDict>> {
    let out = PyDict::new(py);
    for (k, n) in ["script", "image", "video", "voice", "render"]
        .iter()
        .zip(lanes)
    {
        out.set_item(k, n)?;
    }
    if full {
        for k in ["retries", "fallbacks", "character_lock"] {
            out.set_item(k, 0)?;
        }
    }
    Ok(out)
}
#[pyfunction(signature=(purpose,*,regen_image_count=None,storyboard_scene_count=None))]
fn factory_paid_call_cardinality_v2<'p>(
    purpose: &Obj<'p>,
    regen_image_count: Option<&Obj<'p>>,
    storyboard_scene_count: Option<&Obj<'p>>,
) -> PyResult<Bound<'p, PyDict>> {
    let lanes = if purpose.eq("storyboard_draft")? {
        check(
            storyboard_scene_count.is_none(),
            "storyboard_draft cannot carry storyboard_scene_count",
        )?;
        [1, 16, 0, 16, 0]
    } else if purpose.eq("storyboard_regen")? {
        check(
            storyboard_scene_count.is_none(),
            "storyboard_regen cannot carry storyboard_scene_count",
        )?;
        [0, count(regen_image_count, "regen_image_count")?, 0, 0, 0]
    } else if purpose.eq("final_production")? {
        [
            0,
            0,
            count(storyboard_scene_count, "storyboard_scene_count")?,
            0,
            1,
        ]
    } else {
        return Err(PyValueError::new_err("unsupported paid budget purpose"));
    };
    counts(purpose.py(), lanes, true)
}
#[pyfunction(signature=(*,purpose,plan_digest,storyboard_draft_digest,storyboard_approval_receipt_digest,storyboard_scene_count,image_source_beat_indices))]
fn _expected_paid_phase_calls_v2<'p>(
    purpose: &Obj<'p>,
    plan_digest: &Obj<'p>,
    storyboard_draft_digest: &Obj<'p>,
    storyboard_approval_receipt_digest: &Obj<'p>,
    storyboard_scene_count: &Obj<'p>,
    image_source_beat_indices: &Obj<'p>,
) -> PyResult<Bound<'p, PyDict>> {
    let py = purpose.py();
    let idx = image_source_beat_indices;
    if purpose.eq("storyboard_draft")? {
        check(plan_digest.is_none()&&idx.eq(PyTuple::new(py,0..16)?)?&&storyboard_draft_digest.is_none()&&storyboard_approval_receipt_digest.is_none()&&storyboard_scene_count.is_none(),"storyboard_draft must be pre-plan, cover 0..15, and have no draft/approval/storyboard_scene_count refs")?;
        return factory_paid_call_cardinality_v2(purpose, None, None);
    }
    if purpose.eq("storyboard_regen")? {
        let b = py.import("builtins")?;
        check(!plan_digest.is_none()&&idx.is_truthy()?&&idx.len()?==b.call_method1("set",(idx,))?.len()?&&idx.eq(b.call_method1("tuple",(b.call_method1("sorted",(idx,))?,))?)?&&!storyboard_draft_digest.is_none()&&storyboard_approval_receipt_digest.is_none()&&storyboard_scene_count.is_none(),"storyboard_regen requires a plan, sorted unique source beats, one draft ref, and no approval/storyboard_scene_count ref")?;
        return factory_paid_call_cardinality_v2(
            purpose,
            Some(PyInt::new(py, idx.len()?).as_any()),
            None,
        );
    }
    check(!plan_digest.is_none()&&!idx.is_truthy()?&&!storyboard_draft_digest.is_none()&&!storyboard_approval_receipt_digest.is_none()&&!storyboard_scene_count.is_none(),"final_production requires a plan, current draft and approval refs, one storyboard_scene_count, and no image generation scope")?;
    factory_paid_call_cardinality_v2(purpose, None, Some(storyboard_scene_count))
}
#[pyfunction(signature=(*,purpose,storyboard_scene_count))]
fn _v3_attempt_limits<'p>(
    purpose: &Obj<'p>,
    storyboard_scene_count: &Obj<'p>,
) -> PyResult<Bound<'p, PyDict>> {
    if purpose.eq("storyboard_draft")? {
        return counts(purpose.py(), [1, 16, 0, 16, 0], false);
    }
    if purpose.eq("storyboard_regen")? {
        return counts(purpose.py(), [0, 16, 0, 0, 0], false);
    }
    check(
        !storyboard_scene_count.is_none(),
        "final_production requires storyboard_scene_count",
    )?;
    let d = counts(purpose.py(), [0, 0, 0, 0, 1], false)?;
    d.set_item("video", storyboard_scene_count)?;
    Ok(d)
}
pub(super) fn dumped<'p>(object: &Obj<'p>) -> PyResult<Obj<'p>> {
    let kw = PyDict::new(object.py());
    kw.set_item("mode", "python")?;
    object.call_method("model_dump", (), Some(&kw))
}
#[pyfunction(signature=(*,purpose,storyboard_scene_count,storyboard_execution_manifest_digest,provider_attempts,stage,allowed_stages))]
fn _validate_v3_progress_scope(
    purpose: &Obj<'_>,
    storyboard_scene_count: &Obj<'_>,
    storyboard_execution_manifest_digest: &Obj<'_>,
    provider_attempts: &Obj<'_>,
    stage: &Obj<'_>,
    allowed_stages: &Obj<'_>,
) -> PyResult<()> {
    if purpose.eq("final_production")? {
        check(
            !storyboard_scene_count.is_none() && !storyboard_execution_manifest_digest.is_none(),
            "final_production progress requires scene count and execution manifest",
        )?;
    } else {
        check(
            storyboard_scene_count.is_none() && storyboard_execution_manifest_digest.is_none(),
            "storyboard progress cannot carry scene count or execution manifest",
        )?;
    }
    check(
        allowed_stages.get_item(purpose)?.contains(stage)?,
        "progress stage does not match paid purpose",
    )?;
    let limits = _v3_attempt_limits(purpose, storyboard_scene_count)?;
    let observed = dumped(provider_attempts)?;
    for (track, limit) in limits {
        check(
            !observed.get_item(track)?.gt(limit)?,
            "provider attempts exceed the paid purpose mask",
        )?;
    }
    Ok(())
}
#[pyfunction(signature=(*,workspace_id,run_id,factory_revision,idempotency_key,all_beat_count,purpose,storyboard_scene_count,paid_budget_authority_digest,provider_attempts,authority))]
#[allow(clippy::too_many_arguments)]
fn _v3_factory_receipt_structurally_binds(
    workspace_id: &Obj<'_>,
    run_id: &Obj<'_>,
    factory_revision: &Obj<'_>,
    idempotency_key: &Obj<'_>,
    all_beat_count: &Obj<'_>,
    purpose: &Obj<'_>,
    storyboard_scene_count: &Obj<'_>,
    paid_budget_authority_digest: &Obj<'_>,
    provider_attempts: &Obj<'_>,
    authority: &Obj<'_>,
) -> PyResult<bool> {
    let observed = dumped(provider_attempts)?;
    let paid = dumped(&authority.getattr("paid_calls")?)?;
    for (k, v) in [
        ("workspace_id", workspace_id),
        ("run_id", run_id),
        ("factory_revision", factory_revision),
        ("idempotency_key", idempotency_key),
        ("all_beat_count", all_beat_count),
        ("purpose", purpose),
        ("storyboard_scene_count", storyboard_scene_count),
        ("authority_digest", paid_budget_authority_digest),
    ] {
        if !v.eq(authority.getattr(k)?)? {
            return Ok(false);
        }
    }
    for k in observed.try_iter()? {
        let k = k?;
        if !observed.get_item(&k)?.le(paid.get_item(k)?)? {
            return Ok(false);
        }
    }
    Ok(true)
}
pub(super) fn install(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(factory_paid_call_cardinality_v2, m)?)?;
    m.add_function(wrap_pyfunction!(_expected_paid_phase_calls_v2, m)?)?;
    m.add_function(wrap_pyfunction!(_v3_attempt_limits, m)?)?;
    m.add_function(wrap_pyfunction!(_validate_v3_progress_scope, m)?)?;
    m.add_function(wrap_pyfunction!(_v3_factory_receipt_structurally_binds, m)?)?;
    Ok(())
}
