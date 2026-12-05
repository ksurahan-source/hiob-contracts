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


class StoryboardImageSetReceiptV1(BaseModel):
    """Complete Phase-A proof: exactly sixteen unique stills for beats 0..15."""

    model_config = _FROZEN_STRICT

    contract_version: Literal["StoryboardImageSetReceipt.v1"]
    receipt_id: NonBlankStr
    workspace_id: UuidStr
    run_id: UuidStr
    factory_revision: NonNegativeInt
    plan_digest: DigestStr
    paid_budget_authority_digest: DigestStr
    paid_source_beat_indices: tuple[StoryboardBeatIndex, ...] = Field(
        min_length=1,
        max_length=16,
    )
    previous_image_set_receipt_digest: DigestStr | None
    expected_image_count: Literal[16]
    images: tuple[StoryboardImageArtifactRefV1, ...] = Field(
        min_length=16,
        max_length=16,
    )
    provider_receipts: tuple[StoryboardImageProviderReceiptV1, ...] = Field(
        min_length=16,
        max_length=16,
    )
    completed_at_utc: UtcTimestamp
    receipt_digest: DigestStr

    @field_validator(
        "paid_source_beat_indices",
        "images",
        "provider_receipts",
        mode="before",
    )
    @classmethod
    def _images_tuple(cls, value: Any) -> Any:
        return tuple(value) if isinstance(value, list) else value

    @model_validator(mode="after")
    def _bind_complete_unique_set(self) -> "StoryboardImageSetReceiptV1":
        self._bind_complete_image_order()
        self._bind_unique_image_fields()
        self._bind_complete_provider_receipts()
        current_receipts, current_purpose = self._current_authority_receipts()
        self._bind_current_authority_sources(current_receipts)
        self._bind_image_set_lineage(current_receipts, current_purpose)
        self._bind_image_set_completion()
        return self

    def _bind_complete_image_order(self) -> None:
        if [image.source_beat_index for image in self.images] != list(
            range(_STORYBOARD_BEAT_COUNT)
        ):
            raise ValueError("images must cover source beats exactly 0..15 in order")

    def _bind_unique_image_fields(self) -> None:
        unique_fields = (
            "artifact_id",
            "storage_key",
            "provider_receipt_digest",
            "generation_nonce",
        )
        for field in unique_fields:
            values = [getattr(image, field) for image in self.images]
            if len(values) != len(set(values)):
                raise ValueError(f"image {field} values must be unique")

    def _bind_complete_provider_receipts(self) -> None:
        receipt_sources = [
            receipt.request.source_beat_index for receipt in self.provider_receipts
        ]
        if receipt_sources != list(range(_STORYBOARD_BEAT_COUNT)):
            raise ValueError(
                "provider receipts must cover source beats exactly 0..15 in order"
            )
        execution_fields = {
            "provider_task_id": [
                receipt.provider_task_id for receipt in self.provider_receipts
            ],
            "receipt_digest": [
                receipt.receipt_digest for receipt in self.provider_receipts
            ],
            "operation_key": [
                receipt.request.operation_key for receipt in self.provider_receipts
            ],
            "request_digest": [
                receipt.request.request_digest for receipt in self.provider_receipts
            ],
            "execution_request_digest": [
                receipt.request.execution_request_digest
                for receipt in self.provider_receipts
            ],
            "idempotency_key": [
                receipt.request.idempotency_key for receipt in self.provider_receipts
            ],
            "generation_nonce": [
                receipt.request.generation_nonce for receipt in self.provider_receipts
            ],
            "artifact_id": [receipt.artifact_id for receipt in self.provider_receipts],
            "storage_key": [receipt.storage_key for receipt in self.provider_receipts],
        }
        for field, values in execution_fields.items():
            if len(values) != len(set(values)):
                raise ValueError(f"provider receipt {field} values must be unique")
        for image, receipt in zip(
            self.images,
            self.provider_receipts,
            strict=True,
        ):
            self._bind_image_provider_projection(image, receipt)

    def _bind_image_provider_projection(
        self,
        image: StoryboardImageArtifactRefV1,
        receipt: StoryboardImageProviderReceiptV1,
    ) -> None:
        request = receipt.request
        if (
            image.source_beat_index != request.source_beat_index
            or image.artifact_id != receipt.artifact_id
            or image.storage_key != receipt.storage_key
            or image.sha256 != receipt.sha256
            or image.mime != receipt.mime
            or image.width != receipt.width
            or image.height != receipt.height
            or image.provider_receipt_digest != receipt.receipt_digest
            or image.frame_plan_digest != request.frame_plan.plan_digest
            or image.generation_nonce != request.generation_nonce
            or request.workspace_id != self.workspace_id
            or request.run_id != self.run_id
            or request.factory_revision != self.factory_revision
            or request.plan_digest != self.plan_digest
        ):
            raise ValueError("image does not match provider receipt projection")

    def _current_authority_receipts(
        self,
    ) -> tuple[tuple[StoryboardImageProviderReceiptV1, ...], str]:
        current_receipts = [
            receipt
            for receipt in self.provider_receipts
            if receipt.request.paid_budget_authority_digest
            == self.paid_budget_authority_digest
        ]
        current_purposes = {receipt.request.purpose for receipt in current_receipts}
        if not current_receipts or len(current_purposes) != 1:
            raise ValueError("image set current paid authority output is ambiguous")
        current_purpose = next(iter(current_purposes))
        return tuple(current_receipts), current_purpose

    def _bind_current_authority_sources(
        self,
        current_receipts: tuple[StoryboardImageProviderReceiptV1, ...],
    ) -> None:
        current_sources = tuple(
            receipt.request.source_beat_index for receipt in current_receipts
        )
        if current_sources != self.paid_source_beat_indices:
            raise ValueError(
                "paid_source_beat_indices must equal current authority receipts"
            )

    def _bind_image_set_lineage(
        self,
        current_receipts: tuple[StoryboardImageProviderReceiptV1, ...],
        current_purpose: str,
    ) -> None:
        if current_purpose == "storyboard_draft" and len(current_receipts) != 16:
            raise ValueError(
                "storyboard_draft image set requires all 16 current authority receipts"
            )
        if current_purpose == "storyboard_draft" and (
            self.paid_source_beat_indices != tuple(range(16))
            or self.previous_image_set_receipt_digest is not None
        ):
            raise ValueError("initial image set cannot carry prior regen lineage")
        if current_purpose == "storyboard_regen" and (
            self.previous_image_set_receipt_digest is None
            or tuple(sorted(self.paid_source_beat_indices))
            != self.paid_source_beat_indices
            or len(set(self.paid_source_beat_indices))
            != len(self.paid_source_beat_indices)
        ):
            raise ValueError(
                "regen image set requires exact prior lineage and paid subset"
            )
        if current_purpose == "storyboard_regen" and any(
            receipt.request.purpose != "storyboard_regen"
            for receipt in current_receipts
        ):
            raise ValueError("regen image set contains mismatched current receipts")

    def _bind_image_set_completion(self) -> None:
        if _parse_utc(self.completed_at_utc) < max(
            _parse_utc(receipt.completed_at_utc) for receipt in self.provider_receipts
        ):
            raise ValueError("completed_at_utc precedes a provider receipt")

        if self.receipt_digest != derive_storyboard_image_set_receipt_digest_v1(self):
            raise ValueError("receipt_digest does not match storyboard image set")

    def binds_paid_operations(
        self,
        authority: object,
        operation_proofs: tuple[object, ...],
        *,
        previous_image_set: "StoryboardImageSetReceiptV1 | None" = None,
    ) -> bool:
        """Bind only live call capabilities or resolver-verified completed claims."""

        resolution = _resolve_terminal_paid_budget_resolution_v2(
            authority,
            operation_proofs,
        )
        if resolution is None:
            return False
        paid_authority = resolution.paid_budget_authority
        if not self._binds_paid_image_authority(paid_authority, operation_proofs):
            return False
        if not self._binds_paid_image_lineage(paid_authority, previous_image_set):
            return False
        if not self._binds_paid_image_receipts(paid_authority, operation_proofs):
            return False
        if paid_authority.purpose == "storyboard_draft":
            return self._binds_all_initial_image_receipts(paid_authority)
        return self._binds_unchanged_regen_images(previous_image_set)

    def _binds_paid_image_authority(
        self,
        paid_authority: FactoryPaidBudgetAuthorityV2,
        operation_proofs: tuple[object, ...],
    ) -> bool:
        return (
            paid_authority.purpose in {"storyboard_draft", "storyboard_regen"}
            and paid_authority.workspace_id == self.workspace_id
            and paid_authority.run_id == self.run_id
            and paid_authority.factory_revision == self.factory_revision
            and paid_authority.authority_digest == self.paid_budget_authority_digest
            and paid_authority.image_source_beat_indices
            == self.paid_source_beat_indices
            and len(operation_proofs) == len(self.paid_source_beat_indices)
        )

    def _binds_paid_image_lineage(
        self,
        paid_authority: FactoryPaidBudgetAuthorityV2,
        previous_image_set: "StoryboardImageSetReceiptV1 | None",
    ) -> bool:
        if paid_authority.purpose == "storyboard_draft":
            return not (
                paid_authority.plan_digest is not None
                or previous_image_set is not None
                or self.previous_image_set_receipt_digest is not None
                or self.paid_source_beat_indices != tuple(range(16))
            )
        if previous_image_set is None:
            return False
        return (
            paid_authority.plan_digest == self.plan_digest
            and self.previous_image_set_receipt_digest
            == previous_image_set.receipt_digest
            and previous_image_set.workspace_id == self.workspace_id
            and previous_image_set.run_id == self.run_id
            and previous_image_set.factory_revision == self.factory_revision
            and previous_image_set.plan_digest == self.plan_digest
        )

    def _binds_paid_image_receipts(
        self,
        paid_authority: FactoryPaidBudgetAuthorityV2,
        operation_proofs: tuple[object, ...],
    ) -> bool:
        receipt_by_source = {
            receipt.request.source_beat_index: receipt
            for receipt in self.provider_receipts
        }
        for source, proof in zip(
            self.paid_source_beat_indices,
            operation_proofs,
            strict=True,
        ):
            receipt = receipt_by_source[source]
            if (
                receipt.request.paid_budget_authority_digest
                != paid_authority.authority_digest
                or receipt.request.purpose != paid_authority.purpose
                or not _image_receipt_binds_operation_proof_v2(receipt, proof)
            ):
                return False
        return True

    def _binds_all_initial_image_receipts(
        self,
        paid_authority: FactoryPaidBudgetAuthorityV2,
    ) -> bool:
        return all(
            receipt.request.paid_budget_authority_digest
            == paid_authority.authority_digest
            and receipt.request.purpose == "storyboard_draft"
            for receipt in self.provider_receipts
        )

    def _binds_unchanged_regen_images(
        self,
        previous_image_set: "StoryboardImageSetReceiptV1",
    ) -> bool:
        paid_sources = set(self.paid_source_beat_indices)
        for source in set(range(16)) - paid_sources:
            if (
                self.images[source] != previous_image_set.images[source]
                or self.provider_receipts[source]
                != previous_image_set.provider_receipts[source]
            ):
                return False
        return True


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
