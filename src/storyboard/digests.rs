use pyo3::{
    prelude::*,
    types::{PyDict, PySet},
};
type Obj<'p> = Bound<'p, PyAny>;
const MOD: &str = "hiob_contracts.storyboard_two_stage_v1";

#[pyfunction]
fn _as_json_dict<'p>(value: &Obj<'p>) -> PyResult<Obj<'p>> {
    let py = value.py();
    if value.is_instance(&py.import("pydantic")?.getattr("BaseModel")?)? {
        let opts = PyDict::new(py);
        opts.set_item("mode", "json")?;
        value.call_method("model_dump", (), Some(&opts))
    } else {
        py.import("builtins")?.call_method1("dict", (value,))
    }
}
fn canonical(data: &Obj<'_>) -> PyResult<String> {
    data.py()
        .import("hiob_contracts.ares_script_revision_v1")?
        .call_method1("canonical_contract_digest_v1", (data,))?
        .extract()
}
#[pyfunction]
fn _derive_digest(value: &Obj<'_>, digest_field: &str) -> PyResult<String> {
    let py = value.py();
    let kw = PyDict::new(py);
    kw.set_item("exclude", PySet::new(py, [digest_field])?)?;
    py.import("hiob_contracts.ares_script_revision_v1")?
        .call_method("canonical_contract_digest_v1", (value,), Some(&kw))?
        .extract()
}
fn named_digest(value: &Obj<'_>, tag: (&str, &str), fields: &[(&str, &str)]) -> PyResult<String> {
    let data = _as_json_dict(value)?;
    let descriptor = PyDict::new(value.py());
    descriptor.set_item(tag.0, tag.1)?;
    for (key, source) in fields {
        descriptor.set_item(key, data.get_item(source)?)?;
    }
    canonical(descriptor.as_any())
}
#[pyfunction]
fn derive_storyboard_image_operation_key_v1(value: &Obj<'_>) -> PyResult<String> {
    let data = _as_json_dict(value)?;
    Ok(format!(
        "reels:{}:{}:{}:{}:image:{}",
        data.get_item("workspace_id")?.str()?,
        data.get_item("run_id")?.str()?,
        data.get_item("plan_digest")?.str()?,
        data.get_item("generation_nonce")?.str()?,
        data.get_item("source_beat_index")?.str()?
    ))
}
#[pyfunction]
fn derive_storyboard_image_provider_request_digest_v1(value: &Obj<'_>) -> PyResult<String> {
    named_digest(
        value,
        ("purpose", "storyboard-image-provider-request.v1"),
        &[
            ("contract_version", "contract_version"),
            ("workspace_id", "workspace_id"),
            ("run_id", "run_id"),
            ("factory_revision", "factory_revision"),
            ("budget_purpose", "purpose"),
            ("plan_digest", "plan_digest"),
            ("ares_script_revision_digest", "ares_script_revision_digest"),
            (
                "ares_beat_plan_revision_digest",
                "ares_beat_plan_revision_digest",
            ),
            (
                "paid_budget_authority_digest",
                "paid_budget_authority_digest",
            ),
            ("source_beat_index", "source_beat_index"),
            ("frame_plan", "frame_plan"),
            (
                "athena_frame_plan_receipt_digest",
                "athena_frame_plan_receipt_digest",
            ),
            ("provider", "provider"),
            ("model", "model"),
            ("cost_profile_digest", "cost_profile_digest"),
            ("pricing_policy_revision", "pricing_policy_revision"),
            ("generation_nonce", "generation_nonce"),
            ("operation_key", "operation_key"),
        ],
    )
}
#[pyfunction]
fn derive_storyboard_image_expected_artifact_id_v1(value: &Obj<'_>) -> PyResult<String> {
    let data = _as_json_dict(value)?;
    let uuid = value.py().import("uuid")?;
    uuid.call_method1(
        "uuid5",
        (
            uuid.getattr("NAMESPACE_URL")?,
            format!(
                "hiob:storyboard-image-artifact.v1:{}:{}",
                data.get_item("operation_key")?.str()?,
                data.get_item("request_digest")?.str()?
            ),
        ),
    )?
    .str()?
    .extract()
}
#[pyfunction]
fn derive_storyboard_image_provider_execution_request_digest_v1(
    value: &Obj<'_>,
) -> PyResult<String> {
    named_digest(
        value,
        ("purpose", "storyboard-image-provider-execution-request.v1"),
        &[
            ("contract_version", "contract_version"),
            ("workspace_id", "workspace_id"),
            ("run_id", "run_id"),
            ("factory_revision", "factory_revision"),
            ("budget_purpose", "purpose"),
            ("plan_digest", "plan_digest"),
            ("ares_script_revision_digest", "ares_script_revision_digest"),
            (
                "ares_beat_plan_revision_digest",
                "ares_beat_plan_revision_digest",
            ),
            (
                "paid_budget_authority_digest",
                "paid_budget_authority_digest",
            ),
            ("source_beat_index", "source_beat_index"),
            ("frame_plan", "frame_plan"),
            (
                "athena_frame_plan_receipt_digest",
                "athena_frame_plan_receipt_digest",
            ),
            ("provider", "provider"),
            ("model", "model"),
            ("cost_profile_digest", "cost_profile_digest"),
            ("pricing_policy_revision", "pricing_policy_revision"),
            ("generation_nonce", "generation_nonce"),
            ("operation_key", "operation_key"),
            ("request_digest", "request_digest"),
            ("expected_artifact_id", "expected_artifact_id"),
            ("expected_storage_key", "expected_storage_key"),
        ],
    )
}
#[pyfunction]
fn derive_storyboard_image_provider_idempotency_key_v1(value: &Obj<'_>) -> PyResult<String> {
    named_digest(
        value,
        ("purpose", "storyboard-image-provider-idempotency.v1"),
        &[
            ("operation_key", "operation_key"),
            ("execution_request_digest", "execution_request_digest"),
        ],
    )
}
#[pyfunction]
fn derive_storyboard_image_provider_receipt_digest_v1(value: &Obj<'_>) -> PyResult<String> {
    _derive_digest(value, "receipt_digest")
}
#[pyfunction]
fn derive_factory_paid_operation_claim_output_digest_v2(value: &Obj<'_>) -> PyResult<String> {
    canonical(&_as_json_dict(value)?)
}
#[pyfunction]
fn derive_factory_paid_operation_historical_evidence_digest_v2(
    value: &Obj<'_>,
) -> PyResult<String> {
    _derive_digest(value, "evidence_digest")
}
#[pyfunction]
fn derive_athena_frame_plan_receipt_digest_v1(value: &Obj<'_>) -> PyResult<String> {
    _derive_digest(value, "receipt_digest")
}
#[pyfunction]
fn derive_storyboard_image_set_receipt_digest_v1(value: &Obj<'_>) -> PyResult<String> {
    _derive_digest(value, "receipt_digest")
}
#[pyfunction]
fn derive_storyboard_card_digest_v1(value: &Obj<'_>) -> PyResult<String> {
    _derive_digest(value, "card_digest")
}
#[pyfunction]
fn derive_storyboard_scene_digest_v1(value: &Obj<'_>) -> PyResult<String> {
    _derive_digest(value, "scene_digest")
}
#[pyfunction]
fn derive_storyboard_scene_video_idempotency_key_v1(value: &Obj<'_>) -> PyResult<String> {
    named_digest(
        value,
        ("purpose", "storyboard-scene-video-idempotency.v1"),
        &[
            ("workspace_id", "workspace_id"),
            ("run_id", "run_id"),
            ("factory_revision", "factory_revision"),
            ("plan_digest", "plan_digest"),
            (
                "storyboard_execution_manifest_digest",
                "storyboard_execution_manifest_digest",
            ),
            (
                "final_production_authority_digest",
                "final_production_authority_digest",
            ),
            ("scene_sequence_index", "scene_sequence_index"),
            ("scene_id", "scene_id"),
            ("scene_digest", "scene_digest"),
            ("provider", "provider"),
            ("model", "model"),
            ("generation_nonce", "generation_nonce"),
            ("duration_ms", "duration_ms"),
            ("fps", "fps"),
            ("width", "width"),
            ("height", "height"),
            ("audio_mode", "audio_mode"),
            ("cost_profile_digest", "cost_profile_digest"),
            ("pricing_policy_revision", "pricing_policy_revision"),
            ("request_digest", "request_digest"),
            ("execution_request_digest", "execution_request_digest"),
        ],
    )
}
#[pyfunction]
fn derive_storyboard_scene_video_execution_request_digest_v1(value: &Obj<'_>) -> PyResult<String> {
    named_digest(
        value,
        ("purpose", "storyboard-scene-video-execution-request.v1"),
        &[
            ("contract_version", "contract_version"),
            ("workspace_id", "workspace_id"),
            ("run_id", "run_id"),
            ("factory_revision", "factory_revision"),
            ("plan_digest", "plan_digest"),
            (
                "storyboard_execution_manifest_digest",
                "storyboard_execution_manifest_digest",
            ),
            (
                "final_production_authority_digest",
                "final_production_authority_digest",
            ),
            ("scene_sequence_index", "scene_sequence_index"),
            ("scene_id", "scene_id"),
            ("scene_digest", "scene_digest"),
            ("request_digest", "request_digest"),
            ("provider", "provider"),
            ("model", "model"),
            ("cost_profile_digest", "cost_profile_digest"),
            ("pricing_policy_revision", "pricing_policy_revision"),
            ("duration_ms", "duration_ms"),
            ("fps", "fps"),
            ("width", "width"),
            ("height", "height"),
            ("audio_mode", "audio_mode"),
            ("generation_nonce", "generation_nonce"),
        ],
    )
}
#[pyfunction]
fn derive_storyboard_scene_video_receipt_digest_v1(value: &Obj<'_>) -> PyResult<String> {
    _derive_digest(value, "receipt_digest")
}
#[pyfunction]
fn derive_storyboard_beat_scene_video_projection_digest_v1(value: &Obj<'_>) -> PyResult<String> {
    _derive_digest(value, "projection_digest")
}
#[pyfunction]
fn derive_storyboard_scene_video_set_receipt_digest_v1(value: &Obj<'_>) -> PyResult<String> {
    _derive_digest(value, "receipt_digest")
}
#[pyfunction]
fn derive_storyboard_scene_video_set_summary_digest_v1(value: &Obj<'_>) -> PyResult<String> {
    _derive_digest(value, "summary_digest")
}
#[pyfunction]
fn derive_storyboard_beat_caption_digest_v1(value: &Obj<'_>) -> PyResult<String> {
    _derive_digest(value, "caption_digest")
}
#[pyfunction]
fn derive_storyboard_beat_scene_projection_summary_digest_v1(value: &Obj<'_>) -> PyResult<String> {
    _derive_digest(value, "projection_digest")
}
#[pyfunction]
fn derive_storyboard_scene_fan_in_manifest_digest_v1(value: &Obj<'_>) -> PyResult<String> {
    _derive_digest(value, "manifest_digest")
}
#[pyfunction]
fn derive_reels_factory_receipt_digest_v3(value: &Obj<'_>) -> PyResult<String> {
    _derive_digest(value, "receipt_digest")
}
#[pyfunction]
fn derive_reels_factory_completion_summary_digest_v3(value: &Obj<'_>) -> PyResult<String> {
    _derive_digest(value, "summary_digest")
}
#[pyfunction]
fn derive_storyboard_draft_digest_v1(value: &Obj<'_>) -> PyResult<String> {
    _derive_digest(value, "draft_digest")
}
#[pyfunction]
fn derive_storyboard_approval_receipt_digest_v1(value: &Obj<'_>) -> PyResult<String> {
    _derive_digest(value, "receipt_digest")
}
#[pyfunction]
fn derive_storyboard_execution_manifest_digest_v1(value: &Obj<'_>) -> PyResult<String> {
    _derive_digest(value, "manifest_digest")
}
#[pyfunction]
fn derive_factory_paid_budget_approval_subject_digest_v2(value: &Obj<'_>) -> PyResult<String> {
    named_digest(
        value,
        ("contract_version", "FactoryPaidBudgetApprovalSubject.v2"),
        &[
            ("workspace_id", "workspace_id"),
            ("run_id", "run_id"),
            ("factory_revision", "factory_revision"),
            ("all_beat_count", "all_beat_count"),
            ("purpose", "purpose"),
            ("plan_digest", "plan_digest"),
            ("storyboard_draft_digest", "storyboard_draft_digest"),
            (
                "storyboard_approval_receipt_digest",
                "storyboard_approval_receipt_digest",
            ),
            ("storyboard_scene_count", "storyboard_scene_count"),
            ("image_source_beat_indices", "image_source_beat_indices"),
            ("paid_calls", "paid_calls"),
            ("max_total_cost_microunits", "max_total_cost_microunits"),
            ("currency", "currency"),
            ("cost_profile_digest", "cost_profile_digest"),
            ("pricing_policy_revision", "pricing_policy_revision"),
        ],
    )
}
#[pyfunction]
fn derive_factory_paid_budget_idempotency_key_v2(value: &Obj<'_>) -> PyResult<String> {
    named_digest(
        value,
        ("purpose", "factory-paid-budget-authority.v2"),
        &[
            ("workspace_id", "workspace_id"),
            ("run_id", "run_id"),
            ("factory_revision", "factory_revision"),
            ("budget_purpose", "purpose"),
            ("approval_subject_digest", "approval_subject_digest"),
            ("approval_receipt_id", "approval_receipt_id"),
            ("approval_receipt_digest", "approval_receipt_digest"),
            ("cost_profile_digest", "cost_profile_digest"),
            ("pricing_policy_revision", "pricing_policy_revision"),
        ],
    )
}
#[pyfunction]
fn derive_factory_paid_budget_authority_digest_v2(value: &Obj<'_>) -> PyResult<String> {
    _derive_digest(value, "authority_digest")
}
#[pyfunction]
fn derive_factory_paid_budget_approval_receipt_digest_v2(value: &Obj<'_>) -> PyResult<String> {
    _derive_digest(value, "receipt_digest")
}
#[pyfunction]
fn derive_reels_factory_progress_receipt_digest_v3(value: &Obj<'_>) -> PyResult<String> {
    _derive_digest(value, "receipt_digest")
}
#[pyfunction]
fn derive_reels_factory_failure_receipt_digest_v3(value: &Obj<'_>) -> PyResult<String> {
    _derive_digest(value, "receipt_digest")
}
#[pyfunction]
fn _non_blank_limited<'p>(value: &Obj<'p>) -> PyResult<Obj<'p>> {
    if !value.call_method0("strip")?.is_truthy()? {
        return Err(pyo3::exceptions::PyValueError::new_err(
            "string must not be blank",
        ));
    }
    Ok(value.clone())
}
#[pyfunction(signature=(*,authority_idempotency_key,purpose,source_beat_index))]
fn derive_storyboard_image_generation_nonce_v1(
    authority_idempotency_key: &Obj<'_>,
    purpose: &Obj<'_>,
    source_beat_index: &Obj<'_>,
) -> PyResult<String> {
    let py = purpose.py();
    if !purpose.eq("storyboard_draft")? && !purpose.eq("storyboard_regen")? {
        return Err(pyo3::exceptions::PyValueError::new_err(
            "image generation nonce requires a storyboard image purpose",
        ));
    }
    if !source_beat_index.is_exact_instance_of::<pyo3::types::PyInt>()
        || source_beat_index.lt(0)?
        || source_beat_index.ge(16)?
    {
        return Err(pyo3::exceptions::PyValueError::new_err(
            "source_beat_index must be an integer in 0..15",
        ));
    }
    let uuid = py.import("uuid")?;
    uuid.call_method1("uuid5",(uuid.getattr("NAMESPACE_URL")?,format!("hiob:storyboard-image-generation.v1:{authority_idempotency_key}:{purpose}:image:{source_beat_index}")))?.str()?.extract()
}
#[pyfunction]
fn derive_storyboard_image_expected_storage_key_v1(value: &Obj<'_>) -> PyResult<String> {
    let d = _as_json_dict(value)?;
    let ordinal = value
        .py()
        .import("builtins")?
        .call_method1("format", (d.get_item("source_beat_index")?, "02d"))?;
    Ok(format!(
        "workspaces/{}/runs/{}/storyboard/images/{}/{}",
        d.get_item("workspace_id")?,
        d.get_item("run_id")?,
        ordinal,
        d.get_item("expected_artifact_id")?
    ))
}
fn artifact_digest<'p>(value: &Obj<'p>, error: &str) -> PyResult<Obj<'p>> {
    let sha = _as_json_dict(value)?.call_method1("get", ("sha256",))?;
    if !sha.is_instance_of::<pyo3::types::PyString>() {
        return Err(pyo3::exceptions::PyValueError::new_err(error.to_owned()));
    }
    Ok(sha)
}
#[pyfunction]
fn derive_storyboard_image_artifact_digest_v1<'p>(value: &Obj<'p>) -> PyResult<Obj<'p>> {
    artifact_digest(value, "sha256 is required to derive artifact_digest")
}
#[pyfunction]
fn derive_storyboard_scene_video_artifact_digest_v1<'p>(value: &Obj<'p>) -> PyResult<Obj<'p>> {
    artifact_digest(value, "sha256 is required to derive video artifact_digest")
}
#[pyfunction]
fn derive_storyboard_beat_identity_digest_v1(
    plan_digest: &Obj<'_>,
    source_beat_index: &Obj<'_>,
    voice_text: &Obj<'_>,
    caption_text: &Obj<'_>,
) -> PyResult<String> {
    let body = PyDict::new(plan_digest.py());
    body.set_item("purpose", "storyboard-beat-identity.v1")?;
    for (k, v) in [
        ("plan_digest", plan_digest),
        ("source_beat_index", source_beat_index),
        ("voice_text", voice_text),
        ("caption_text", caption_text),
    ] {
        body.set_item(k, v)?;
    }
    canonical(body.as_any())
}
#[pyfunction]
fn derive_storyboard_scene_video_operation_key_v1(value: &Obj<'_>) -> PyResult<String> {
    let data = _as_json_dict(value)?;
    let nonce = data
        .get_item("plan_digest")?
        .str()?
        .call_method1("removeprefix", ("sha256:",))?;
    Ok(format!(
        "reels:{}:{}:{}:{}:video:{}",
        data.get_item("workspace_id")?,
        data.get_item("run_id")?,
        data.get_item("factory_revision")?,
        nonce,
        data.get_item("scene_sequence_index")?
    ))
}
#[pyfunction(signature=(*,scene_sequence_index,scene_id,scene_digest,anchor,storyboard_execution_manifest_digest,final_production_authority_digest))]
fn _derive_storyboard_scene_video_request_digest_from_anchor_v1(
    scene_sequence_index: &Obj<'_>,
    scene_id: &Obj<'_>,
    scene_digest: &Obj<'_>,
    anchor: &Obj<'_>,
    storyboard_execution_manifest_digest: &Obj<'_>,
    final_production_authority_digest: &Obj<'_>,
) -> PyResult<String> {
    let data = PyDict::new(anchor.py());
    data.set_item("purpose", "storyboard-scene-video-request.v1")?;
    for (k, v) in [
        ("scene_sequence_index", scene_sequence_index),
        ("scene_id", scene_id),
        ("scene_digest", scene_digest),
        (
            "storyboard_execution_manifest_digest",
            storyboard_execution_manifest_digest,
        ),
        (
            "final_production_authority_digest",
            final_production_authority_digest,
        ),
    ] {
        data.set_item(k, v)?;
    }
    data.set_item(
        "anchor",
        anchor
            .py()
            .import("builtins")?
            .call_method1("dict", (anchor,))?,
    )?;
    canonical(data.as_any())
}
#[pyfunction(signature=(value=None,*,scene=None,anchor_card=None,storyboard_execution_manifest_digest=None,final_production_authority_digest=None))]
fn derive_storyboard_scene_video_request_digest_v1(
    value: Option<&Obj<'_>>,
    scene: Option<&Obj<'_>>,
    anchor_card: Option<&Obj<'_>>,
    storyboard_execution_manifest_digest: Option<&Obj<'_>>,
    final_production_authority_digest: Option<&Obj<'_>>,
) -> PyResult<String> {
    if let Some(value) = value {
        let d = _as_json_dict(value)?;
        return _derive_storyboard_scene_video_request_digest_from_anchor_v1(
            &d.get_item("scene_sequence_index")?,
            &d.get_item("scene_id")?,
            &d.get_item("scene_digest")?,
            &d.get_item("anchor")?,
            &d.get_item("storyboard_execution_manifest_digest")?,
            &d.get_item("final_production_authority_digest")?,
        );
    }
    let (Some(scene), Some(anchor_card), Some(manifest), Some(authority)) = (
        scene,
        anchor_card,
        storyboard_execution_manifest_digest,
        final_production_authority_digest,
    ) else {
        return Err(pyo3::exceptions::PyTypeError::new_err(
            "full request or complete legacy anchor scope is required",
        ));
    };
    let s = _as_json_dict(scene)?;
    let c = _as_json_dict(anchor_card)?;
    let indices = s.get_item("source_beat_indices")?;
    if !indices.is_truthy()?
        || !c.get_item("source_beat_index")?.eq(indices.get_item(0)?)?
        || !c
            .get_item("selected_artifact")?
            .eq(s.get_item("anchor_selected_artifact")?)?
    {
        return Err(pyo3::exceptions::PyValueError::new_err(
            "anchor_card must be the scene's first selected card",
        ));
    }
    let anchor = PyDict::new(scene.py());
    for k in [
        "source_beat_index",
        "beat_identity_digest",
        "prompt_override",
        "crop_mode",
        "focal_x_basis_points",
        "focal_y_basis_points",
        "motion_note",
        "selected_artifact",
    ] {
        anchor.set_item(k, c.get_item(k)?)?;
    }
    _derive_storyboard_scene_video_request_digest_from_anchor_v1(
        &s.get_item("sequence_index")?,
        &s.get_item("scene_id")?,
        &s.get_item("scene_digest")?,
        anchor.as_any(),
        manifest,
        authority,
    )
}
#[pyfunction]
fn derive_storyboard_scene_video_provider_prompt_v1(anchor: &Obj<'_>) -> PyResult<String> {
    let value = anchor
        .py()
        .import(MOD)?
        .getattr("StoryboardSceneVideoAnchorV1")?
        .call_method1("model_validate", (_as_json_dict(anchor)?,))?;
    let mut lines = vec!["@image1".to_owned()];
    for k in ["crop_mode", "focal_x_basis_points", "focal_y_basis_points"] {
        lines.push(format!("{k}: {}", value.getattr(k)?));
    }
    for k in ["prompt_override", "motion_note"] {
        let s = value.getattr(k)?;
        if s.is_none() {
            continue;
        }
        if s.call_method0("casefold")?.contains("@image_")? {
            return Err(pyo3::exceptions::PyValueError::new_err(
                "provider prompt permits sole image reference @image1",
            ));
        }
        lines.push(format!("{k}:"));
        lines.push(s.extract()?);
    }
    let out = lines.join("\n");
    if out.chars().count() > 2500 {
        return Err(pyo3::exceptions::PyValueError::new_err(
            "provider prompt exceeds 2500 character limit",
        ));
    }
    Ok(out)
}
#[pyfunction]
fn derive_storyboard_caption_set_digest_v1(value: &Obj<'_>) -> PyResult<String> {
    let rows = pyo3::types::PyList::empty(value.py());
    for item in value.try_iter()? {
        rows.append(_as_json_dict(&item?)?)?;
    }
    let data = PyDict::new(value.py());
    data.set_item("captions", rows)?;
    canonical(data.as_any())
}
#[pyfunction]
fn derive_factory_cost_profile_digest_v1(value: &Obj<'_>) -> PyResult<String> {
    let data = _as_json_dict(value)?;
    data.call_method1("pop", ("profile_digest", value.py().None()))?;
    for k in ["all_beat_count", "purpose_policies"] {
        if data.call_method1("get", (k,))?.is_none() {
            data.call_method1("pop", (k, value.py().None()))?;
        }
    }
    canonical(&data)
}

pub(super) fn install(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(_as_json_dict, m)?)?;
    m.add_function(wrap_pyfunction!(_derive_digest, m)?)?;
    m.add_function(wrap_pyfunction!(
        derive_storyboard_image_operation_key_v1,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(
        derive_storyboard_image_provider_request_digest_v1,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(
        derive_storyboard_image_expected_artifact_id_v1,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(
        derive_storyboard_image_provider_execution_request_digest_v1,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(
        derive_storyboard_image_provider_idempotency_key_v1,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(
        derive_storyboard_image_provider_receipt_digest_v1,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(
        derive_factory_paid_operation_claim_output_digest_v2,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(
        derive_factory_paid_operation_historical_evidence_digest_v2,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(
        derive_athena_frame_plan_receipt_digest_v1,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(
        derive_storyboard_image_set_receipt_digest_v1,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(derive_storyboard_card_digest_v1, m)?)?;
    m.add_function(wrap_pyfunction!(derive_storyboard_scene_digest_v1, m)?)?;
    m.add_function(wrap_pyfunction!(
        derive_storyboard_scene_video_idempotency_key_v1,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(
        derive_storyboard_scene_video_execution_request_digest_v1,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(
        derive_storyboard_scene_video_receipt_digest_v1,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(
        derive_storyboard_beat_scene_video_projection_digest_v1,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(
        derive_storyboard_scene_video_set_receipt_digest_v1,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(
        derive_storyboard_scene_video_set_summary_digest_v1,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(
        derive_storyboard_beat_caption_digest_v1,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(
        derive_storyboard_beat_scene_projection_summary_digest_v1,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(
        derive_storyboard_scene_fan_in_manifest_digest_v1,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(derive_reels_factory_receipt_digest_v3, m)?)?;
    m.add_function(wrap_pyfunction!(
        derive_reels_factory_completion_summary_digest_v3,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(derive_storyboard_draft_digest_v1, m)?)?;
    m.add_function(wrap_pyfunction!(
        derive_storyboard_approval_receipt_digest_v1,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(
        derive_storyboard_execution_manifest_digest_v1,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(
        derive_factory_paid_budget_approval_subject_digest_v2,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(
        derive_factory_paid_budget_idempotency_key_v2,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(
        derive_factory_paid_budget_authority_digest_v2,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(
        derive_factory_paid_budget_approval_receipt_digest_v2,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(
        derive_reels_factory_progress_receipt_digest_v3,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(
        derive_reels_factory_failure_receipt_digest_v3,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(_non_blank_limited, m)?)?;
    m.add_function(wrap_pyfunction!(
        derive_storyboard_image_generation_nonce_v1,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(
        derive_storyboard_image_expected_storage_key_v1,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(
        derive_storyboard_image_artifact_digest_v1,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(
        derive_storyboard_scene_video_artifact_digest_v1,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(
        derive_storyboard_beat_identity_digest_v1,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(
        derive_storyboard_scene_video_operation_key_v1,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(
        _derive_storyboard_scene_video_request_digest_from_anchor_v1,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(
        derive_storyboard_scene_video_request_digest_v1,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(
        derive_storyboard_scene_video_provider_prompt_v1,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(
        derive_storyboard_caption_set_digest_v1,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(derive_factory_cost_profile_digest_v1, m)?)?;
    Ok(())
}
