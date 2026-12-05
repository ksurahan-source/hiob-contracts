use pyo3::{
    prelude::*,
    types::{PyDict, PyList},
};

const MOD: &str = "hiob_contracts.storyboard_two_stage_v1";
type Obj<'p> = Bound<'p, PyAny>;

#[test]
fn storyboard_structural_regressions() {
    Python::attach(|py| {
        crate::model_cases::check(
            &py.import(MOD)?,
            include_str!("../../tests/native/storyboard-models.json"),
        )
    })
    .unwrap();
}

fn model<'p>(m: &Bound<'p, PyModule>, name: &str, value: &Obj<'p>) -> PyResult<Obj<'p>> {
    m.getattr(name)?.call_method1("model_validate", (value,))
}
fn allow(resolver: &Obj<'_>, method: &str, value: bool) -> PyResult<()> {
    resolver.getattr(method)?.setattr("return_value", value)
}
fn verify<'p>(m: &Bound<'p, PyModule>, wire: &Obj<'p>, resolver: &Obj<'p>) -> PyResult<Obj<'p>> {
    let resolution = model(m, "FactoryPaidBudgetResolutionV2", wire)?;
    let kwargs = PyDict::new(m.py());
    kwargs.set_item("at_utc", "2026-08-14T06:00:00Z")?;
    kwargs.set_item("resolver", resolver)?;
    resolution.call_method("from_verified", (), Some(&kwargs))
}

#[test]
fn storyboard_provider_authority_and_terminal_evidence() {
    Python::attach(|py| -> PyResult<()> {
        let m = py.import(MOD)?;
        let fixture = py.import("json")?.call_method1(
            "loads",
            (include_str!(
                "../../tests/native/storyboard-capabilities.json"
            ),),
        )?;
        let image = fixture.get_item("image")?;
        let scenes = fixture.get_item("scene")?;
        let resolver = py.import("unittest.mock")?.call_method0("Mock")?;
        let current = "is_current_approval";
        let completed = "is_verified_completed_operation";
        allow(&resolver, current, false)?;
        assert!(verify(&m, &image.get_item("resolution")?, &resolver).is_err());
        allow(&resolver, current, true)?;
        let image_auth = verify(&m, &image.get_item("resolution")?, &resolver)?;
        let params = PyDict::new(py);
        params.set_item("at_utc", "2026-08-14T06:00:00Z")?;
        params.set_item("resolver", &resolver)?;
        params.set_item("authority", &image_auth)?;
        for (key, cls) in [
            ("script_revision", "AresScriptRevisionV1"),
            ("plan_revision", "AresBeatPlanRevisionV1"),
            ("athena_receipt", "AthenaFramePlanReceiptV1"),
        ] {
            params.set_item(key, model(&m, cls, &image.get_item(key)?)?)?;
        }
        let image_request = m.getattr("StoryboardImageProviderRequestV1")?;
        let payload = image.get_item("payload")?;
        let cap = image_request.call_method("from_verified", (&payload,), Some(&params))?;
        let verified = m.call_method1(
            "require_verified_storyboard_image_provider_request_v1",
            (&cap,),
        )?;
        assert!(verified.eq(model(&m, "StoryboardImageProviderRequestV1", &payload)?)?);
        // The external resolver must still be current at provider admission.
        allow(&resolver, current, false)?;
        assert!(image_request
            .call_method("from_verified", (&payload,), Some(&params))
            .is_err());
        assert!(m
            .call_method1(
                "require_verified_storyboard_scene_video_request_v1",
                (&cap,)
            )
            .is_err());
        allow(&resolver, current, true)?;
        let historical = m.getattr("FactoryPaidOperationHistoricalEvidenceV2")?;
        let hist_params = PyDict::new(py);
        hist_params.set_item("resolver", &resolver)?;
        let hist = image.get_item("history")?;
        allow(&resolver, completed, false)?;
        assert!(historical
            .call_method("from_verified", (&hist,), Some(&hist_params))
            .is_err());
        allow(&resolver, completed, true)?;
        let past = historical.call_method("from_verified", (&hist,), Some(&hist_params))?;
        assert!(m
            .call_method1(
                "require_verified_storyboard_image_provider_request_v1",
                (&past,)
            )
            .is_err());
        let expected = m.call_method1(
            "require_verified_factory_paid_operation_historical_evidence_v2",
            (&past,),
        )?;
        assert!(expected.eq(model(
            &m,
            "FactoryPaidOperationHistoricalEvidenceV2",
            &hist
        )?)?);
        let replay = PyDict::new(py);
        replay.set_item("request", verified)?;
        replay.set_item("evidence", past)?;
        m.getattr("StoryboardImageProviderReceiptV1")?.call_method(
            "from_historical_evidence",
            (image.get_item("receipt")?,),
            Some(&replay),
        )?;

        let auth = verify(&m, &scenes.get_item("resolution")?, &resolver)?;
        let manifest = model(
            &m,
            "StoryboardExecutionManifestV1",
            &scenes.get_item("manifest")?,
        )?;
        let scene_set = model(
            &m,
            "StoryboardSceneVideoSetReceiptV1",
            &scenes.get_item("set")?,
        )?;
        let scene_request = m.getattr("StoryboardSceneVideoRequestV1")?;
        let scene_params = PyDict::new(py);
        scene_params.set_item("manifest", &manifest)?;
        scene_params.set_item("authority", &auth)?;
        scene_params.set_item("resolver", &resolver)?;
        scene_params.set_item("at_utc", "2026-08-14T06:00:00Z")?;
        let proofs = PyList::empty(py);
        for receipt in scene_set.getattr("scene_video_receipts")?.try_iter()? {
            let request = receipt?.getattr("request")?;
            let cap =
                scene_request.call_method("from_verified", (&request,), Some(&scene_params))?;
            assert!(m
                .call_method1(
                    "require_verified_storyboard_scene_video_request_v1",
                    (&cap,)
                )?
                .eq(&request)?);
            proofs.append(cap)?;
        }
        let proofs = proofs.to_tuple();
        assert!(scene_set
            .call_method1("binds", (&manifest, &auth, &proofs))?
            .is_truthy()?);
        let kw = PyDict::new(py);
        kw.set_item("manifest", &manifest)?;
        kw.set_item("authority", &auth)?;
        kw.set_item("operation_proofs", &proofs)?;
        let safe = m.getattr("StoryboardSceneVideoSetSummaryV1")?.call_method(
            "from_receipt",
            (&scene_set,),
            Some(&kw),
        )?;
        kw.set_item("scene_video_set_summary", safe)?;
        let factory = model(&m, "ReelsFactoryReceiptV3", &scenes.get_item("factory")?)?;
        let summary = m.getattr("ReelsFactoryCompletionSummaryV3")?.call_method(
            "from_receipt",
            (factory,),
            Some(&kw),
        )?;
        assert!(summary.eq(model(
            &m,
            "ReelsFactoryCompletionSummaryV3",
            &scenes.get_item("summary")?
        )?)?);
        allow(&resolver, current, false)?;
        assert!(scene_request
            .call_method(
                "from_verified",
                (scenes.get_item("payload")?,),
                Some(&scene_params)
            )
            .is_err());
        Ok(())
    })
    .unwrap();
}
