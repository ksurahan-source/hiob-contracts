"""Strict contracts for a two-stage, editor-approved storyboard workflow.

Phase A produces one script and exactly sixteen still images.  A provider-free
editor may then reorder/group cards, adjust framing metadata, or select a
server-verified replacement image.  Phase B remains impossible to authorize
until an approval receipt binds the current draft and its base image set.

Signed preview URLs are deliberately absent.  Browser state carries only the
opaque artifact id and the binary SHA-256 lookup digest; storage and provider
evidence remain server-side in :class:`StoryboardImageArtifactRefV1`.
"""

from __future__ import annotations

from pathlib import PurePosixPath
from typing import Annotated, Any, Literal, Mapping, Protocol
from uuid import NAMESPACE_URL, uuid5
from weakref import WeakKeyDictionary

from pydantic import (
    AfterValidator,
    BaseModel,
    Field,
    JsonValue,
    StrictBool,
    StringConstraints,
    field_validator,
    model_validator,
)

from .all_beat_video import (
    HephaestusFinalRenderReceiptV2,
    StrictAllBeatArtifactRefV1,
    _assert_audio_artifact,
    _assert_https_url,
)
from .ares_script_revision_v1 import (
    AresBeatPlanRevisionV1,
    AresScriptRevisionV1,
    DigestStr,
    NonBlankStr,
    NonNegativeInt,
    UtcTimestamp,
    UuidStr,
    _FROZEN_STRICT,
    _parse_utc,
    canonical_contract_digest_v1,
)
from .url_policy import starts_with_forbidden_artifact_reference


import sys

from ._storyboard_wire import (
    require_verified_factory_paid_operation_historical_evidence_v2,
    require_verified_storyboard_scene_video_request_v1,
    require_verified_storyboard_image_provider_request_v1,
    _install_authority_capability,
    _unwrap_verified_factory_paid_budget_authority_v2,
    _unwrap_verified_factory_paid_budget_resolution_v2,
    _build_storyboard_scene_v1,
    derive_storyboard_scenes_v1,
    _assert_card_permutations,
    _resolve_terminal_paid_budget_resolution_v2,
    _scene_receipt_binds_operation_proof_v2,
    _image_receipt_binds_operation_proof_v2,
    _historical_evidence_binds_image_receipt_v2,
    _historical_evidence_binds_scene_receipt_v2,

    factory_paid_call_cardinality_v2,
    _expected_paid_phase_calls_v2,
    _v3_attempt_limits,
    _validate_v3_progress_scope,
    _v3_factory_receipt_structurally_binds,

    _assert_storage_key,
    _assert_opaque_artifact_id,
    _exclude_none,
    _native_storyboard_model,
    _non_blank_limited,
    _as_json_dict,
    _derive_digest,
    derive_storyboard_image_generation_nonce_v1,
    derive_storyboard_image_operation_key_v1,
    derive_storyboard_image_provider_request_digest_v1,
    derive_storyboard_image_expected_artifact_id_v1,
    derive_storyboard_image_expected_storage_key_v1,
    derive_storyboard_image_provider_execution_request_digest_v1,
    derive_storyboard_image_provider_idempotency_key_v1,
    derive_storyboard_image_provider_receipt_digest_v1,
    derive_factory_paid_operation_claim_output_digest_v2,
    derive_factory_paid_operation_historical_evidence_digest_v2,
    derive_athena_frame_plan_receipt_digest_v1,
    derive_storyboard_image_artifact_digest_v1,
    derive_storyboard_image_set_receipt_digest_v1,
    derive_storyboard_beat_identity_digest_v1,
    derive_storyboard_card_digest_v1,
    derive_storyboard_scene_digest_v1,
    derive_storyboard_scene_video_artifact_digest_v1,
    derive_storyboard_scene_video_operation_key_v1,
    derive_storyboard_scene_video_request_digest_v1,
    _derive_storyboard_scene_video_request_digest_from_anchor_v1,
    derive_storyboard_scene_video_idempotency_key_v1,
    derive_storyboard_scene_video_execution_request_digest_v1,
    derive_storyboard_scene_video_provider_prompt_v1,
    derive_storyboard_scene_video_receipt_digest_v1,
    derive_storyboard_beat_scene_video_projection_digest_v1,
    derive_storyboard_scene_video_set_receipt_digest_v1,
    derive_storyboard_scene_video_set_summary_digest_v1,
    derive_storyboard_beat_caption_digest_v1,
    derive_storyboard_caption_set_digest_v1,
    derive_storyboard_beat_scene_projection_summary_digest_v1,
    derive_storyboard_scene_fan_in_manifest_digest_v1,
    derive_reels_factory_receipt_digest_v3,
    derive_reels_factory_completion_summary_digest_v3,
    derive_storyboard_draft_digest_v1,
    derive_storyboard_approval_receipt_digest_v1,
    derive_storyboard_execution_manifest_digest_v1,
    derive_factory_paid_budget_approval_subject_digest_v2,
    derive_factory_paid_budget_idempotency_key_v2,
    derive_factory_paid_budget_authority_digest_v2,
    derive_factory_paid_budget_approval_receipt_digest_v2,
    derive_factory_cost_profile_digest_v1,
    derive_reels_factory_progress_receipt_digest_v3,
    derive_reels_factory_failure_receipt_digest_v3,
)


STORYBOARD_IMAGE_ARTIFACT_REF_VERSION_V1 = "StoryboardImageArtifactRef.v1"
ATHENA_FRAME_PLAN_RECEIPT_VERSION_V1 = "AthenaFramePlanReceipt.v1"
STORYBOARD_IMAGE_PROVIDER_REQUEST_VERSION_V1 = "StoryboardImageProviderRequest.v1"
STORYBOARD_IMAGE_PROVIDER_RECEIPT_VERSION_V1 = "StoryboardImageProviderReceipt.v1"
FACTORY_PAID_OPERATION_HISTORICAL_EVIDENCE_VERSION_V2 = (
    "FactoryPaidOperationHistoricalEvidence.v2"
)
STORYBOARD_IMAGE_SET_RECEIPT_VERSION_V1 = "StoryboardImageSetReceipt.v1"
STORYBOARD_CARD_VERSION_V1 = "StoryboardCard.v1"
STORYBOARD_SCENE_VERSION_V1 = "StoryboardScene.v1"
STORYBOARD_SCENE_VIDEO_ARTIFACT_REF_VERSION_V1 = "StoryboardSceneVideoArtifactRef.v1"
STORYBOARD_SCENE_VIDEO_RECEIPT_VERSION_V1 = "StoryboardSceneVideoReceipt.v1"
STORYBOARD_BEAT_SCENE_VIDEO_PROJECTION_VERSION_V1 = (
    "StoryboardBeatSceneVideoProjection.v1"
)
STORYBOARD_SCENE_VIDEO_SET_RECEIPT_VERSION_V1 = "StoryboardSceneVideoSetReceipt.v1"
STORYBOARD_SCENE_VIDEO_SET_SUMMARY_VERSION_V1 = "StoryboardSceneVideoSetSummary.v1"
STORYBOARD_BEAT_SCENE_PROJECTION_SUMMARY_VERSION_V1 = (
    "StoryboardBeatSceneProjectionSummary.v1"
)
STORYBOARD_BEAT_CAPTION_VERSION_V1 = "StoryboardBeatCaption.v1"
STORYBOARD_SCENE_FAN_IN_MANIFEST_VERSION_V1 = "StoryboardSceneFanInManifest.v1"
STORYBOARD_SCENE_VIDEO_REQUEST_VERSION_V1 = "StoryboardSceneVideoRequest.v1"
REELS_FACTORY_RECEIPT_VERSION_V3 = "ReelsFactoryReceipt.v3"
REELS_FACTORY_COMPLETION_SUMMARY_VERSION_V3 = "ReelsFactoryCompletionSummary.v3"
REELS_FACTORY_PROGRESS_RECEIPT_VERSION_V3 = "ReelsFactoryProgressReceipt.v3"
REELS_FACTORY_FAILURE_RECEIPT_VERSION_V3 = "ReelsFactoryFailureReceipt.v3"
FACTORY_COST_PROFILE_VERSION_V1 = "FactoryCostProfile.v1"
STORYBOARD_DRAFT_VERSION_V1 = "StoryboardDraft.v1"
STORYBOARD_APPROVAL_RECEIPT_VERSION_V1 = "StoryboardApprovalReceipt.v1"
STORYBOARD_EXECUTION_MANIFEST_VERSION_V1 = "StoryboardExecutionManifest.v1"
FACTORY_PAID_BUDGET_AUTHORITY_VERSION_V2 = "FactoryPaidBudgetAuthority.v2"
FACTORY_PAID_BUDGET_APPROVAL_RECEIPT_VERSION_V2 = "FactoryPaidBudgetApprovalReceipt.v2"

STORYBOARD_CONTRACT_VERSIONS_V1 = {
    "image_artifact_ref": STORYBOARD_IMAGE_ARTIFACT_REF_VERSION_V1,
    "athena_frame_plan_receipt": ATHENA_FRAME_PLAN_RECEIPT_VERSION_V1,
    "image_provider_request": STORYBOARD_IMAGE_PROVIDER_REQUEST_VERSION_V1,
    "image_provider_receipt": STORYBOARD_IMAGE_PROVIDER_RECEIPT_VERSION_V1,
    "paid_operation_historical_evidence": (
        FACTORY_PAID_OPERATION_HISTORICAL_EVIDENCE_VERSION_V2
    ),
    "image_set_receipt": STORYBOARD_IMAGE_SET_RECEIPT_VERSION_V1,
    "card": STORYBOARD_CARD_VERSION_V1,
    "scene": STORYBOARD_SCENE_VERSION_V1,
    "scene_video_artifact_ref": STORYBOARD_SCENE_VIDEO_ARTIFACT_REF_VERSION_V1,
    "scene_video_receipt": STORYBOARD_SCENE_VIDEO_RECEIPT_VERSION_V1,
    "beat_scene_video_projection": (STORYBOARD_BEAT_SCENE_VIDEO_PROJECTION_VERSION_V1),
    "scene_video_set_receipt": STORYBOARD_SCENE_VIDEO_SET_RECEIPT_VERSION_V1,
    "scene_video_set_summary": STORYBOARD_SCENE_VIDEO_SET_SUMMARY_VERSION_V1,
    "beat_scene_projection_summary": (
        STORYBOARD_BEAT_SCENE_PROJECTION_SUMMARY_VERSION_V1
    ),
    "beat_caption": STORYBOARD_BEAT_CAPTION_VERSION_V1,
    "scene_fan_in_manifest": STORYBOARD_SCENE_FAN_IN_MANIFEST_VERSION_V1,
    "scene_video_request": STORYBOARD_SCENE_VIDEO_REQUEST_VERSION_V1,
    "reels_factory_receipt": REELS_FACTORY_RECEIPT_VERSION_V3,
    "reels_factory_completion_summary": REELS_FACTORY_COMPLETION_SUMMARY_VERSION_V3,
    "reels_factory_progress_receipt": REELS_FACTORY_PROGRESS_RECEIPT_VERSION_V3,
    "reels_factory_failure_receipt": REELS_FACTORY_FAILURE_RECEIPT_VERSION_V3,
    "factory_cost_profile": FACTORY_COST_PROFILE_VERSION_V1,
    "draft": STORYBOARD_DRAFT_VERSION_V1,
    "approval_receipt": STORYBOARD_APPROVAL_RECEIPT_VERSION_V1,
    "execution_manifest": STORYBOARD_EXECUTION_MANIFEST_VERSION_V1,
    "paid_budget_authority": FACTORY_PAID_BUDGET_AUTHORITY_VERSION_V2,
    "paid_budget_approval_receipt": (FACTORY_PAID_BUDGET_APPROVAL_RECEIPT_VERSION_V2),
}

_JSON_SAFE_INTEGER_MAX = 9_007_199_254_740_991
_STORYBOARD_BEAT_COUNT = 16
STORYBOARD_SCENE_VIDEO_PROVIDER_PROMPT_MAX_CHARS_V1 = 2_500


StoryboardBeatIndex = Annotated[int, Field(ge=0, le=15)]
PositiveSafeInt = Annotated[int, Field(gt=0, le=_JSON_SAFE_INTEGER_MAX)]
PositiveDimension = Annotated[int, Field(gt=0, le=65_535)]
BasisPoints = Annotated[int, Field(ge=0, le=10_000)]
RevisionInt = Annotated[int, Field(ge=1, le=_JSON_SAFE_INTEGER_MAX)]
StoryboardSceneCount = Annotated[int, Field(ge=1, le=16)]
CurrencyCode = Annotated[str, StringConstraints(pattern=r"^[A-Z]{3}$")]
SceneId = Annotated[
    str,
    StringConstraints(
        min_length=1,
        max_length=80,
        pattern=r"^[a-z0-9](?:[a-z0-9._-]{0,79})$",
    ),
]
ArtifactId = Annotated[
    str,
    StringConstraints(max_length=240),
    AfterValidator(_non_blank_limited),
]
VoiceText = Annotated[
    str,
    StringConstraints(max_length=2_000),
    AfterValidator(_non_blank_limited),
]
ScriptText = Annotated[
    str,
    StringConstraints(max_length=2_000),
    AfterValidator(_non_blank_limited),
]
CaptionText = Annotated[str, StringConstraints(max_length=2_000)]
PromptOverride = Annotated[
    str,
    StringConstraints(max_length=4_000),
    AfterValidator(_non_blank_limited),
]
MotionNote = Annotated[
    str,
    StringConstraints(max_length=2_000),
    AfterValidator(_non_blank_limited),
]
StoryboardBeatDurationMs = Annotated[
    int,
    Field(strict=True, ge=1_000, le=15_000),
]
StoryboardProviderDurationMs = Annotated[
    int,
    Field(strict=True, ge=4_000, le=30_000),
]
StoryboardSceneDurationMs = Annotated[
    int,
    Field(strict=True, ge=1_000, le=30_000),
]
ImageMime = Literal["image/png", "image/jpeg", "image/webp"]
StoryboardCropMode = Literal["cover", "contain"]
FactoryPaidBudgetPurposeV2 = Literal[
    "storyboard_draft",
    "storyboard_regen",
    "final_production",
]


class FactoryPaidBudgetApprovalResolverV2(Protocol):
    """Durable check proving a structurally valid V2 receipt is still current."""

    def is_current_approval(
        self,
        *,
        receipt_id: str,
        receipt_digest: str,
        workspace_id: str,
        run_id: str,
        factory_revision: int,
        state_revision: int,
        policy_version: str,
        approval_subject_digest: str,
        approver_account_id: str,
        cost_profile_digest: str,
        pricing_policy_revision: int,
        purpose: str,
        plan_digest: str | None,
        storyboard_draft_digest: str | None,
        storyboard_approval_receipt_digest: str | None,
        storyboard_scene_count: int | None,
        image_source_beat_indices: tuple[int, ...],
    ) -> bool: ...


class FactoryPaidOperationEvidenceResolverV2(Protocol):
    """Server-only proof that one historical paid claim completed durably."""

    def is_verified_completed_operation(
        self,
        *,
        evidence_id: str,
        evidence_digest: str,
        workspace_id: str,
        run_id: str,
        factory_revision: int,
        purpose: str,
        operation: str,
        source_index: int | None,
        paid_budget_authority_digest: str,
        cost_profile_digest: str,
        pricing_policy_revision: int,
        provider: str,
        model: str,
        operation_key: str,
        execution_request_digest: str,
        provider_operation_id: str,
        provider_binding_receipt_digest: str,
        provider_result_receipt_id: str,
        provider_result_receipt_digest: str,
        provider_result_output_digest: str,
        provider_result_recorded_at_utc: str,
        completed_claim_output_digest: str,
        reserved_at_utc: str,
        completed_at_utc: str,
    ) -> bool: ...






StoryboardImageReferenceSnapshotV1 = _native_storyboard_model(sys.modules[__name__], "StoryboardImageReferenceSnapshotV1")


StoryboardImagePlannedReferenceV1 = _native_storyboard_model(sys.modules[__name__], "StoryboardImagePlannedReferenceV1")


StoryboardImageFramePlanV1 = _native_storyboard_model(sys.modules[__name__], "StoryboardImageFramePlanV1")


AthenaFramePlanReceiptV1 = _native_storyboard_model(sys.modules[__name__], "AthenaFramePlanReceiptV1")


StoryboardImageProviderRequestV1 = _native_storyboard_model(sys.modules[__name__], "StoryboardImageProviderRequestV1")


_install_authority_capability(sys.modules[__name__], "VerifiedStoryboardImageProviderRequestV1")


StoryboardImageProviderReceiptV1 = _native_storyboard_model(sys.modules[__name__], "StoryboardImageProviderReceiptV1")


StoryboardImageArtifactRefV1 = _native_storyboard_model(sys.modules[__name__], "StoryboardImageArtifactRefV1")


StoryboardSelectedArtifactV1 = _native_storyboard_model(sys.modules[__name__], "StoryboardSelectedArtifactV1")


StoryboardImageSetReceiptV1 = _native_storyboard_model(sys.modules[__name__], "StoryboardImageSetReceiptV1")


StoryboardCardV1 = _native_storyboard_model(sys.modules[__name__], "StoryboardCardV1")


StoryboardSceneV1 = _native_storyboard_model(sys.modules[__name__], "StoryboardSceneV1")


StoryboardSceneVideoAnchorV1 = _native_storyboard_model(sys.modules[__name__], "StoryboardSceneVideoAnchorV1")


StoryboardSceneVideoRequestV1 = _native_storyboard_model(sys.modules[__name__], "StoryboardSceneVideoRequestV1")


_install_authority_capability(sys.modules[__name__], "VerifiedStoryboardSceneVideoRequestV1")






StoryboardSceneVideoArtifactRefV1 = _native_storyboard_model(sys.modules[__name__], "StoryboardSceneVideoArtifactRefV1")


StoryboardSceneVideoReceiptV1 = _native_storyboard_model(sys.modules[__name__], "StoryboardSceneVideoReceiptV1")


StoryboardBeatSceneVideoProjectionV1 = _native_storyboard_model(sys.modules[__name__], "StoryboardBeatSceneVideoProjectionV1")


StoryboardSceneVideoSetReceiptV1 = _native_storyboard_model(sys.modules[__name__], "StoryboardSceneVideoSetReceiptV1")


StoryboardBeatSceneProjectionSummaryV1 = _native_storyboard_model(sys.modules[__name__], "StoryboardBeatSceneProjectionSummaryV1")


StoryboardSceneVideoSetSummaryV1 = _native_storyboard_model(sys.modules[__name__], "StoryboardSceneVideoSetSummaryV1")


StoryboardBeatCaptionV1 = _native_storyboard_model(sys.modules[__name__], "StoryboardBeatCaptionV1")


StoryboardSceneFanInManifestV1 = _native_storyboard_model(sys.modules[__name__], "StoryboardSceneFanInManifestV1")


ReelsFactoryReceiptV3 = _native_storyboard_model(sys.modules[__name__], "ReelsFactoryReceiptV3")


ReelsFactoryCompletionSummaryV3 = _native_storyboard_model(sys.modules[__name__], "ReelsFactoryCompletionSummaryV3")




StoryboardDraftV1 = _native_storyboard_model(sys.modules[__name__], "StoryboardDraftV1")


StoryboardApprovalReceiptV1 = _native_storyboard_model(sys.modules[__name__], "StoryboardApprovalReceiptV1")


FactoryPaidCallCardinalityV2 = _native_storyboard_model(sys.modules[__name__], "FactoryPaidCallCardinalityV2")






FactoryPaidBudgetAuthorityV2 = _native_storyboard_model(sys.modules[__name__], "FactoryPaidBudgetAuthorityV2")


_install_authority_capability(sys.modules[__name__], "VerifiedFactoryPaidBudgetAuthorityV2")

FactoryPaidBudgetApprovalReceiptV2 = _native_storyboard_model(sys.modules[__name__], "FactoryPaidBudgetApprovalReceiptV2")


FactoryCostOperationV1 = _native_storyboard_model(sys.modules[__name__], "FactoryCostOperationV1")


_FACTORY_COST_OPERATION_POLICY_V1: dict[
    str,
    tuple[str, tuple[str, ...], str, int, int],
] = {
    "script": ("openai", ("gpt-5.6-sol",), "call", 2_000_000, 1),
    "image": ("seedream", ("seedream-5-pro",), "call", 1_000_000, 1),
    "video": (
        "piapi",
        ("seedance-2.5",),
        "second",
        350_000,
        30,
    ),
    "voice": ("typecast", ("ssfm-v30",), "character", 90, 200),
    "render": (
        "modal",
        ("hephaestus-final-render-v2",),
        "call",
        2_000_000,
        1,
    ),
}


FactoryCostOperationsV1 = _native_storyboard_model(sys.modules[__name__], "FactoryCostOperationsV1")


FactoryStoryboardDraftCostPolicyV1 = _native_storyboard_model(sys.modules[__name__], "FactoryStoryboardDraftCostPolicyV1")


FactoryStoryboardRegenCostPolicyV1 = _native_storyboard_model(sys.modules[__name__], "FactoryStoryboardRegenCostPolicyV1")


FactoryFinalProductionCostPolicyV1 = _native_storyboard_model(sys.modules[__name__], "FactoryFinalProductionCostPolicyV1")


FactoryCostPurposePoliciesV1 = _native_storyboard_model(sys.modules[__name__], "FactoryCostPurposePoliciesV1")


FactoryCostProfileV1 = _native_storyboard_model(sys.modules[__name__], "FactoryCostProfileV1")


FactoryPaidBudgetResolutionV2 = _native_storyboard_model(sys.modules[__name__], "FactoryPaidBudgetResolutionV2")


FactoryPaidOperationHistoricalEvidenceV2 = _native_storyboard_model(sys.modules[__name__], "FactoryPaidOperationHistoricalEvidenceV2")


_install_authority_capability(sys.modules[__name__], "VerifiedFactoryPaidOperationHistoricalEvidenceV2")












ReelsFactoryProviderAttemptsV3 = _native_storyboard_model(sys.modules[__name__], "ReelsFactoryProviderAttemptsV3")


ReelsFactoryProviderReplaysV3 = _native_storyboard_model(sys.modules[__name__], "ReelsFactoryProviderReplaysV3")


ReelsFactoryProgressStageV3 = Literal["script", "image", "video", "voice", "render"]
ReelsFactoryFailureStageV3 = Literal[
    "authority",
    "script",
    "project_script",
    "plan",
    "project_plan",
    "scheduler",
    "image",
    "video",
    "voice",
    "render",
]


_PROGRESS_STAGES_BY_PURPOSE_V3: dict[str, frozenset[str]] = {
    "storyboard_draft": frozenset({"script", "image", "voice"}),
    "storyboard_regen": frozenset({"image"}),
    "final_production": frozenset({"video", "render"}),
}
_FAILURE_STAGES_BY_PURPOSE_V3: dict[str, frozenset[str]] = {
    "storyboard_draft": frozenset(
        {
            "authority",
            "script",
            "project_script",
            "plan",
            "project_plan",
            "scheduler",
            "image",
        }
    ),
    "storyboard_regen": frozenset({"authority", "scheduler", "image"}),
    "final_production": frozenset({"authority", "scheduler", "video", "render"}),
}








ReelsFactoryProgressReceiptV3 = _native_storyboard_model(sys.modules[__name__], "ReelsFactoryProgressReceiptV3")


ReelsFactoryFailureReceiptV3 = _native_storyboard_model(sys.modules[__name__], "ReelsFactoryFailureReceiptV3")


StoryboardExecutionManifestV1 = _native_storyboard_model(sys.modules[__name__], "StoryboardExecutionManifestV1")


__all__ = [
    "ATHENA_FRAME_PLAN_RECEIPT_VERSION_V1",
    "STORYBOARD_IMAGE_ARTIFACT_REF_VERSION_V1",
    "STORYBOARD_IMAGE_PROVIDER_REQUEST_VERSION_V1",
    "STORYBOARD_IMAGE_PROVIDER_RECEIPT_VERSION_V1",
    "FACTORY_PAID_OPERATION_HISTORICAL_EVIDENCE_VERSION_V2",
    "STORYBOARD_IMAGE_SET_RECEIPT_VERSION_V1",
    "STORYBOARD_CARD_VERSION_V1",
    "STORYBOARD_SCENE_VERSION_V1",
    "STORYBOARD_SCENE_VIDEO_ARTIFACT_REF_VERSION_V1",
    "STORYBOARD_SCENE_VIDEO_RECEIPT_VERSION_V1",
    "STORYBOARD_BEAT_SCENE_VIDEO_PROJECTION_VERSION_V1",
    "STORYBOARD_SCENE_VIDEO_SET_RECEIPT_VERSION_V1",
    "STORYBOARD_SCENE_VIDEO_SET_SUMMARY_VERSION_V1",
    "STORYBOARD_BEAT_SCENE_PROJECTION_SUMMARY_VERSION_V1",
    "STORYBOARD_BEAT_CAPTION_VERSION_V1",
    "STORYBOARD_SCENE_FAN_IN_MANIFEST_VERSION_V1",
    "STORYBOARD_SCENE_VIDEO_REQUEST_VERSION_V1",
    "REELS_FACTORY_RECEIPT_VERSION_V3",
    "REELS_FACTORY_COMPLETION_SUMMARY_VERSION_V3",
    "REELS_FACTORY_PROGRESS_RECEIPT_VERSION_V3",
    "REELS_FACTORY_FAILURE_RECEIPT_VERSION_V3",
    "FACTORY_COST_PROFILE_VERSION_V1",
    "STORYBOARD_SCENE_VIDEO_PROVIDER_PROMPT_MAX_CHARS_V1",
    "STORYBOARD_DRAFT_VERSION_V1",
    "STORYBOARD_APPROVAL_RECEIPT_VERSION_V1",
    "STORYBOARD_EXECUTION_MANIFEST_VERSION_V1",
    "FACTORY_PAID_BUDGET_AUTHORITY_VERSION_V2",
    "FACTORY_PAID_BUDGET_APPROVAL_RECEIPT_VERSION_V2",
    "STORYBOARD_CONTRACT_VERSIONS_V1",
    "StoryboardCropMode",
    "FactoryPaidBudgetPurposeV2",
    "StoryboardImageReferenceSnapshotV1",
    "StoryboardImagePlannedReferenceV1",
    "StoryboardImageFramePlanV1",
    "AthenaFramePlanReceiptV1",
    "StoryboardImageProviderRequestV1",
    "VerifiedStoryboardImageProviderRequestV1",
    "StoryboardImageProviderReceiptV1",
    "StoryboardImageArtifactRefV1",
    "StoryboardSelectedArtifactV1",
    "StoryboardImageSetReceiptV1",
    "StoryboardCardV1",
    "StoryboardSceneV1",
    "StoryboardSceneVideoAnchorV1",
    "StoryboardSceneVideoRequestV1",
    "VerifiedStoryboardSceneVideoRequestV1",
    "StoryboardSceneVideoArtifactRefV1",
    "StoryboardSceneVideoReceiptV1",
    "StoryboardBeatSceneVideoProjectionV1",
    "StoryboardSceneVideoSetReceiptV1",
    "StoryboardBeatSceneProjectionSummaryV1",
    "StoryboardSceneVideoSetSummaryV1",
    "StoryboardBeatCaptionV1",
    "StoryboardSceneFanInManifestV1",
    "ReelsFactoryReceiptV3",
    "ReelsFactoryCompletionSummaryV3",
    "StoryboardDraftV1",
    "StoryboardApprovalReceiptV1",
    "FactoryPaidCallCardinalityV2",
    "FactoryPaidBudgetAuthorityV2",
    "FactoryPaidBudgetApprovalResolverV2",
    "FactoryPaidOperationEvidenceResolverV2",
    "FactoryPaidBudgetApprovalReceiptV2",
    "VerifiedFactoryPaidBudgetAuthorityV2",
    "FactoryCostOperationV1",
    "FactoryCostOperationsV1",
    "FactoryStoryboardDraftCostPolicyV1",
    "FactoryStoryboardRegenCostPolicyV1",
    "FactoryFinalProductionCostPolicyV1",
    "FactoryCostPurposePoliciesV1",
    "FactoryCostProfileV1",
    "FactoryPaidBudgetResolutionV2",
    "FactoryPaidOperationHistoricalEvidenceV2",
    "VerifiedFactoryPaidOperationHistoricalEvidenceV2",
    "ReelsFactoryProviderAttemptsV3",
    "ReelsFactoryProviderReplaysV3",
    "ReelsFactoryProgressReceiptV3",
    "ReelsFactoryFailureReceiptV3",
    "StoryboardExecutionManifestV1",
    "derive_storyboard_image_artifact_digest_v1",
    "derive_athena_frame_plan_receipt_digest_v1",
    "derive_storyboard_image_generation_nonce_v1",
    "derive_storyboard_image_operation_key_v1",
    "derive_storyboard_image_provider_request_digest_v1",
    "derive_storyboard_image_expected_artifact_id_v1",
    "derive_storyboard_image_expected_storage_key_v1",
    "derive_storyboard_image_provider_execution_request_digest_v1",
    "derive_storyboard_image_provider_idempotency_key_v1",
    "derive_storyboard_image_provider_receipt_digest_v1",
    "derive_factory_paid_operation_claim_output_digest_v2",
    "derive_factory_paid_operation_historical_evidence_digest_v2",
    "require_verified_factory_paid_operation_historical_evidence_v2",
    "require_verified_storyboard_image_provider_request_v1",
    "derive_storyboard_image_set_receipt_digest_v1",
    "derive_storyboard_beat_identity_digest_v1",
    "derive_storyboard_card_digest_v1",
    "derive_storyboard_scene_digest_v1",
    "derive_storyboard_scenes_v1",
    "derive_storyboard_scene_video_artifact_digest_v1",
    "derive_storyboard_scene_video_operation_key_v1",
    "derive_storyboard_scene_video_request_digest_v1",
    "derive_storyboard_scene_video_execution_request_digest_v1",
    "derive_storyboard_scene_video_idempotency_key_v1",
    "derive_storyboard_scene_video_provider_prompt_v1",
    "require_verified_storyboard_scene_video_request_v1",
    "derive_storyboard_scene_video_receipt_digest_v1",
    "derive_storyboard_beat_scene_video_projection_digest_v1",
    "derive_storyboard_scene_video_set_receipt_digest_v1",
    "derive_storyboard_beat_scene_projection_summary_digest_v1",
    "derive_storyboard_scene_video_set_summary_digest_v1",
    "derive_storyboard_beat_caption_digest_v1",
    "derive_storyboard_caption_set_digest_v1",
    "derive_storyboard_scene_fan_in_manifest_digest_v1",
    "derive_reels_factory_receipt_digest_v3",
    "derive_reels_factory_completion_summary_digest_v3",
    "derive_reels_factory_progress_receipt_digest_v3",
    "derive_reels_factory_failure_receipt_digest_v3",
    "derive_storyboard_draft_digest_v1",
    "derive_storyboard_approval_receipt_digest_v1",
    "derive_storyboard_execution_manifest_digest_v1",
    "factory_paid_call_cardinality_v2",
    "derive_factory_paid_budget_approval_subject_digest_v2",
    "derive_factory_paid_budget_idempotency_key_v2",
    "derive_factory_paid_budget_authority_digest_v2",
    "derive_factory_paid_budget_approval_receipt_digest_v2",
    "derive_factory_cost_profile_digest_v1",
]
