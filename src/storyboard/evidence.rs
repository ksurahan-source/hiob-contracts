use pyo3::{
    exceptions::PyTypeError,
    prelude::*,
    types::{PyDict, PyList, PySet, PyTuple},
};
type Obj<'p> = Bound<'p, PyAny>;
const MOD: &str = "hiob_contracts.storyboard_two_stage_v1";
fn check(ok: bool, error: &str) -> PyResult<()> {
    if ok {
        Ok(())
    } else {
        Err(pyo3::exceptions::PyValueError::new_err(error.to_owned()))
    }
}
#[pyfunction]
fn _build_storyboard_scene_v1<'p>(
    cards: &Obj<'p>,
    scene_sequence_index: &Obj<'p>,
) -> PyResult<Obj<'p>> {
    let py = cards.py();
    let m = py.import(MOD)?;
    let anchor = cards.get_item(0)?;
    let body = PyDict::new(py);
    body.set_item(
        "contract_version",
        m.getattr("STORYBOARD_SCENE_VERSION_V1")?,
    )?;
    body.set_item("scene_id", anchor.getattr("scene_id")?)?;
    body.set_item("sequence_index", scene_sequence_index)?;
    let indices = PyList::empty(py);
    let mut duration = pyo3::types::PyInt::new(py, 0).into_any();
    for row in cards.try_iter()? {
        let row = row?;
        indices.append(row.getattr("source_beat_index")?)?;
        duration = duration.add(row.getattr("duration_ms")?)?;
    }
    body.set_item("source_beat_indices", indices)?;
    body.set_item("duration_ms", &duration)?;
    let opts = PyDict::new(py);
    opts.set_item("mode", "json")?;
    body.set_item(
        "anchor_selected_artifact",
        anchor
            .getattr("selected_artifact")?
            .call_method("model_dump", (), Some(&opts))?,
    )?;
    check(
        duration.le(30000)?,
        "each contiguous storyboard scene must be 30 seconds or less",
    )?;
    body.set_item(
        "scene_digest",
        m.call_method1("derive_storyboard_scene_digest_v1", (&body,))?,
    )?;
    m.getattr("StoryboardSceneV1")?
        .call_method1("model_validate", (body,))
}
#[pyfunction]
fn derive_storyboard_scenes_v1<'p>(cards: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = cards.py();
    let ordered = py.import("builtins")?.call_method1("tuple", (cards,))?;
    let mut valid = ordered.len()? == 16;
    if valid {
        for (i, v) in ordered.try_iter()?.enumerate() {
            valid &= v?.getattr("sequence_index")?.eq(i)?;
        }
    }
    check(
        valid,
        "scene projection requires cards in sequence order 0..15",
    )?;
    let mut scenes = Vec::new();
    let mut run = PyList::empty(py);
    let seen = PySet::empty(py)?;
    for card in ordered.try_iter()? {
        let card = card?;
        let id = card.getattr("scene_id")?;
        if !run.is_empty() && !id.eq(run.get_item(0)?.getattr("scene_id")?)? {
            scenes.push(_build_storyboard_scene_v1(
                run.as_any(),
                pyo3::types::PyInt::new(py, scenes.len()).as_any(),
            )?);
            seen.add(run.get_item(0)?.getattr("scene_id")?)?;
            run = PyList::empty(py);
        }
        check(
            !run.is_empty() || !seen.contains(&id)?,
            "each scene_id must form one contiguous card run",
        )?;
        run.append(card)?;
    }
    scenes.push(_build_storyboard_scene_v1(
        run.as_any(),
        pyo3::types::PyInt::new(py, scenes.len()).as_any(),
    )?);
    Ok(PyTuple::new(py, scenes)?.into_any())
}
#[pyfunction(signature=(cards,*,plan_digest))]
fn _assert_card_permutations(cards: &Obj<'_>, plan_digest: &Obj<'_>) -> PyResult<()> {
    let py = cards.py();
    let m = py.import(MOD)?;
    check(cards.len()? == 16, "cards must contain exactly 16 entries")?;
    let indices = PyList::empty(py);
    let mut ordered = true;
    for (i, c) in cards.try_iter()?.enumerate() {
        let c = c?;
        ordered &= c.getattr("sequence_index")?.eq(i)?;
        indices.append(c.getattr("source_beat_index")?)?;
    }
    check(
        ordered,
        "card sequence indices must be exactly 0..15 in array order",
    )?;
    let sorted = py.import("builtins")?.call_method1("sorted", (indices,))?;
    check(
        sorted.eq(PyList::new(py, 0..16)?)?,
        "card source beat indices must be a permutation of 0..15",
    )?;
    let mut duration = pyo3::types::PyInt::new(py, 0).into_any();
    for v in cards.try_iter()? {
        duration = duration.add(v?.getattr("duration_ms")?)?;
    }
    check(
        duration.ge(45000)? && duration.le(55000)?,
        "storyboard duration must be between 45 and 55 seconds",
    )?;
    let ids = PySet::empty(py)?;
    for c in cards.try_iter()? {
        ids.add(c?.getattr("selected_artifact")?.getattr("artifact_id")?)?;
    }
    check(
        ids.len() == 16,
        "selected artifact ids must be unique across cards",
    )?;
    for c in cards.try_iter()? {
        let c = c?;
        let d = m.call_method1(
            "derive_storyboard_beat_identity_digest_v1",
            (
                plan_digest,
                c.getattr("source_beat_index")?,
                c.getattr("voice_text")?,
                c.getattr("caption_text")?,
            ),
        )?;
        check(
            c.getattr("beat_identity_digest")?.eq(d)?,
            "beat_identity_digest does not match immutable source beat",
        )?;
    }
    derive_storyboard_scenes_v1(cards)?;
    Ok(())
}
fn unwrapped<'p>(m: &Bound<'p, PyModule>, name: &str, v: &Obj<'p>) -> PyResult<Option<Obj<'p>>> {
    match m.call_method1(name, (v,)) {
        Ok(v) => Ok(Some(v)),
        Err(e) if e.is_instance_of::<PyTypeError>(m.py()) => Ok(None),
        Err(e) => Err(e),
    }
}
#[pyfunction]
fn _resolve_terminal_paid_budget_resolution_v2<'p>(
    authority: &Obj<'p>,
    operation_proofs: &Obj<'p>,
) -> PyResult<Option<Obj<'p>>> {
    let m = authority.py().import(MOD)?;
    if let Some(v) = unwrapped(
        &m,
        "_unwrap_verified_factory_paid_budget_resolution_v2",
        authority,
    )? {
        return Ok(Some(v));
    }
    if !authority.is_instance(&m.getattr("FactoryPaidBudgetResolutionV2")?)?
        || !operation_proofs.is_truthy()?
    {
        return Ok(None);
    }
    let mut history = Vec::new();
    for proof in operation_proofs.try_iter()? {
        let Some(v) = unwrapped(
            &m,
            "require_verified_factory_paid_operation_historical_evidence_v2",
            &proof?,
        )?
        else {
            return Ok(None);
        };
        history.push(v);
    }
    for item in history {
        if !item.getattr("resolution")?.eq(authority)? {
            return Ok(None);
        }
    }
    Ok(Some(authority.clone()))
}
#[pyfunction]
fn _scene_receipt_binds_operation_proof_v2(receipt: &Obj<'_>, proof: &Obj<'_>) -> PyResult<bool> {
    if receipt
        .call_method1("binds_verified_request", (proof,))?
        .is_truthy()?
    {
        return Ok(true);
    }
    let m = receipt.py().import(MOD)?;
    let Some(e) = unwrapped(
        &m,
        "require_verified_factory_paid_operation_historical_evidence_v2",
        proof,
    )?
    else {
        return Ok(false);
    };
    _historical_evidence_binds_scene_receipt_v2(&e, receipt)
}
#[pyfunction]
fn _image_receipt_binds_operation_proof_v2(receipt: &Obj<'_>, proof: &Obj<'_>) -> PyResult<bool> {
    let m = receipt.py().import(MOD)?;
    if let Some(r) = unwrapped(
        &m,
        "require_verified_storyboard_image_provider_request_v1",
        proof,
    )? {
        if !r.is_none() {
            return receipt.getattr("request")?.eq(r);
        }
    }
    let Some(e) = unwrapped(
        &m,
        "require_verified_factory_paid_operation_historical_evidence_v2",
        proof,
    )?
    else {
        return Ok(false);
    };
    _historical_evidence_binds_image_receipt_v2(&e, receipt)
}

#[pyfunction]
fn _historical_evidence_binds_image_receipt_v2(
    evidence: &Obj<'_>,
    receipt: &Obj<'_>,
) -> PyResult<bool> {
    let m = evidence.py().import(MOD)?;
    let request = receipt.getattr("request")?;
    let authority = evidence
        .getattr("resolution")?
        .getattr("paid_budget_authority")?;
    let profile = evidence.getattr("resolution")?.getattr("cost_profile")?;
    let output_digest = m.call_method1(
        "derive_factory_paid_operation_claim_output_digest_v2",
        (receipt,),
    )?;
    Ok(evidence.getattr("operation")?.eq(&"image")?
        && evidence
            .getattr("source_index")?
            .eq(&request.getattr("source_beat_index")?)?
        && evidence
            .getattr("workspace_id")?
            .eq(&request.getattr("workspace_id")?)?
        && evidence
            .getattr("run_id")?
            .eq(&request.getattr("run_id")?)?
        && evidence
            .getattr("factory_revision")?
            .eq(&request.getattr("factory_revision")?)?
        && evidence
            .getattr("purpose")?
            .eq(&request.getattr("purpose")?)?
        && evidence
            .getattr("paid_budget_authority_digest")?
            .eq(&request.getattr("paid_budget_authority_digest")?)?
        && request
            .getattr("paid_budget_authority_digest")?
            .eq(&authority.getattr("authority_digest")?)?
        && evidence
            .getattr("cost_profile_digest")?
            .eq(&request.getattr("cost_profile_digest")?)?
        && request
            .getattr("cost_profile_digest")?
            .eq(&profile.getattr("profile_digest")?)?
        && evidence
            .getattr("pricing_policy_revision")?
            .eq(&request.getattr("pricing_policy_revision")?)?
        && request
            .getattr("pricing_policy_revision")?
            .eq(&profile.getattr("pricing_policy_revision")?)?
        && evidence
            .getattr("provider")?
            .eq(&request.getattr("provider")?)?
        && request
            .getattr("provider")?
            .eq(&receipt.getattr("provider")?)?
        && evidence.getattr("model")?.eq(&request.getattr("model")?)?
        && request.getattr("model")?.eq(&receipt.getattr("model")?)?
        && evidence
            .getattr("operation_key")?
            .eq(&request.getattr("operation_key")?)?
        && request
            .getattr("operation_key")?
            .eq(&receipt.getattr("operation_key")?)?
        && evidence
            .getattr("execution_request_digest")?
            .eq(&request.getattr("execution_request_digest")?)?
        && evidence
            .getattr("provider_operation_id")?
            .eq(&receipt.getattr("provider_task_id")?)?
        && evidence
            .getattr("provider_result_output_digest")?
            .eq(&output_digest)?
        && evidence
            .getattr("completed_claim_output_digest")?
            .eq(&output_digest)?)
}

#[pyfunction]
fn _historical_evidence_binds_scene_receipt_v2(
    evidence: &Obj<'_>,
    receipt: &Obj<'_>,
) -> PyResult<bool> {
    let m = evidence.py().import(MOD)?;
    let request = receipt.getattr("request")?;
    let authority = evidence
        .getattr("resolution")?
        .getattr("paid_budget_authority")?;
    let profile = evidence.getattr("resolution")?.getattr("cost_profile")?;
    let output_digest = m.call_method1(
        "derive_factory_paid_operation_claim_output_digest_v2",
        (receipt,),
    )?;
    Ok(evidence.getattr("operation")?.eq(&"video")?
        && evidence
            .getattr("source_index")?
            .eq(&request.getattr("scene_sequence_index")?)?
        && evidence
            .getattr("workspace_id")?
            .eq(&request.getattr("workspace_id")?)?
        && evidence
            .getattr("run_id")?
            .eq(&request.getattr("run_id")?)?
        && evidence
            .getattr("factory_revision")?
            .eq(&request.getattr("factory_revision")?)?
        && evidence.getattr("purpose")?.eq(&"final_production")?
        && evidence
            .getattr("paid_budget_authority_digest")?
            .eq(&request.getattr("final_production_authority_digest")?)?
        && request
            .getattr("final_production_authority_digest")?
            .eq(&authority.getattr("authority_digest")?)?
        && evidence
            .getattr("cost_profile_digest")?
            .eq(&request.getattr("cost_profile_digest")?)?
        && request
            .getattr("cost_profile_digest")?
            .eq(&profile.getattr("profile_digest")?)?
        && evidence
            .getattr("pricing_policy_revision")?
            .eq(&request.getattr("pricing_policy_revision")?)?
        && request
            .getattr("pricing_policy_revision")?
            .eq(&profile.getattr("pricing_policy_revision")?)?
        && evidence
            .getattr("provider")?
            .eq(&request.getattr("provider")?)?
        && evidence.getattr("model")?.eq(&request.getattr("model")?)?
        && evidence.getattr("operation_key")?.eq(&m.call_method1(
            "derive_storyboard_scene_video_operation_key_v1",
            (&request,),
        )?)?
        && evidence
            .getattr("execution_request_digest")?
            .eq(&request.getattr("execution_request_digest")?)?
        && evidence
            .getattr("provider_operation_id")?
            .eq(&receipt.getattr("provider_job_id")?)?
        && evidence
            .getattr("provider_result_output_digest")?
            .eq(&output_digest)?
        && evidence
            .getattr("completed_claim_output_digest")?
            .eq(&output_digest)?)
}
pub(super) fn install(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(_build_storyboard_scene_v1, m)?)?;
    m.add_function(wrap_pyfunction!(derive_storyboard_scenes_v1, m)?)?;
    m.add_function(wrap_pyfunction!(_assert_card_permutations, m)?)?;
    m.add_function(wrap_pyfunction!(
        _resolve_terminal_paid_budget_resolution_v2,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(
        _scene_receipt_binds_operation_proof_v2,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(
        _image_receipt_binds_operation_proof_v2,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(
        _historical_evidence_binds_image_receipt_v2,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(
        _historical_evidence_binds_scene_receipt_v2,
        m
    )?)?;
    Ok(())
}
