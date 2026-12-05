use crate::typed_fields::{finish_exports, imports, schema};
use pyo3::{prelude::*, types::PyDict};
type Obj<'p> = Bound<'p, PyAny>;
const SCHEMA: &str = include_str!("../schema/storyboard_two_stage_v1.json");
#[pyfunction(signature=(obj,*,receipt_id,receipt_digest,workspace_id,run_id,factory_revision,state_revision,policy_version,approval_subject_digest,approver_account_id,cost_profile_digest,pricing_policy_revision,purpose,plan_digest,storyboard_draft_digest,storyboard_approval_receipt_digest,storyboard_scene_count,image_source_beat_indices))]
#[allow(clippy::too_many_arguments)]
fn is_current_approval(
    obj: &Obj<'_>,
    receipt_id: &Obj<'_>,
    receipt_digest: &Obj<'_>,
    workspace_id: &Obj<'_>,
    run_id: &Obj<'_>,
    factory_revision: &Obj<'_>,
    state_revision: &Obj<'_>,
    policy_version: &Obj<'_>,
    approval_subject_digest: &Obj<'_>,
    approver_account_id: &Obj<'_>,
    cost_profile_digest: &Obj<'_>,
    pricing_policy_revision: &Obj<'_>,
    purpose: &Obj<'_>,
    plan_digest: &Obj<'_>,
    storyboard_draft_digest: &Obj<'_>,
    storyboard_approval_receipt_digest: &Obj<'_>,
    storyboard_scene_count: &Obj<'_>,
    image_source_beat_indices: &Obj<'_>,
) {
    let _ = (
        obj,
        receipt_id,
        receipt_digest,
        workspace_id,
        run_id,
        factory_revision,
        state_revision,
        policy_version,
        approval_subject_digest,
        approver_account_id,
        cost_profile_digest,
        pricing_policy_revision,
        purpose,
        plan_digest,
        storyboard_draft_digest,
        storyboard_approval_receipt_digest,
        storyboard_scene_count,
        image_source_beat_indices,
    );
}
#[pyfunction(signature=(obj,*,evidence_id,evidence_digest,workspace_id,run_id,factory_revision,purpose,operation,source_index,paid_budget_authority_digest,cost_profile_digest,pricing_policy_revision,provider,model,operation_key,execution_request_digest,provider_operation_id,provider_binding_receipt_digest,provider_result_receipt_id,provider_result_receipt_digest,provider_result_output_digest,provider_result_recorded_at_utc,completed_claim_output_digest,reserved_at_utc,completed_at_utc))]
#[allow(clippy::too_many_arguments)]
fn is_verified_completed_operation(
    obj: &Obj<'_>,
    evidence_id: &Obj<'_>,
    evidence_digest: &Obj<'_>,
    workspace_id: &Obj<'_>,
    run_id: &Obj<'_>,
    factory_revision: &Obj<'_>,
    purpose: &Obj<'_>,
    operation: &Obj<'_>,
    source_index: &Obj<'_>,
    paid_budget_authority_digest: &Obj<'_>,
    cost_profile_digest: &Obj<'_>,
    pricing_policy_revision: &Obj<'_>,
    provider: &Obj<'_>,
    model: &Obj<'_>,
    operation_key: &Obj<'_>,
    execution_request_digest: &Obj<'_>,
    provider_operation_id: &Obj<'_>,
    provider_binding_receipt_digest: &Obj<'_>,
    provider_result_receipt_id: &Obj<'_>,
    provider_result_receipt_digest: &Obj<'_>,
    provider_result_output_digest: &Obj<'_>,
    provider_result_recorded_at_utc: &Obj<'_>,
    completed_claim_output_digest: &Obj<'_>,
    reserved_at_utc: &Obj<'_>,
    completed_at_utc: &Obj<'_>,
) {
    let _ = (
        obj,
        evidence_id,
        evidence_digest,
        workspace_id,
        run_id,
        factory_revision,
        purpose,
        operation,
        source_index,
        paid_budget_authority_digest,
        cost_profile_digest,
        pricing_policy_revision,
        provider,
        model,
        operation_key,
        execution_request_digest,
        provider_operation_id,
        provider_binding_receipt_digest,
        provider_result_receipt_id,
        provider_result_receipt_digest,
        provider_result_output_digest,
        provider_result_recorded_at_utc,
        completed_claim_output_digest,
        reserved_at_utc,
        completed_at_utc,
    );
}
pub(super) fn install(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.setattr(
        "__doc__",
        r#"Strict contracts for a two-stage, editor-approved storyboard workflow.

Phase A produces one script and exactly sixteen still images.  A provider-free
editor may then reorder/group cards, adjust framing metadata, or select a
server-verified replacement image.  Phase B remains impossible to authorize
until an approval receipt binds the current draft and its base image set.

Signed preview URLs are deliberately absent.  Browser state carries only the
opaque artifact id and the binary SHA-256 lookup digest; storage and provider
evidence remain server-side in :class:`StoryboardImageArtifactRefV1`.
"#,
    )?;
    imports(m, "pathlib", &["PurePosixPath"])?;
    imports(
        m,
        "typing",
        &["Annotated", "Any", "Literal", "Mapping", "Protocol"],
    )?;
    imports(m, "uuid", &["NAMESPACE_URL", "uuid5"])?;
    imports(m, "weakref", &["WeakKeyDictionary"])?;
    imports(
        m,
        "pydantic",
        &[
            "AfterValidator",
            "BaseModel",
            "Field",
            "JsonValue",
            "StrictBool",
            "StringConstraints",
            "field_validator",
            "model_validator",
        ],
    )?;
    imports(
        m,
        "hiob_contracts.all_beat_video",
        &[
            "HephaestusFinalRenderReceiptV2",
            "StrictAllBeatArtifactRefV1",
            "_assert_audio_artifact",
            "_assert_https_url",
        ],
    )?;
    imports(
        m,
        "hiob_contracts.ares_script_revision_v1",
        &[
            "AresBeatPlanRevisionV1",
            "AresScriptRevisionV1",
            "DigestStr",
            "NonBlankStr",
            "NonNegativeInt",
            "UtcTimestamp",
            "UuidStr",
            "_FROZEN_STRICT",
            "_parse_utc",
            "canonical_contract_digest_v1",
        ],
    )?;
    imports(
        m,
        "hiob_contracts.url_policy",
        &["starts_with_forbidden_artifact_reference"],
    )?;
    crate::storyboard_digests::install(m)?;
    crate::storyboard_evidence::install(m)?;
    crate::storyboard_budget::install(m)?;
    crate::storyboard_models::install(m)?;
    crate::storyboard_capabilities::install(m)?;
    m.add(
        "STORYBOARD_IMAGE_ARTIFACT_REF_VERSION_V1",
        "StoryboardImageArtifactRef.v1",
    )?;
    m.add(
        "ATHENA_FRAME_PLAN_RECEIPT_VERSION_V1",
        "AthenaFramePlanReceipt.v1",
    )?;
    m.add(
        "STORYBOARD_IMAGE_PROVIDER_REQUEST_VERSION_V1",
        "StoryboardImageProviderRequest.v1",
    )?;
    m.add(
        "STORYBOARD_IMAGE_PROVIDER_RECEIPT_VERSION_V1",
        "StoryboardImageProviderReceipt.v1",
    )?;
    m.add(
        "FACTORY_PAID_OPERATION_HISTORICAL_EVIDENCE_VERSION_V2",
        "FactoryPaidOperationHistoricalEvidence.v2",
    )?;
    m.add(
        "STORYBOARD_IMAGE_SET_RECEIPT_VERSION_V1",
        "StoryboardImageSetReceipt.v1",
    )?;
    m.add("STORYBOARD_CARD_VERSION_V1", "StoryboardCard.v1")?;
    m.add("STORYBOARD_SCENE_VERSION_V1", "StoryboardScene.v1")?;
    m.add(
        "STORYBOARD_SCENE_VIDEO_ARTIFACT_REF_VERSION_V1",
        "StoryboardSceneVideoArtifactRef.v1",
    )?;
    m.add(
        "STORYBOARD_SCENE_VIDEO_RECEIPT_VERSION_V1",
        "StoryboardSceneVideoReceipt.v1",
    )?;
    m.add(
        "STORYBOARD_BEAT_SCENE_VIDEO_PROJECTION_VERSION_V1",
        "StoryboardBeatSceneVideoProjection.v1",
    )?;
    m.add(
        "STORYBOARD_SCENE_VIDEO_SET_RECEIPT_VERSION_V1",
        "StoryboardSceneVideoSetReceipt.v1",
    )?;
    m.add(
        "STORYBOARD_SCENE_VIDEO_SET_SUMMARY_VERSION_V1",
        "StoryboardSceneVideoSetSummary.v1",
    )?;
    m.add(
        "STORYBOARD_BEAT_SCENE_PROJECTION_SUMMARY_VERSION_V1",
        "StoryboardBeatSceneProjectionSummary.v1",
    )?;
    m.add(
        "STORYBOARD_BEAT_CAPTION_VERSION_V1",
        "StoryboardBeatCaption.v1",
    )?;
    m.add(
        "STORYBOARD_SCENE_FAN_IN_MANIFEST_VERSION_V1",
        "StoryboardSceneFanInManifest.v1",
    )?;
    m.add(
        "STORYBOARD_SCENE_VIDEO_REQUEST_VERSION_V1",
        "StoryboardSceneVideoRequest.v1",
    )?;
    m.add("REELS_FACTORY_RECEIPT_VERSION_V3", "ReelsFactoryReceipt.v3")?;
    m.add(
        "REELS_FACTORY_COMPLETION_SUMMARY_VERSION_V3",
        "ReelsFactoryCompletionSummary.v3",
    )?;
    m.add(
        "REELS_FACTORY_PROGRESS_RECEIPT_VERSION_V3",
        "ReelsFactoryProgressReceipt.v3",
    )?;
    m.add(
        "REELS_FACTORY_FAILURE_RECEIPT_VERSION_V3",
        "ReelsFactoryFailureReceipt.v3",
    )?;
    m.add("FACTORY_COST_PROFILE_VERSION_V1", "FactoryCostProfile.v1")?;
    m.add("STORYBOARD_DRAFT_VERSION_V1", "StoryboardDraft.v1")?;
    m.add(
        "STORYBOARD_APPROVAL_RECEIPT_VERSION_V1",
        "StoryboardApprovalReceipt.v1",
    )?;
    m.add(
        "STORYBOARD_EXECUTION_MANIFEST_VERSION_V1",
        "StoryboardExecutionManifest.v1",
    )?;
    m.add(
        "FACTORY_PAID_BUDGET_AUTHORITY_VERSION_V2",
        "FactoryPaidBudgetAuthority.v2",
    )?;
    m.add(
        "FACTORY_PAID_BUDGET_APPROVAL_RECEIPT_VERSION_V2",
        "FactoryPaidBudgetApprovalReceipt.v2",
    )?;
    {
        let map = PyDict::new(m.py());
        map.set_item(
            "image_artifact_ref",
            m.getattr("STORYBOARD_IMAGE_ARTIFACT_REF_VERSION_V1")?,
        )?;
        map.set_item(
            "athena_frame_plan_receipt",
            m.getattr("ATHENA_FRAME_PLAN_RECEIPT_VERSION_V1")?,
        )?;
        map.set_item(
            "image_provider_request",
            m.getattr("STORYBOARD_IMAGE_PROVIDER_REQUEST_VERSION_V1")?,
        )?;
        map.set_item(
            "image_provider_receipt",
            m.getattr("STORYBOARD_IMAGE_PROVIDER_RECEIPT_VERSION_V1")?,
        )?;
        map.set_item(
            "paid_operation_historical_evidence",
            m.getattr("FACTORY_PAID_OPERATION_HISTORICAL_EVIDENCE_VERSION_V2")?,
        )?;
        map.set_item(
            "image_set_receipt",
            m.getattr("STORYBOARD_IMAGE_SET_RECEIPT_VERSION_V1")?,
        )?;
        map.set_item("card", m.getattr("STORYBOARD_CARD_VERSION_V1")?)?;
        map.set_item("scene", m.getattr("STORYBOARD_SCENE_VERSION_V1")?)?;
        map.set_item(
            "scene_video_artifact_ref",
            m.getattr("STORYBOARD_SCENE_VIDEO_ARTIFACT_REF_VERSION_V1")?,
        )?;
        map.set_item(
            "scene_video_receipt",
            m.getattr("STORYBOARD_SCENE_VIDEO_RECEIPT_VERSION_V1")?,
        )?;
        map.set_item(
            "beat_scene_video_projection",
            m.getattr("STORYBOARD_BEAT_SCENE_VIDEO_PROJECTION_VERSION_V1")?,
        )?;
        map.set_item(
            "scene_video_set_receipt",
            m.getattr("STORYBOARD_SCENE_VIDEO_SET_RECEIPT_VERSION_V1")?,
        )?;
        map.set_item(
            "scene_video_set_summary",
            m.getattr("STORYBOARD_SCENE_VIDEO_SET_SUMMARY_VERSION_V1")?,
        )?;
        map.set_item(
            "beat_scene_projection_summary",
            m.getattr("STORYBOARD_BEAT_SCENE_PROJECTION_SUMMARY_VERSION_V1")?,
        )?;
        map.set_item(
            "beat_caption",
            m.getattr("STORYBOARD_BEAT_CAPTION_VERSION_V1")?,
        )?;
        map.set_item(
            "scene_fan_in_manifest",
            m.getattr("STORYBOARD_SCENE_FAN_IN_MANIFEST_VERSION_V1")?,
        )?;
        map.set_item(
            "scene_video_request",
            m.getattr("STORYBOARD_SCENE_VIDEO_REQUEST_VERSION_V1")?,
        )?;
        map.set_item(
            "reels_factory_receipt",
            m.getattr("REELS_FACTORY_RECEIPT_VERSION_V3")?,
        )?;
        map.set_item(
            "reels_factory_completion_summary",
            m.getattr("REELS_FACTORY_COMPLETION_SUMMARY_VERSION_V3")?,
        )?;
        map.set_item(
            "reels_factory_progress_receipt",
            m.getattr("REELS_FACTORY_PROGRESS_RECEIPT_VERSION_V3")?,
        )?;
        map.set_item(
            "reels_factory_failure_receipt",
            m.getattr("REELS_FACTORY_FAILURE_RECEIPT_VERSION_V3")?,
        )?;
        map.set_item(
            "factory_cost_profile",
            m.getattr("FACTORY_COST_PROFILE_VERSION_V1")?,
        )?;
        map.set_item("draft", m.getattr("STORYBOARD_DRAFT_VERSION_V1")?)?;
        map.set_item(
            "approval_receipt",
            m.getattr("STORYBOARD_APPROVAL_RECEIPT_VERSION_V1")?,
        )?;
        map.set_item(
            "execution_manifest",
            m.getattr("STORYBOARD_EXECUTION_MANIFEST_VERSION_V1")?,
        )?;
        map.set_item(
            "paid_budget_authority",
            m.getattr("FACTORY_PAID_BUDGET_AUTHORITY_VERSION_V2")?,
        )?;
        map.set_item(
            "paid_budget_approval_receipt",
            m.getattr("FACTORY_PAID_BUDGET_APPROVAL_RECEIPT_VERSION_V2")?,
        )?;
        m.add("STORYBOARD_CONTRACT_VERSIONS_V1", map)?;
    }
    m.add("_JSON_SAFE_INTEGER_MAX", 9007199254740991_i64)?;
    m.add("_STORYBOARD_BEAT_COUNT", 16_i64)?;
    m.add(
        "STORYBOARD_SCENE_VIDEO_PROVIDER_PROMPT_MAX_CHARS_V1",
        2500_i64,
    )?;
    m.add(
        "_board_text_validator",
        m.call_method1("AfterValidator", (m.getattr("_non_blank_limited")?,))?,
    )?;
    let specs = schema(m, SCHEMA)?;
    {
        let c = crate::classes::namespaces(
            m,
            "FactoryPaidBudgetApprovalResolverV2",
            &m.getattr("Protocol")?,
            &PyDict::new(m.py()),
        )?;
        c.setattr(
            "is_current_approval",
            crate::classes::instance_method(
                m,
                "FactoryPaidBudgetApprovalResolverV2",
                "is_current_approval",
                wrap_pyfunction!(is_current_approval, m)?.into_any(),
            )?,
        )?;
    }
    {
        let c = crate::classes::namespaces(
            m,
            "FactoryPaidOperationEvidenceResolverV2",
            &m.getattr("Protocol")?,
            &PyDict::new(m.py()),
        )?;
        c.setattr(
            "is_verified_completed_operation",
            crate::classes::instance_method(
                m,
                "FactoryPaidOperationEvidenceResolverV2",
                "is_verified_completed_operation",
                wrap_pyfunction!(is_verified_completed_operation, m)?.into_any(),
            )?,
        )?;
    }
    crate::storyboard_models::install_model(m, &specs, "StoryboardImageReferenceSnapshotV1")?;
    crate::storyboard_models::install_model(m, &specs, "StoryboardImagePlannedReferenceV1")?;
    crate::storyboard_models::install_model(m, &specs, "StoryboardImageFramePlanV1")?;
    crate::storyboard_models::install_model(m, &specs, "AthenaFramePlanReceiptV1")?;
    crate::storyboard_models::install_model(m, &specs, "StoryboardImageProviderRequestV1")?;
    crate::storyboard_capabilities::install_capability(
        m,
        "VerifiedStoryboardImageProviderRequestV1",
    )?;
    crate::storyboard_models::install_model(m, &specs, "StoryboardImageProviderReceiptV1")?;
    crate::storyboard_models::install_model(m, &specs, "StoryboardImageArtifactRefV1")?;
    crate::storyboard_models::install_model(m, &specs, "StoryboardSelectedArtifactV1")?;
    crate::storyboard_models::install_model(m, &specs, "StoryboardImageSetReceiptV1")?;
    crate::storyboard_models::install_model(m, &specs, "StoryboardCardV1")?;
    crate::storyboard_models::install_model(m, &specs, "StoryboardSceneV1")?;
    crate::storyboard_models::install_model(m, &specs, "StoryboardSceneVideoAnchorV1")?;
    crate::storyboard_models::install_model(m, &specs, "StoryboardSceneVideoRequestV1")?;
    crate::storyboard_capabilities::install_capability(m, "VerifiedStoryboardSceneVideoRequestV1")?;
    crate::storyboard_models::install_model(m, &specs, "StoryboardSceneVideoArtifactRefV1")?;
    crate::storyboard_models::install_model(m, &specs, "StoryboardSceneVideoReceiptV1")?;
    crate::storyboard_models::install_model(m, &specs, "StoryboardBeatSceneVideoProjectionV1")?;
    crate::storyboard_models::install_model(m, &specs, "StoryboardSceneVideoSetReceiptV1")?;
    crate::storyboard_models::install_model(m, &specs, "StoryboardBeatSceneProjectionSummaryV1")?;
    crate::storyboard_models::install_model(m, &specs, "StoryboardSceneVideoSetSummaryV1")?;
    crate::storyboard_models::install_model(m, &specs, "StoryboardBeatCaptionV1")?;
    crate::storyboard_models::install_model(m, &specs, "StoryboardSceneFanInManifestV1")?;
    crate::storyboard_models::install_model(m, &specs, "ReelsFactoryReceiptV3")?;
    crate::storyboard_models::install_model(m, &specs, "ReelsFactoryCompletionSummaryV3")?;
    crate::storyboard_models::install_model(m, &specs, "StoryboardDraftV1")?;
    crate::storyboard_models::install_model(m, &specs, "StoryboardApprovalReceiptV1")?;
    crate::storyboard_models::install_model(m, &specs, "FactoryPaidCallCardinalityV2")?;
    crate::storyboard_models::install_model(m, &specs, "FactoryPaidBudgetAuthorityV2")?;
    crate::storyboard_capabilities::install_capability(m, "VerifiedFactoryPaidBudgetAuthorityV2")?;
    crate::storyboard_models::install_model(m, &specs, "FactoryPaidBudgetApprovalReceiptV2")?;
    crate::storyboard_models::install_model(m, &specs, "FactoryCostOperationV1")?;
    {
        let map = PyDict::new(m.py());
        map.set_item("script", ("openai", ("gpt-5.6-sol",), "call", 2000000, 1))?;
        map.set_item(
            "image",
            ("seedream", ("seedream-5-pro",), "call", 1000000, 1),
        )?;
        map.set_item("video", ("piapi", ("seedance-2.5",), "second", 350000, 30))?;
        map.set_item("voice", ("typecast", ("ssfm-v30",), "character", 90, 200))?;
        map.set_item(
            "render",
            ("modal", ("hephaestus-final-render-v2",), "call", 2000000, 1),
        )?;
        m.add("_FACTORY_COST_OPERATION_POLICY_V1", map)?;
    }
    crate::storyboard_models::install_model(m, &specs, "FactoryCostOperationsV1")?;
    crate::storyboard_models::install_model(m, &specs, "FactoryStoryboardDraftCostPolicyV1")?;
    crate::storyboard_models::install_model(m, &specs, "FactoryStoryboardRegenCostPolicyV1")?;
    crate::storyboard_models::install_model(m, &specs, "FactoryFinalProductionCostPolicyV1")?;
    crate::storyboard_models::install_model(m, &specs, "FactoryCostPurposePoliciesV1")?;
    crate::storyboard_models::install_model(m, &specs, "FactoryCostProfileV1")?;
    crate::storyboard_models::install_model(m, &specs, "FactoryPaidBudgetResolutionV2")?;
    crate::storyboard_models::install_model(m, &specs, "FactoryPaidOperationHistoricalEvidenceV2")?;
    crate::storyboard_capabilities::install_capability(
        m,
        "VerifiedFactoryPaidOperationHistoricalEvidenceV2",
    )?;
    crate::storyboard_models::install_model(m, &specs, "ReelsFactoryProviderAttemptsV3")?;
    crate::storyboard_models::install_model(m, &specs, "ReelsFactoryProviderReplaysV3")?;
    {
        let map = PyDict::new(m.py());
        map.set_item(
            "storyboard_draft",
            pyo3::types::PyFrozenSet::new(m.py(), ["script", "image", "voice"])?,
        )?;
        map.set_item(
            "storyboard_regen",
            pyo3::types::PyFrozenSet::new(m.py(), ["image"])?,
        )?;
        map.set_item(
            "final_production",
            pyo3::types::PyFrozenSet::new(m.py(), ["video", "render"])?,
        )?;
        m.add("_PROGRESS_STAGES_BY_PURPOSE_V3", map)?;
    }
    {
        let map = PyDict::new(m.py());
        map.set_item(
            "storyboard_draft",
            pyo3::types::PyFrozenSet::new(
                m.py(),
                [
                    "authority",
                    "script",
                    "project_script",
                    "plan",
                    "project_plan",
                    "scheduler",
                    "image",
                ],
            )?,
        )?;
        map.set_item(
            "storyboard_regen",
            pyo3::types::PyFrozenSet::new(m.py(), ["authority", "scheduler", "image"])?,
        )?;
        map.set_item(
            "final_production",
            pyo3::types::PyFrozenSet::new(m.py(), ["authority", "scheduler", "video", "render"])?,
        )?;
        m.add("_FAILURE_STAGES_BY_PURPOSE_V3", map)?;
    }
    crate::storyboard_models::install_model(m, &specs, "ReelsFactoryProgressReceiptV3")?;
    crate::storyboard_models::install_model(m, &specs, "ReelsFactoryFailureReceiptV3")?;
    crate::storyboard_models::install_model(m, &specs, "StoryboardExecutionManifestV1")?;
    finish_exports(m, SCHEMA)
}
