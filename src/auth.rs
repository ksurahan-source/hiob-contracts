use crate::classes::{frozen_classes, instance_method};
use pyo3::{
    exceptions::PyValueError,
    prelude::*,
    types::{PyDict, PyInt, PyList, PyString, PyTuple},
};
type Obj<'p> = Bound<'p, PyAny>;
const MODULE: &str = "hiob_contracts.service_jwt";
const DENIED: &str = "PLANET_FORBIDDEN";
const UNAUTHORIZED: &str = "PLANET_UNAUTHORIZED";
const EXTRA: [&str; 7] = [
    "run_id",
    "node_id",
    "operation_id",
    "idempotency_key",
    "request_digest",
    "execution_digest",
    "dispatch_capability",
];
const FIELDS: [&str; 16] = [
    "iss",
    "sub",
    "aud",
    "scope",
    "workspace_id",
    "exp",
    "iat",
    "jti",
    "run_id",
    "node_id",
    "operation_id",
    "idempotency_key",
    "request_digest",
    "execution_digest",
    "dispatch_capability",
    "kid",
];
fn failure(py: Python<'_>, message: &str, code: &str) -> PyResult<PyErr> {
    let opts = PyDict::new(py);
    opts.set_item("code", code)?;
    Ok(PyErr::from_value(
        py.import(MODULE)?
            .getattr("ServiceJwtError")?
            .call((message,), Some(&opts))?,
    ))
}
fn wrapped(py: Python<'_>, err: PyErr, msg: &str, code: &str) -> PyResult<PyErr> {
    let exc = failure(py, msg, code)?;
    exc.set_cause(py, Some(err));
    Ok(exc)
}
#[pyfunction(signature=(obj,message,*,code="PLANET_UNAUTHORIZED"))]
fn error_init(obj: &Obj<'_>, message: &Obj<'_>, code: &str) -> PyResult<()> {
    obj.py()
        .get_type::<PyValueError>()
        .call_method1("__init__", (obj, message))?;
    obj.setattr("code", code)
}
#[pyfunction]
fn signing_secret(py: Python<'_>) -> PyResult<Obj<'_>> {
    let env = py.import(MODULE)?.getattr("os")?.getattr("environ")?;
    for key in [
        "HIOB_SERVICE_JWT_SECRET",
        "HIOB_PLANET_NODE_SECRET",
        "MODAL_DISPATCH_SECRET",
        "HIOB_WORKER_DISPATCH_SECRET",
    ] {
        let value = env.call_method1("get", (key,))?;
        if value.is_truthy()? {
            return value.call_method0("strip");
        }
    }
    Ok(PyString::new(py, "").into_any())
}
#[pyfunction]
fn has_scope(obj: &Obj<'_>, required: &Obj<'_>) -> PyResult<bool> {
    let scope = obj.getattr("scope")?;
    Ok(scope.contains("*")? || scope.contains("node:*:execute")? || scope.contains(required)?)
}
fn key_context<'p>(
    py: Python<'p>,
    secret: Option<&Obj<'p>>,
    key: Option<&Obj<'p>>,
    private: bool,
) -> PyResult<(Obj<'p>, &'static str, &'static str)> {
    if let Some(k) = key {
        let k = k.call_method0("strip")?;
        if !k.is_truthy()? {
            return Err(failure(
                py,
                if private {
                    "service JWT private key not configured"
                } else {
                    "service JWT public key not configured"
                },
                UNAUTHORIZED,
            )?);
        }
        return Ok((k, "EdDSA", "eddsa-v1"));
    }
    let k = match secret {
        Some(k) => k.clone(),
        None => py.import(MODULE)?.call_method0("signing_secret")?,
    }
    .call_method0("strip")?;
    if !k.is_truthy()? {
        return Err(failure(
            py,
            "service JWT secret not configured",
            UNAUTHORIZED,
        )?);
    }
    Ok((k, "HS256", "hs256-v1"))
}
#[pyfunction(signature=(*,secret,private_key))]
fn _signing_context<'p>(
    py: Python<'p>,
    secret: Option<&Obj<'p>>,
    private_key: Option<&Obj<'p>>,
) -> PyResult<(Obj<'p>, &'static str, &'static str)> {
    key_context(py, secret, private_key, true)
}
#[pyfunction(signature=(*,secret,public_key))]
fn _verification_context<'p>(
    py: Python<'p>,
    secret: Option<&Obj<'p>>,
    public_key: Option<&Obj<'p>>,
) -> PyResult<(Obj<'p>, &'static str, &'static str)> {
    key_context(py, secret, public_key, false)
}
#[pyfunction(signature=(jwt,payload,*,signing_key,algorithm,kid))]
fn _encode_service_payload<'p>(
    jwt: &Obj<'p>,
    payload: &Obj<'p>,
    signing_key: &Obj<'p>,
    algorithm: &str,
    kid: &str,
) -> PyResult<Obj<'p>> {
    let py = jwt.py();
    let headers = PyDict::new(py);
    headers.set_item("kid", kid)?;
    headers.set_item("typ", "JWT")?;
    let opts = PyDict::new(py);
    opts.set_item("headers", headers)?;
    opts.set_item("algorithm", algorithm)?;
    match jwt.call_method("encode", (payload, signing_key), Some(&opts)) {
        Err(e) if e.is_instance(py, &jwt.getattr("PyJWTError")?) => Err(wrapped(
            py,
            e,
            &format!("invalid service JWT {algorithm} signing key"),
            UNAUTHORIZED,
        )?),
        v => v,
    }
}
fn fallback_str<'p>(value: &Obj<'p>, default: &str) -> PyResult<Obj<'p>> {
    Ok(if value.is_truthy()? {
        value.str()?.into_any()
    } else {
        PyString::new(value.py(), default).into_any()
    })
}
fn default_text(s: &str) -> Py<PyAny> {
    Python::attach(|py| PyString::new(py, s).into_any().unbind())
}
fn default_number(n: i64) -> Py<PyAny> {
    Python::attach(|py| PyInt::new(py, n).into_any().unbind())
}
#[allow(clippy::too_many_arguments)]
#[pyfunction(signature=(*,audience,workspace_id,scopes,subject=default_text("hiob-star"),issuer=default_text("hiob-control-plane"),run_id=default_text(""),node_id=default_text(""),operation_id=default_text(""),idempotency_key=default_text(""),request_digest=default_text(""),execution_digest=default_text(""),dispatch_capability=default_text(""),jti=default_text(""),ttl_s=default_number(300),secret=None,private_key=None),text_signature="(*,audience,workspace_id,scopes,subject='hiob-star',issuer='hiob-control-plane',run_id='',node_id='',operation_id='',idempotency_key='',request_digest='',execution_digest='',dispatch_capability='',jti='',ttl_s=300,secret=None,private_key=None)" )]
fn mint_service_token<'p>(
    py: Python<'p>,
    audience: &Obj<'p>,
    workspace_id: &Obj<'p>,
    scopes: &Obj<'p>,
    subject: Py<PyAny>,
    issuer: Py<PyAny>,
    run_id: Py<PyAny>,
    node_id: Py<PyAny>,
    operation_id: Py<PyAny>,
    idempotency_key: Py<PyAny>,
    request_digest: Py<PyAny>,
    execution_digest: Py<PyAny>,
    dispatch_capability: Py<PyAny>,
    jti: Py<PyAny>,
    ttl_s: Py<PyAny>,
    secret: Option<&Obj<'p>>,
    private_key: Option<&Obj<'p>>,
) -> PyResult<Obj<'p>> {
    let m = py.import(MODULE)?;
    let jwt = py.import("jwt")?;
    let (key, algorithm, kid) = key_context(py, secret, private_key, true)?;
    let ttl = py.get_type::<PyInt>().call1((ttl_s,))?;
    let bi = py.import("builtins")?;
    let ttl = bi.call_method1("max", (30, bi.call_method1("min", (ttl, 300))?))?;
    let now = py
        .get_type::<PyInt>()
        .call1((m.getattr("time")?.call_method0("time")?,))?;
    let body = PyDict::new(py);
    body.set_item("iss", issuer)?;
    body.set_item("sub", subject)?;
    body.set_item("aud", audience)?;
    body.set_item("scope", py.get_type::<PyList>().call1((scopes,))?)?;
    body.set_item("workspace_id", fallback_str(workspace_id, "default")?)?;
    for (name, v) in EXTRA.iter().zip([
        run_id,
        node_id,
        operation_id,
        idempotency_key,
        request_digest,
        execution_digest,
        dispatch_capability,
    ]) {
        body.set_item(name, fallback_str(v.bind(py), "")?)?;
    }
    body.set_item(
        "jti",
        if !jti.bind(py).is_truthy()? {
            m.getattr("uuid")?.call_method0("uuid4")?.str()?
        } else {
            jti.bind(py).str()?
        },
    )?;
    body.set_item("iat", &now)?;
    body.set_item("exp", now.add(ttl)?)?;
    body.set_item("kid", kid)?;
    _encode_service_payload(jwt.as_any(), body.as_any(), &key, algorithm, kid)
}
#[pyfunction(signature=(kid,*,algorithm,expected_kid))]
fn _assert_expected_kid(
    py: Python<'_>,
    kid: &str,
    algorithm: &str,
    expected_kid: &str,
) -> PyResult<()> {
    if (algorithm == "EdDSA" || !kid.is_empty()) && kid != expected_kid {
        return Err(failure(py, "service JWT key id mismatch", UNAUTHORIZED)?);
    }
    Ok(())
}
#[pyfunction(signature=(jwt,token,*,algorithm,expected_kid))]
fn _verified_header(
    jwt: &Obj<'_>,
    token: &Obj<'_>,
    algorithm: &str,
    expected_kid: &str,
) -> PyResult<()> {
    let py = jwt.py();
    let header = match jwt.call_method1("get_unverified_header", (token,)) {
        Err(e) if e.is_instance(py, &jwt.getattr("PyJWTError")?) => {
            return Err(wrapped(py, e, "invalid service JWT header", UNAUTHORIZED)?)
        }
        r => r?,
    };
    if !header.call_method1("get", ("alg",))?.eq(algorithm)? {
        return Err(failure(py, "service JWT algorithm mismatch", UNAUTHORIZED)?);
    }
    let kid = fallback_str(&header.call_method1("get", ("kid",))?, "")?.extract::<String>()?;
    _assert_expected_kid(py, &kid, algorithm, expected_kid)
}
#[pyfunction(signature=(jwt,token,*,verification_key,algorithm,expected_audience,leeway_s))]
fn _decode_service_payload<'p>(
    jwt: &Obj<'p>,
    token: &Obj<'p>,
    verification_key: &Obj<'p>,
    algorithm: &str,
    expected_audience: &Obj<'p>,
    leeway_s: &Obj<'p>,
) -> PyResult<Obj<'p>> {
    let py = jwt.py();
    let kw = PyDict::new(py);
    kw.set_item("algorithms", PyList::new(py, [algorithm])?)?;
    kw.set_item("audience", expected_audience)?;
    kw.set_item("issuer", "hiob-control-plane")?;
    kw.set_item("leeway", leeway_s)?;
    let opts = PyDict::new(py);
    opts.set_item(
        "require",
        PyList::new(py, ["exp", "iat", "iss", "sub", "aud"])?,
    )?;
    kw.set_item("options", opts)?;
    match jwt.call_method("decode", (token, verification_key), Some(&kw)) {
        Ok(v) => Ok(v),
        Err(e) => {
            for (name, msg, code) in [
                ("ExpiredSignatureError", "service JWT expired", UNAUTHORIZED),
                (
                    "InvalidAudienceError",
                    "service JWT audience mismatch",
                    DENIED,
                ),
                (
                    "InvalidIssuerError",
                    "service JWT issuer mismatch",
                    UNAUTHORIZED,
                ),
                ("PyJWTError", "invalid service JWT", UNAUTHORIZED),
            ] {
                if e.is_instance(py, &jwt.getattr(name)?) {
                    return Err(wrapped(py, e, msg, code)?);
                }
            }
            Err(e)
        }
    }
}
#[pyfunction]
fn _service_scopes<'p>(value: &Obj<'p>) -> PyResult<Bound<'p, PyTuple>> {
    let py = value.py();
    if value.is_instance_of::<PyString>() {
        return py
            .get_type::<PyTuple>()
            .call1((value.call_method0("split")?,))?
            .cast_into()
            .map_err(Into::into);
    }
    let mut out = vec![];
    if value.is_truthy()? {
        for v in value.try_iter()? {
            out.push(v?.str()?);
        }
    }
    PyTuple::new(py, out)
}
#[pyfunction(signature=(data,name,default=""))]
fn _text_claim<'p>(data: &Obj<'p>, name: &str, default: &str) -> PyResult<Obj<'p>> {
    fallback_str(&data.call_method1("get", (name,))?, default)
}
#[pyfunction]
fn _integer_claim<'p>(data: &Obj<'p>, name: &str) -> PyResult<Obj<'p>> {
    let v = data.call_method1("get", (name,))?;
    if v.is_truthy()? {
        data.py().get_type::<PyInt>().call1((v,))
    } else {
        Ok(PyInt::new(data.py(), 0).into_any())
    }
}
#[pyfunction(signature=(data,*,expected_audience,expected_kid))]
fn _service_claims<'p>(
    data: &Obj<'p>,
    expected_audience: &str,
    expected_kid: &str,
) -> PyResult<Obj<'p>> {
    let py = data.py();
    let d = PyDict::new(py);
    for name in FIELDS {
        let value = match name {
            "scope" => _service_scopes(&data.call_method1("get", ("scope",))?)?.into_any(),
            "iat" | "exp" => _integer_claim(data, name)?,
            "kid" => _text_claim(data, name, expected_kid)?,
            "aud" => _text_claim(data, name, expected_audience)?,
            _ => _text_claim(data, name, "")?,
        };
        d.set_item(name, value)?;
    }
    py.import(MODULE)?
        .getattr("ServiceClaims")?
        .call((), Some(&d))
}
#[pyfunction(signature=(claims,*,required_scope,workspace_id))]
fn _assert_service_claim_requirements(
    claims: &Obj<'_>,
    required_scope: Option<&Obj<'_>>,
    workspace_id: Option<&Obj<'_>>,
) -> PyResult<()> {
    let py = claims.py();
    if let Some(scope) = required_scope {
        if scope.is_truthy()? && !claims.call_method1("has_scope", (scope,))?.is_truthy()? {
            return Err(failure(py, &format!("missing scope {scope}"), DENIED)?);
        }
    }
    if let Some(expected) = workspace_id {
        let actual = claims.getattr("workspace_id")?;
        if !actual.is_truthy()?
            || !actual.str()?.call_method0("strip")?.is_truthy()?
            || !actual.eq(expected.str()?)?
        {
            return Err(failure(py, "workspace_id claim mismatch", DENIED)?);
        }
    }
    Ok(())
}
#[allow(clippy::too_many_arguments)]
#[pyfunction(signature=(token,*,expected_audience,required_scope=None,workspace_id=None,secret=None,public_key=None,leeway_s=30))]
fn verify_service_token<'p>(
    py: Python<'p>,
    token: &Obj<'p>,
    expected_audience: &str,
    required_scope: Option<&Obj<'p>>,
    workspace_id: Option<&Obj<'p>>,
    secret: Option<&Obj<'p>>,
    public_key: Option<&Obj<'p>>,
    leeway_s: i64,
) -> PyResult<Obj<'p>> {
    let jwt = py.import("jwt")?;
    if !token.is_truthy()? || !token.call_method1("count", (".",))?.eq(2)? {
        return Err(failure(
            py,
            "missing or malformed service JWT",
            UNAUTHORIZED,
        )?);
    }
    let (key, algorithm, kid) = key_context(py, secret, public_key, false)?;
    _verified_header(jwt.as_any(), token, algorithm, kid)?;
    let data = _decode_service_payload(
        jwt.as_any(),
        token,
        &key,
        algorithm,
        &PyString::new(py, expected_audience).into_any(),
        &PyInt::new(py, leeway_s).into_any(),
    )?;
    let payload_kid = _text_claim(&data, "kid", "")?.extract::<String>()?;
    _assert_expected_kid(py, &payload_kid, algorithm, kid)?;
    let claims = _service_claims(&data, expected_audience, kid)?;
    _assert_service_claim_requirements(&claims, required_scope, workspace_id)?;
    Ok(claims)
}
#[pyfunction]
fn claims_to_dict<'p>(c: &Obj<'p>) -> PyResult<Bound<'p, PyDict>> {
    let py = c.py();
    let d = PyDict::new(py);
    for key in FIELDS {
        let v = c.getattr(key)?;
        d.set_item(
            key,
            if key == "scope" {
                py.get_type::<PyList>().call1((v,))?
            } else {
                v
            },
        )?;
    }
    Ok(d)
}
pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    for module in ["time", "uuid", "os"] {
        m.add(module, py.import(module)?)?;
    }
    let typing = py.import("typing")?;
    for n in ["Any", "Optional", "Sequence"] {
        m.add(n, typing.getattr(n)?)?;
    }
    m.add("dataclass", py.import("dataclasses")?.getattr("dataclass")?)?;
    for (n, v) in [
        ("_HS256_ALGORITHM", "HS256"),
        ("_HS256_KID", "hs256-v1"),
        ("_EDDSA_ALGORITHM", "EdDSA"),
        ("_EDDSA_KID", "eddsa-v1"),
        ("_KEY_ID_MISMATCH", "service JWT key id mismatch"),
    ] {
        m.add(n, v)?;
    }
    let attrs = PyDict::new(py);
    attrs.set_item("__module__", m.name()?)?;
    attrs.set_item(
        "__init__",
        instance_method(
            m,
            "ServiceJwtError",
            "__init__",
            wrap_pyfunction!(error_init, m)?.into_any(),
        )?,
    )?;
    m.add(
        "ServiceJwtError",
        py.import("builtins")?.call_method1(
            "type",
            ("ServiceJwtError", (py.get_type::<PyValueError>(),), attrs),
        )?,
    )?;
    frozen_classes(m, include_str!("schema/service_jwt.json"))?;
    m.getattr("ServiceClaims")?.setattr(
        "has_scope",
        instance_method(
            m,
            "ServiceClaims",
            "has_scope",
            wrap_pyfunction!(has_scope, m)?.into_any(),
        )?,
    )?;
    for f in [
        wrap_pyfunction!(signing_secret, m)?,
        wrap_pyfunction!(_signing_context, m)?,
        wrap_pyfunction!(_encode_service_payload, m)?,
        wrap_pyfunction!(mint_service_token, m)?,
        wrap_pyfunction!(_verification_context, m)?,
        wrap_pyfunction!(_assert_expected_kid, m)?,
        wrap_pyfunction!(_verified_header, m)?,
        wrap_pyfunction!(_decode_service_payload, m)?,
        wrap_pyfunction!(_service_scopes, m)?,
        wrap_pyfunction!(_text_claim, m)?,
        wrap_pyfunction!(_integer_claim, m)?,
        wrap_pyfunction!(_service_claims, m)?,
        wrap_pyfunction!(_assert_service_claim_requirements, m)?,
        wrap_pyfunction!(verify_service_token, m)?,
        wrap_pyfunction!(claims_to_dict, m)?,
    ] {
        m.add_function(f)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn workspace_scoped_calls_require_a_matching_nonblank_claim() {
        Python::attach(|py| -> PyResult<()> {
            let m = py.import(MODULE)?;
            let kw = PyDict::new(py);
            kw.set_item("expected_audience", "test-sdk")?;
            kw.set_item("expected_kid", "hs256-v1")?;
            let data = PyDict::new(py);
            data.set_item("scope", "read:test")?;
            for (actual, expected, allow) in [
                (None, "tenant", false),
                (Some(""), "tenant", false),
                (Some(" "), " ", false),
                (Some("other"), "tenant", false),
                (Some("tenant"), "tenant", true),
            ] {
                data.set_item("workspace_id", actual)?;
                let claims = m.call_method("_service_claims", (&data,), Some(&kw))?;
                let result = _assert_service_claim_requirements(
                    &claims,
                    Some(&PyString::new(py, "read:test").into_any()),
                    Some(&PyString::new(py, expected).into_any()),
                );
                if allow {
                    result?;
                } else {
                    let err = result.unwrap_err();
                    assert!(err.is_instance(py, &m.getattr("ServiceJwtError")?));
                    assert!(err.value(py).getattr("code")?.eq(DENIED)?);
                }
            }
            Ok(())
        })
        .unwrap();
    }
    #[test]
    fn sdk_issues_and_checks_ephemeral_hmac_and_ed25519_credentials() {
        Python::attach(|py| -> PyResult<()> {
            let m = py.import(MODULE)?;
            let ser = py.import("cryptography.hazmat.primitives.serialization")?;
            let key = py
                .import("cryptography.hazmat.primitives.asymmetric.ed25519")?
                .getattr("Ed25519PrivateKey")?
                .call_method0("generate")?;
            let pem = ser.getattr("Encoding")?.getattr("PEM")?;
            let private = key
                .call_method1(
                    "private_bytes",
                    (
                        &pem,
                        ser.getattr("PrivateFormat")?.getattr("PKCS8")?,
                        ser.call_method0("NoEncryption")?,
                    ),
                )?
                .call_method0("decode")?;
            let public = key
                .call_method0("public_key")?
                .call_method1(
                    "public_bytes",
                    (
                        &pem,
                        ser.getattr("PublicFormat")?
                            .getattr("SubjectPublicKeyInfo")?,
                    ),
                )?
                .call_method0("decode")?;
            let generated = py.import("secrets")?.call_method1("token_hex", (32,))?;
            for (sign_name, sign, verify_name, verify, expected_kid) in [
                ("secret", &generated, "secret", &generated, "hs256-v1"),
                ("private_key", &private, "public_key", &public, "eddsa-v1"),
            ] {
                let mint = PyDict::new(py);
                mint.set_item("audience", "sdk-test")?;
                mint.set_item("workspace_id", "test-workspace")?;
                mint.set_item("scopes", ["node:test:execute"])?;
                mint.set_item("jti", "fixture")?;
                mint.set_item("ttl_s", "600")?;
                mint.set_item(sign_name, sign)?;
                for k in EXTRA {
                    mint.set_item(k, k)?;
                }
                let token = m.call_method("mint_service_token", (), Some(&mint))?;
                let check = PyDict::new(py);
                check.set_item("expected_audience", "sdk-test")?;
                check.set_item("workspace_id", "test-workspace")?;
                check.set_item("required_scope", "node:test:execute")?;
                check.set_item(verify_name, verify)?;
                let claims = m.call_method("verify_service_token", (&token,), Some(&check))?;
                let dict = m.call_method1("claims_to_dict", (&claims,))?;
                assert_eq!(dict.len()?, 16);
                assert!(claims.getattr("kid")?.eq(expected_kid)?);
                assert_eq!(
                    claims.getattr("exp")?.extract::<i64>()?
                        - claims.getattr("iat")?.extract::<i64>()?,
                    300
                );
                for k in EXTRA {
                    assert!(dict.get_item(k)?.eq(k)?);
                }
                for (field, value) in [
                    ("expected_audience", "unrelated"),
                    ("workspace_id", "different"),
                    ("required_scope", "elsewhere"),
                ] {
                    let wrong = check.copy()?;
                    wrong.set_item(field, value)?;
                    let err = m
                        .call_method("verify_service_token", (&token,), Some(&wrong))
                        .unwrap_err();
                    assert!(err.value(py).getattr("code")?.eq(DENIED)?);
                }
            }
            Ok(())
        })
        .unwrap();
    }
}

#[cfg(test)]
mod legacy_verification {
    use super::*;

    #[test]
    fn verifies_legacy_claim_defaults_and_rejects_invalid_credentials() {
        Python::attach(|py| -> PyResult<()> {
            let m = py.import(MODULE)?;
            let jwt = py.import("jwt")?;
            let secret = py.import("secrets")?.call_method1("token_hex", (32,))?;
            let now = py.import("time")?.call_method0("time")?.extract::<f64>()? as i64;
            let base = PyDict::new(py);
            for (key, value) in [
                ("iss", "hiob-control-plane"),
                ("sub", "hiob-star"),
                ("aud", "hiob-ares"),
                ("scope", "node:*:execute node:ares:execute"),
                ("workspace_id", "ws-1"),
                ("jti", "fixture"),
            ] {
                base.set_item(key, value)?;
            }
            base.set_item("iat", now - 120)?;
            base.set_item("exp", now + 60)?;
            let opts = PyDict::new(py);
            opts.set_item("expected_audience", "hiob-ares")?;
            opts.set_item("secret", &secret)?;
            opts.set_item("leeway_s", 0)?;
            let encode = |data: Bound<'_, PyDict>| {
                jwt.call_method1("encode", (data.unbind(), &secret, "HS256"))
            };
            let verify =
                |token: &Py<PyAny>| m.call_method("verify_service_token", (token,), Some(&opts));
            let token = encode(base.clone())?.unbind();
            let claims = verify(&token)?;
            let dump = m.call_method1("claims_to_dict", (&claims,))?;
            for key in EXTRA {
                assert!(claims.getattr(key)?.eq("")? && dump.get_item(key)?.eq("")?);
            }
            assert!(claims
                .getattr("scope")?
                .eq(PyTuple::new(py, ["node:*:execute", "node:ares:execute"])?)?);
            for (raw, message) in [
                ("not-a-token", "missing or malformed"),
                ("a.b.c", "invalid service JWT header"),
            ] {
                assert!(verify(&PyString::new(py, raw).into_any().unbind())
                    .unwrap_err()
                    .to_string()
                    .contains(message));
            }
            for (field, value, message) in [
                ("iss", "wrong", "issuer mismatch"),
                ("kid", "another-id", "key id mismatch"),
            ] {
                let data = base.copy()?;
                data.set_item(field, value)?;
                let err = verify(&encode(data)?.unbind()).unwrap_err();
                assert!(
                    err.to_string().contains(message),
                    "unexpected {field} error: {err}"
                );
            }
            let expired = base.copy()?;
            expired.set_item("exp", now - 60)?;
            assert!(verify(&encode(expired)?.unbind())
                .unwrap_err()
                .to_string()
                .contains("expired"));
            opts.set_item(
                "secret",
                py.import("secrets")?.call_method1("token_hex", (32,))?,
            )?;
            assert!(verify(&token)
                .unwrap_err()
                .to_string()
                .contains("invalid service JWT"));
            opts.set_item("secret", &secret)?;
            opts.set_item("workspace_id", "different")?;
            assert!(verify(&token)
                .unwrap_err()
                .to_string()
                .contains("workspace_id claim mismatch"));
            opts.del_item("workspace_id")?;
            for (key, message) in [
                ("secret", "secret not configured"),
                ("public_key", "public key not configured"),
            ] {
                opts.set_item(key, "")?;
                assert!(verify(&token).unwrap_err().to_string().contains(message));
            }
            for (key, message) in [
                ("secret", "secret not configured"),
                ("private_key", "private key not configured"),
            ] {
                let mint = PyDict::new(py);
                mint.set_item("audience", "hiob-ares")?;
                mint.set_item("workspace_id", "ws")?;
                mint.set_item("scopes", ["node:read"])?;
                mint.set_item(key, "")?;
                assert!(m
                    .call_method("mint_service_token", (), Some(&mint))
                    .unwrap_err()
                    .to_string()
                    .contains(message));
            }
            for (alg, kid) in [("HS256", "hs256-v1"), ("EdDSA", "eddsa-v1")] {
                assert!(_assert_expected_kid(py, "another-id", alg, kid)
                    .unwrap_err()
                    .value(py)
                    .getattr("code")?
                    .eq(UNAUTHORIZED)?);
                let different = if alg == "HS256" { "EdDSA" } else { "HS256" };
                let headers = PyDict::new(py);
                headers.set_item("alg", different)?;
                let stub = py.import("unittest.mock")?.getattr("Mock")?.call0()?;
                stub.getattr("get_unverified_header")?
                    .setattr("return_value", headers)?;
                let err = _verified_header(&stub, token.bind(py), alg, kid).unwrap_err();
                assert!(err.to_string().contains("algorithm mismatch"));
            }
            let err = py.import("jwt")?.getattr("PyJWTError")?;
            let stub = py.import("unittest.mock")?.getattr("Mock")?.call0()?;
            stub.setattr("PyJWTError", &err)?;
            stub.getattr("encode")?
                .setattr("side_effect", err.call1(("simulated",))?)?;
            let actual =
                _encode_service_payload(&stub, base.as_any(), &secret, "HS256", "hs256-v1")
                    .unwrap_err()
                    .to_string();
            assert!(
                actual.contains("invalid service JWT HS256 signing key")
                    && !actual.contains(&secret.extract::<String>()?)
            );
            // Patch this module's os reference alone while verifying key precedence.
            let fake = py.import("types")?.getattr("SimpleNamespace")?.call0()?;
            let environment = PyDict::new(py);
            environment.set_item("HIOB_PLANET_NODE_SECRET", &secret)?;
            fake.setattr("environ", environment)?;
            let patcher = py
                .import("unittest.mock")?
                .getattr("patch")?
                .call_method1("object", (&m, "os", fake))?;
            patcher.call_method0("start")?;
            let recovered = signing_secret(py);
            patcher.call_method0("stop")?;
            assert!(recovered?.eq(&secret)?);
            Ok(())
        })
        .unwrap()
    }
}
