#[allow(unused_imports)]
use pyo3::prelude::*;

#[cfg(any(
    test,
    feature = "package_hiob_contracts",
    feature = "package_hiob_contracts_factory",
    feature = "package_hiob_contracts_planets",
    feature = "package_hiob_contracts_planets_ares"
))]
pub mod package;

#[cfg(any(test, feature = "url_policy", feature = "identity_qa_fields"))]
pub mod boundaries;
#[cfg(any(test, feature = "brand"))]
pub mod brand;
#[cfg(any(
    test,
    feature = "render_persistence_v1",
    feature = "character_lock_v1",
    feature = "ares_v3_make_context_v1",
    feature = "voice_spec_v1",
    feature = "accepted_identity_receipt_v1",
    feature = "parzifal_voice_envelope_v1",
    feature = "reel_metric",
    feature = "defect_signal",
    feature = "composition_snapshot",
    feature = "feedback_signal",
    feature = "audio_clip",
    feature = "visual_materialization",
    feature = "star_reels_view_v1",
    feature = "storyboard_wire",
    feature = "beat_coverage",
    feature = "ares_script_revision_v1",
    feature = "artemis_product_lock_v1",
    feature = "all_beat_video",
    feature = "overnight_first_customer_v2",
    feature = "factory_paid_budget_authority_v1",
    feature = "ares_create_script_v3",
    feature = "ares_create_script_v2",
    feature = "target_sheet",
    feature = "ares_create_story_v4",
    feature = "story_producer_seal_v4",
    feature = "script_generation_v1",
    feature = "ensemble_story_v1",
    feature = "edge_target_inputs",
    feature = "envelope_validation",
    feature = "parzifal_master_sheet",
    feature = "element_locks",
    feature = "story_script_review_v1",
    feature = "planet_envelopes",
    feature = "parzifal_identity_authority_v1",
    feature = "orpheus_voice_materialization_v1",
    feature = "planet_io",
    feature = "timeline_v2_payload",
    feature = "service_jwt",
    feature = "element_lock_v3",
    feature = "janus_story_product_record_v4",
    feature = "script_contract",
    feature = "beat_personas",
    feature = "shot_list",
    feature = "ares_script_input",
    feature = "ares_narration_document_v1",
    feature = "reels_factory_progress_v1",
    feature = "reels_factory_failure_v1",
    feature = "provenance",
    feature = "beat_plan",
    feature = "gate",
    feature = "parzifal_target_input",
    feature = "planet_output_builder",
    feature = "stage_receipt_builder",
    feature = "karma_edge",
    feature = "state",
    feature = "edge_registry",
    feature = "planet_output",
    feature = "stage_receipt",
    feature = "approval",
    feature = "degradation",
    feature = "lock_registry",
    feature = "janus_brief",
    feature = "cut_contract",
    feature = "locale_pack",
    feature = "decision_callable",
    feature = "six_realm",
    feature = "dossier_contract",
    feature = "media_artifact",
    feature = "klingvideo",
    feature = "heroine",
    feature = "execution_backend",
    feature = "defect_signal_provider",
    feature = "reel_kpi_provider"
))]
pub mod classes;
#[cfg(any(test, feature = "digest", feature = "overnight", feature = "identity"))]
pub mod digest;
#[cfg(any(test, feature = "execution_backend"))]
pub mod execution;
#[cfg(any(
    test,
    feature = "reel_metric",
    feature = "defect_signal",
    feature = "composition_snapshot",
    feature = "feedback_signal"
))]
pub mod feedback;
#[cfg(any(test, feature = "identity"))]
pub mod identity;
#[cfg(any(
    test,
    feature = "audio_clip",
    feature = "media_artifact",
    feature = "klingvideo",
    feature = "heroine"
))]
pub mod media;
#[cfg(any(
    test,
    feature = "render_persistence_v1",
    feature = "character_lock_v1",
    feature = "ares_v3_make_context_v1",
    feature = "voice_spec_v1",
    feature = "accepted_identity_receipt_v1",
    feature = "parzifal_voice_envelope_v1"
))]
pub mod models;
#[cfg(any(test, feature = "overnight"))]
pub mod overnight;
#[cfg(any(
    test,
    feature = "defect_signal_provider",
    feature = "reel_kpi_provider"
))]
pub mod providers;

#[cfg(feature = "digest")]
#[pymodule(name = "digest")]
fn populate_digest(module: &Bound<'_, PyModule>) -> PyResult<()> {
    digest::register(module)
}

#[cfg(feature = "identity")]
#[pymodule(name = "character_identity_v1")]
fn populate_identity(module: &Bound<'_, PyModule>) -> PyResult<()> {
    identity::register(module)
}

#[cfg(feature = "brand")]
#[pymodule(name = "brand_scope")]
fn populate_brand(module: &Bound<'_, PyModule>) -> PyResult<()> {
    brand::register(module)
}

#[cfg(feature = "overnight")]
#[pymodule(name = "overnight_first_customer_v1")]
fn populate_overnight(module: &Bound<'_, PyModule>) -> PyResult<()> {
    overnight::register(module)
}

#[cfg(feature = "execution_backend")]
#[pymodule(name = "execution_backend")]
fn populate_execution_backend(m: &Bound<'_, PyModule>) -> PyResult<()> {
    execution::register(m)
}

#[cfg(feature = "defect_signal_provider")]
#[pymodule(name = "defect_signal_provider")]
fn populate_defect_signal_provider(m: &Bound<'_, PyModule>) -> PyResult<()> {
    providers::defects(m)
}

#[cfg(feature = "reel_kpi_provider")]
#[pymodule(name = "reel_kpi_provider")]
fn populate_reel_kpi_provider(m: &Bound<'_, PyModule>) -> PyResult<()> {
    providers::kpis(m)
}

#[cfg(feature = "url_policy")]
#[pymodule(name = "url_policy")]
fn populate_url_policy(m: &Bound<'_, PyModule>) -> PyResult<()> {
    boundaries::urls(m)
}

#[cfg(feature = "identity_qa_fields")]
#[pymodule(name = "identity_qa_fields")]
fn populate_identity_qa_fields(m: &Bound<'_, PyModule>) -> PyResult<()> {
    boundaries::identity_qa(m)
}

#[cfg(feature = "audio_clip")]
#[pymodule(name = "audio_clip")]
fn populate_audio_clip(m: &Bound<'_, PyModule>) -> PyResult<()> {
    media::register(m)
}

#[cfg(feature = "media_artifact")]
#[pymodule(name = "media_artifact")]
fn populate_media_artifact(m: &Bound<'_, PyModule>) -> PyResult<()> {
    media::register(m)
}

#[cfg(feature = "heroine")]
#[pymodule(name = "heroine")]
fn populate_heroine(m: &Bound<'_, PyModule>) -> PyResult<()> {
    media::register(m)
}

#[cfg(feature = "klingvideo")]
#[pymodule(name = "klingvideo")]
fn populate_klingvideo(m: &Bound<'_, PyModule>) -> PyResult<()> {
    media::register(m)
}

#[cfg(feature = "reel_metric")]
#[pymodule(name = "reel_metric")]
fn populate_reel_metric(m: &Bound<'_, PyModule>) -> PyResult<()> {
    feedback::register(m)
}

#[cfg(feature = "defect_signal")]
#[pymodule(name = "defect_signal")]
fn populate_defect_signal(m: &Bound<'_, PyModule>) -> PyResult<()> {
    feedback::register(m)
}

#[cfg(feature = "composition_snapshot")]
#[pymodule(name = "composition_snapshot")]
fn populate_composition_snapshot(m: &Bound<'_, PyModule>) -> PyResult<()> {
    feedback::register(m)
}

#[cfg(feature = "feedback_signal")]
#[pymodule(name = "feedback_signal")]
fn populate_feedback_signal(m: &Bound<'_, PyModule>) -> PyResult<()> {
    feedback::register(m)
}

#[cfg(feature = "render_persistence_v1")]
#[pymodule(name = "render_persistence_v1")]
fn populate_render_persistence_v1(m: &Bound<'_, PyModule>) -> PyResult<()> {
    models::render(m)
}

#[cfg(feature = "accepted_identity_receipt_v1")]
#[pymodule(name = "accepted_identity_receipt_v1")]
fn populate_accepted_identity_receipt_v1(m: &Bound<'_, PyModule>) -> PyResult<()> {
    models::accepted(m)
}

#[cfg(feature = "parzifal_voice_envelope_v1")]
#[pymodule(name = "parzifal_voice_envelope_v1")]
fn populate_parzifal_voice_envelope_v1(m: &Bound<'_, PyModule>) -> PyResult<()> {
    models::voice(m)
}

#[cfg(feature = "package_hiob_contracts")]
#[pymodule(name = "hiob_contracts")]
fn populate_package_hiob_contracts(m: &Bound<'_, PyModule>) -> PyResult<()> {
    package::register(m, include_str!("schema/hiob_contracts_api.json"))
}

#[cfg(feature = "package_hiob_contracts_factory")]
#[pymodule(name = "factory")]
fn populate_package_hiob_contracts_factory(m: &Bound<'_, PyModule>) -> PyResult<()> {
    package::register(m, include_str!("schema/hiob_contracts_factory_api.json"))
}

#[cfg(feature = "package_hiob_contracts_planets")]
#[pymodule(name = "planets")]
fn populate_package_hiob_contracts_planets(m: &Bound<'_, PyModule>) -> PyResult<()> {
    package::register(m, include_str!("schema/hiob_contracts_planets_api.json"))
}

#[cfg(feature = "package_hiob_contracts_planets_ares")]
#[pymodule(name = "ares")]
fn populate_package_hiob_contracts_planets_ares(m: &Bound<'_, PyModule>) -> PyResult<()> {
    package::register(
        m,
        include_str!("schema/hiob_contracts_planets_ares_api.json"),
    )
}

#[cfg(feature = "character_lock_v1")]
#[pymodule(name = "character_lock_v1")]
fn populate_character_lock_v1(m: &Bound<'_, PyModule>) -> PyResult<()> {
    models::character(m)
}

#[cfg(feature = "ares_v3_make_context_v1")]
#[pymodule(name = "ares_v3_make_context_v1")]
fn populate_ares_v3_make_context_v1(m: &Bound<'_, PyModule>) -> PyResult<()> {
    models::make_context(m)
}

#[cfg(feature = "voice_spec_v1")]
#[pymodule(name = "voice_spec_v1")]
fn populate_voice_spec_v1(m: &Bound<'_, PyModule>) -> PyResult<()> {
    models::voice_spec(m)
}

#[cfg(any(
    test,
    feature = "janus_brief",
    feature = "cut_contract",
    feature = "locale_pack",
    feature = "decision_callable",
    feature = "six_realm",
    feature = "dossier_contract"
))]
pub mod briefs;

#[cfg(feature = "janus_brief")]
#[pymodule(name = "janus_brief")]
fn populate_janus_brief(m: &Bound<'_, PyModule>) -> PyResult<()> {
    briefs::janus(m)
}

#[cfg(feature = "cut_contract")]
#[pymodule(name = "cut_contract")]
fn populate_cut_contract(m: &Bound<'_, PyModule>) -> PyResult<()> {
    briefs::cut(m)
}

#[cfg(feature = "locale_pack")]
#[pymodule(name = "locale_pack")]
fn populate_locale_pack(m: &Bound<'_, PyModule>) -> PyResult<()> {
    briefs::locale(m)
}

#[cfg(feature = "decision_callable")]
#[pymodule(name = "decision_callable")]
fn populate_decision_callable(m: &Bound<'_, PyModule>) -> PyResult<()> {
    briefs::decision(m)
}

#[cfg(feature = "six_realm")]
#[pymodule(name = "six_realm")]
fn populate_six_realm(m: &Bound<'_, PyModule>) -> PyResult<()> {
    briefs::realms(m)
}

#[cfg(feature = "dossier_contract")]
#[pymodule(name = "dossier_contract")]
fn populate_dossier_contract(m: &Bound<'_, PyModule>) -> PyResult<()> {
    briefs::dossier(m)
}

#[cfg(any(
    test,
    feature = "karma_edge",
    feature = "planet_output",
    feature = "stage_receipt",
    feature = "approval",
    feature = "degradation",
    feature = "lock_registry"
))]
pub mod factory_models;

#[cfg(feature = "planet_output")]
#[pymodule(name = "planet_output")]
fn populate_planet_output(m: &Bound<'_, PyModule>) -> PyResult<()> {
    factory_models::planet_output(m)
}

#[cfg(feature = "stage_receipt")]
#[pymodule(name = "stage_receipt")]
fn populate_stage_receipt(m: &Bound<'_, PyModule>) -> PyResult<()> {
    factory_models::stage_receipt(m)
}

#[cfg(feature = "approval")]
#[pymodule(name = "approval")]
fn populate_approval(m: &Bound<'_, PyModule>) -> PyResult<()> {
    factory_models::approval(m)
}

#[cfg(feature = "degradation")]
#[pymodule(name = "degradation")]
fn populate_degradation(m: &Bound<'_, PyModule>) -> PyResult<()> {
    factory_models::degradation(m)
}

#[cfg(feature = "lock_registry")]
#[pymodule(name = "lock_registry")]
fn populate_lock_registry(m: &Bound<'_, PyModule>) -> PyResult<()> {
    factory_models::lock_registry(m)
}

#[cfg(any(test, feature = "state", feature = "edge_registry"))]
pub mod factory_graph;

#[cfg(feature = "state")]
#[pymodule(name = "state")]
fn populate_state(m: &Bound<'_, PyModule>) -> PyResult<()> {
    factory_graph::state(m)
}

#[cfg(feature = "edge_registry")]
#[pymodule(name = "edge_registry")]
fn populate_edge_registry(m: &Bound<'_, PyModule>) -> PyResult<()> {
    factory_graph::edges(m)
}

#[cfg(any(test, feature = "karma_edge"))]
pub mod factory_karma;

#[cfg(feature = "karma_edge")]
#[pymodule(name = "karma_edge")]
fn populate_karma_edge(m: &Bound<'_, PyModule>) -> PyResult<()> {
    factory_karma::karma_edge(m)
}

#[cfg(any(
    test,
    feature = "planet_output_builder",
    feature = "stage_receipt_builder"
))]
pub mod factory_builders;

#[cfg(feature = "planet_output_builder")]
#[pymodule(name = "planet_output_builder")]
fn populate_planet_output_builder(m: &Bound<'_, PyModule>) -> PyResult<()> {
    factory_builders::output_builder(m)
}

#[cfg(feature = "stage_receipt_builder")]
#[pymodule(name = "stage_receipt_builder")]
fn populate_stage_receipt_builder(m: &Bound<'_, PyModule>) -> PyResult<()> {
    factory_builders::stage_builder(m)
}

#[cfg(any(
    test,
    feature = "beat_plan",
    feature = "gate",
    feature = "parzifal_target_input"
))]
pub mod render_readiness;

#[cfg(feature = "beat_plan")]
#[pymodule(name = "beat_plan")]
fn populate_beat_plan(m: &Bound<'_, PyModule>) -> PyResult<()> {
    render_readiness::beat_plan(m)
}

#[cfg(feature = "gate")]
#[pymodule(name = "gate")]
fn populate_gate(m: &Bound<'_, PyModule>) -> PyResult<()> {
    render_readiness::gate(m)
}

#[cfg(feature = "parzifal_target_input")]
#[pymodule(name = "parzifal_target_input")]
fn populate_parzifal_target_input(m: &Bound<'_, PyModule>) -> PyResult<()> {
    render_readiness::target(m)
}

#[cfg(any(
    test,
    feature = "ares_narration_document_v1",
    feature = "reels_factory_progress_v1",
    feature = "reels_factory_failure_v1",
    feature = "provenance"
))]
pub mod reels_receipts;
#[cfg(any(
    test,
    feature = "star_reels_view_v1",
    feature = "storyboard_wire",
    feature = "factory_paid_budget_authority_v1",
    feature = "overnight_first_customer_v2",
    feature = "all_beat_video",
    feature = "artemis_product_lock_v1",
    feature = "ares_script_revision_v1",
    feature = "ares_create_script_v3",
    feature = "ares_create_script_v2",
    feature = "ares_create_story_v4",
    feature = "story_producer_seal_v4",
    feature = "script_generation_v1",
    feature = "ensemble_story_v1",
    feature = "story_script_review_v1",
    feature = "parzifal_identity_authority_v1",
    feature = "orpheus_voice_materialization_v1",
    feature = "element_lock_v3",
    feature = "janus_story_product_record_v4",
    feature = "ares_narration_document_v1",
    feature = "reels_factory_progress_v1",
    feature = "reels_factory_failure_v1",
    feature = "provenance"
))]
pub mod typed_fields;

#[cfg(feature = "ares_narration_document_v1")]
#[pymodule(name = "ares_narration_document_v1")]
fn populate_ares_narration_document_v1(m: &Bound<'_, PyModule>) -> PyResult<()> {
    reels_receipts::narration(m)?;
    typed_fields::finish_exports(m, include_str!("schema/ares_narration_document_v1.json"))
}

#[cfg(feature = "reels_factory_progress_v1")]
#[pymodule(name = "reels_factory_progress_v1")]
fn populate_reels_factory_progress_v1(m: &Bound<'_, PyModule>) -> PyResult<()> {
    reels_receipts::progress(m)?;
    typed_fields::finish_exports(m, include_str!("schema/reels_factory_progress_v1.json"))
}

#[cfg(feature = "reels_factory_failure_v1")]
#[pymodule(name = "reels_factory_failure_v1")]
fn populate_reels_factory_failure_v1(m: &Bound<'_, PyModule>) -> PyResult<()> {
    reels_receipts::failure(m)?;
    typed_fields::finish_exports(m, include_str!("schema/reels_factory_failure_v1.json"))
}

#[cfg(feature = "provenance")]
#[pymodule(name = "provenance")]
fn populate_provenance(m: &Bound<'_, PyModule>) -> PyResult<()> {
    reels_receipts::provenance(m)
}

#[cfg(any(
    test,
    feature = "script_contract",
    feature = "beat_personas",
    feature = "shot_list",
    feature = "ares_script_input"
))]
pub mod grammar;

#[cfg(feature = "script_contract")]
#[pymodule(name = "script_contract")]
fn populate_script_contract(m: &Bound<'_, PyModule>) -> PyResult<()> {
    grammar::script(m)
}

#[cfg(feature = "beat_personas")]
#[pymodule(name = "beat_personas")]
fn populate_beat_personas(m: &Bound<'_, PyModule>) -> PyResult<()> {
    grammar::personas(m)
}

#[cfg(feature = "shot_list")]
#[pymodule(name = "shot_list")]
fn populate_shot_list(m: &Bound<'_, PyModule>) -> PyResult<()> {
    grammar::shots(m)
}

#[cfg(feature = "ares_script_input")]
#[pymodule(name = "ares_script_input")]
fn populate_ares_script_input(m: &Bound<'_, PyModule>) -> PyResult<()> {
    grammar::ares(m)
}

#[cfg(any(
    test,
    feature = "element_lock_v3",
    feature = "janus_story_product_record_v4"
))]
pub mod evidence;

#[cfg(feature = "element_lock_v3")]
#[pymodule(name = "element_lock_v3")]
fn populate_element_lock_v3(m: &Bound<'_, PyModule>) -> PyResult<()> {
    evidence::element(m)?;
    typed_fields::finish_exports(m, include_str!("schema/element_lock_v3.json"))
}

#[cfg(feature = "janus_story_product_record_v4")]
#[pymodule(name = "janus_story_product_record_v4")]
fn populate_janus_story_product_record_v4(m: &Bound<'_, PyModule>) -> PyResult<()> {
    evidence::record(m)?;
    typed_fields::finish_exports(m, include_str!("schema/janus_story_product_record_v4.json"))
}

#[cfg(any(test, feature = "service_jwt"))]
pub mod auth;

#[cfg(feature = "service_jwt")]
#[pymodule(name = "service_jwt")]
fn populate_service_jwt(m: &Bound<'_, PyModule>) -> PyResult<()> {
    auth::register(m)
}

#[cfg(any(test, feature = "timeline_v2_payload"))]
pub mod timeline;

#[cfg(feature = "timeline_v2_payload")]
#[pymodule(name = "timeline_v2_payload")]
fn populate_timeline_v2_payload(m: &Bound<'_, PyModule>) -> PyResult<()> {
    timeline::install(m)
}

#[cfg(any(test, feature = "planet_io"))]
pub mod registry;

#[cfg(feature = "planet_io")]
#[pymodule(name = "planet_io")]
fn populate_planet_io(m: &Bound<'_, PyModule>) -> PyResult<()> {
    registry::install(m)
}

#[cfg(any(test, feature = "orpheus_voice_materialization_v1"))]
pub mod voice;

#[cfg(feature = "orpheus_voice_materialization_v1")]
#[pymodule(name = "orpheus_voice_materialization_v1")]
fn populate_orpheus_voice_materialization_v1(m: &Bound<'_, PyModule>) -> PyResult<()> {
    voice::install(m)?;
    typed_fields::finish_exports(
        m,
        include_str!("schema/orpheus_voice_materialization_v1.json"),
    )
}

#[cfg(any(test, feature = "parzifal_identity_authority_v1"))]
pub mod parzifal;

#[cfg(feature = "parzifal_identity_authority_v1")]
#[pymodule(name = "parzifal_identity_authority_v1")]
fn populate_parzifal_identity_authority_v1(m: &Bound<'_, PyModule>) -> PyResult<()> {
    parzifal::install(m)?;
    typed_fields::finish_exports(
        m,
        include_str!("schema/parzifal_identity_authority_v1.json"),
    )
}

#[cfg(any(test, feature = "planet_envelopes"))]
pub mod envelopes;

#[cfg(feature = "planet_envelopes")]
#[pymodule(name = "planet_envelopes")]
fn populate_planet_envelopes(m: &Bound<'_, PyModule>) -> PyResult<()> {
    envelopes::install(m)
}

#[cfg(any(test, feature = "story_script_review_v1"))]
pub mod story_review;

#[cfg(feature = "story_script_review_v1")]
#[pymodule(name = "story_script_review_v1")]
fn populate_story_script_review_v1(m: &Bound<'_, PyModule>) -> PyResult<()> {
    story_review::install(m)?;
    typed_fields::finish_exports(m, include_str!("schema/story_script_review_v1.json"))
}

#[cfg(any(test, feature = "element_locks"))]
pub mod element_locks;

#[cfg(feature = "element_locks")]
#[pymodule(name = "element_locks")]
fn populate_element_locks(m: &Bound<'_, PyModule>) -> PyResult<()> {
    element_locks::install(m)
}

#[cfg(any(test, feature = "parzifal_master_sheet"))]
pub mod sheets;

#[cfg(feature = "parzifal_master_sheet")]
#[pymodule(name = "parzifal_master_sheet")]
fn populate_parzifal_master_sheet(m: &Bound<'_, PyModule>) -> PyResult<()> {
    sheets::install(m)
}

#[cfg(any(test, feature = "envelope_validation"))]
pub mod validation;

#[cfg(feature = "envelope_validation")]
#[pymodule(name = "envelope_validation")]
fn populate_envelope_validation(m: &Bound<'_, PyModule>) -> PyResult<()> {
    validation::install(m)
}

#[cfg(any(test, feature = "edge_target_inputs"))]
pub mod edge_inputs;

#[cfg(feature = "edge_target_inputs")]
#[pymodule(name = "edge_target_inputs")]
fn populate_edge_target_inputs(m: &Bound<'_, PyModule>) -> PyResult<()> {
    edge_inputs::install(m)
}

#[cfg(any(test, feature = "ensemble_story_v1"))]
pub mod ensemble;

#[cfg(feature = "ensemble_story_v1")]
#[pymodule(name = "ensemble_story_v1")]
fn populate_ensemble_story_v1(m: &Bound<'_, PyModule>) -> PyResult<()> {
    ensemble::install(m)
}

#[cfg(any(test, feature = "script_generation_v1"))]
pub mod generation;

#[cfg(feature = "script_generation_v1")]
#[pymodule(name = "script_generation_v1")]
fn populate_script_generation_v1(m: &Bound<'_, PyModule>) -> PyResult<()> {
    generation::install(m)
}

#[cfg(any(test, feature = "story_producer_seal_v4"))]
pub mod producer_seal;

#[cfg(feature = "story_producer_seal_v4")]
#[pymodule(name = "story_producer_seal_v4")]
fn populate_story_producer_seal_v4(m: &Bound<'_, PyModule>) -> PyResult<()> {
    producer_seal::install(m)
}

#[cfg(any(test, feature = "ares_create_story_v4"))]
pub mod ares_story;

#[cfg(feature = "ares_create_story_v4")]
#[pymodule(name = "ares_create_story_v4")]
fn populate_ares_create_story_v4(m: &Bound<'_, PyModule>) -> PyResult<()> {
    ares_story::install(m)
}

#[cfg(any(test, feature = "target_sheet"))]
pub mod target_sheet;

#[cfg(feature = "target_sheet")]
#[pymodule(name = "target_sheet")]
fn populate_target_sheet(m: &Bound<'_, PyModule>) -> PyResult<()> {
    target_sheet::install(m)
}

#[cfg(any(test, feature = "ares_create_script_v2"))]
pub mod script_v2;

#[cfg(feature = "ares_create_script_v2")]
#[pymodule(name = "ares_create_script_v2")]
fn populate_ares_create_script_v2(m: &Bound<'_, PyModule>) -> PyResult<()> {
    script_v2::install(m)
}

#[cfg(test)]
mod model_cases;

#[cfg(any(test, feature = "ares_create_script_v3"))]
pub mod script_v3;

#[cfg(feature = "ares_create_script_v3")]
#[pymodule(name = "ares_create_script_v3")]
fn populate_ares_create_script_v3(m: &Bound<'_, PyModule>) -> PyResult<()> {
    script_v3::install(m)
}

#[cfg(any(
    test,
    feature = "ares_create_script_v2",
    feature = "ares_create_script_v3"
))]
mod script_common;

#[cfg(any(test, feature = "factory_paid_budget_authority_v1"))]
pub mod paid_authority;

#[cfg(feature = "factory_paid_budget_authority_v1")]
#[pymodule(name = "factory_paid_budget_authority_v1")]
fn populate_factory_paid_budget_authority_v1(m: &Bound<'_, PyModule>) -> PyResult<()> {
    paid_authority::install(m)
}

#[cfg(any(test, feature = "overnight_first_customer_v2"))]
pub mod overnight_v2;

#[cfg(feature = "overnight_first_customer_v2")]
#[pymodule(name = "overnight_first_customer_v2")]
fn populate_overnight_first_customer_v2(m: &Bound<'_, PyModule>) -> PyResult<()> {
    overnight_v2::install(m)
}

#[cfg(any(test, feature = "all_beat_video"))]
pub mod all_beat;

#[cfg(feature = "all_beat_video")]
#[pymodule(name = "all_beat_video")]
fn populate_all_beat_video(m: &Bound<'_, PyModule>) -> PyResult<()> {
    all_beat::install(m)
}

#[cfg(any(test, feature = "artemis_product_lock_v1"))]
pub mod artemis_lock;

#[cfg(feature = "artemis_product_lock_v1")]
#[pymodule(name = "artemis_product_lock_v1")]
fn populate_artemis_product_lock_v1(m: &Bound<'_, PyModule>) -> PyResult<()> {
    artemis_lock::install(m)
}

#[cfg(any(test, feature = "ares_script_revision_v1"))]
pub mod ares_revision;

#[cfg(feature = "ares_script_revision_v1")]
#[pymodule(name = "ares_script_revision_v1")]
fn populate_ares_script_revision_v1(m: &Bound<'_, PyModule>) -> PyResult<()> {
    ares_revision::install(m)
}

#[cfg(any(test, feature = "beat_coverage"))]
pub mod beat_coverage;

#[cfg(feature = "beat_coverage")]
#[pymodule(name = "beat_coverage")]
fn populate_beat_coverage(m: &Bound<'_, PyModule>) -> PyResult<()> {
    beat_coverage::install(m)
}

#[cfg(any(test, feature = "visual_materialization"))]
pub mod visual_materialization;

#[cfg(feature = "visual_materialization")]
#[pymodule(name = "visual_materialization")]
fn populate_visual_materialization(m: &Bound<'_, PyModule>) -> PyResult<()> {
    visual_materialization::install(m)
}

#[cfg(any(test, feature = "star_reels_view_v1"))]
pub mod star_view;
#[cfg(feature = "star_reels_view_v1")]
#[pymodule(name = "star_reels_view_v1")]
fn populate_star_view(m: &Bound<'_, PyModule>) -> PyResult<()> {
    star_view::install(m)
}

#[cfg(any(test, feature = "storyboard_wire"))]
#[path = "storyboard/digests.rs"]
pub mod storyboard_digests;
#[cfg(feature = "storyboard_wire")]
#[pymodule(name = "storyboard_two_stage_v1")]
fn populate_storyboard(m: &Bound<'_, PyModule>) -> PyResult<()> {
    storyboard_module::install(m)
}

#[cfg(any(test, feature = "storyboard_wire"))]
#[path = "storyboard/models.rs"]
mod storyboard_models;

#[cfg(any(test, feature = "storyboard_wire"))]
#[path = "storyboard/budget.rs"]
mod storyboard_budget;

#[cfg(any(test, feature = "storyboard_wire"))]
#[path = "storyboard/evidence.rs"]
mod storyboard_evidence;

#[cfg(any(test, feature = "storyboard_wire"))]
#[path = "storyboard/capabilities.rs"]
mod storyboard_capabilities;

#[cfg(any(test, feature = "storyboard_wire"))]
#[path = "storyboard/module.rs"]
mod storyboard_module;

#[cfg(test)]
#[path = "storyboard/tests.rs"]
mod storyboard_tests;
