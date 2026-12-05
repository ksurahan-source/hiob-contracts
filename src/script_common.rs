use pyo3::{
    exceptions::PyValueError,
    prelude::*,
    types::{PyDict, PyList, PySet, PyTuple},
};
type Obj<'p> = Bound<'p, PyAny>;
const REV: &str = "hiob_contracts.ares_script_revision_v1";
pub(crate) fn check(ok: bool, msg: impl Into<String>) -> PyResult<()> {
    if ok {
        Ok(())
    } else {
        Err(PyValueError::new_err(msg.into()))
    }
}
pub(crate) fn seals(module: &str, obj: &Obj<'_>, field: &str, msg: &str) -> PyResult<()> {
    let kw = PyDict::new(obj.py());
    kw.set_item("exclude", PySet::new(obj.py(), [field])?)?;
    check(
        obj.getattr(field)?
            .eq(obj.py().import(module)?.call_method(
                "canonical_contract_digest_v1",
                (obj,),
                Some(&kw),
            )?)?,
        msg,
    )
}
pub(crate) fn ordered(segments: &Obj<'_>, message: &str) -> PyResult<()> {
    for (i, v) in segments.try_iter()?.enumerate() {
        check(v?.getattr("beat_index")?.eq(i)?, message)?;
    }
    Ok(())
}
pub(crate) fn sha<'p>(d: &Obj<'p>) -> PyResult<Obj<'p>> {
    d.py()
        .import("hiob_contracts.factory")?
        .call_method1("sha256_digest", (d,))
}
#[pyfunction]
pub(crate) fn to_tuple<'p>(_cls: &Obj<'p>, value: &Obj<'p>) -> PyResult<Obj<'p>> {
    if value.is_instance_of::<PyList>() {
        value.py().get_type::<PyTuple>().call1((value,))
    } else {
        Ok(value.clone())
    }
}
#[pyfunction]
pub(crate) fn pronunciation<'p>(_cls: &Obj<'p>, value: &Obj<'p>) -> PyResult<Obj<'p>> {
    value.py().import(REV)?.call_method1(
        "_FrozenMapping",
        (value.py().get_type::<PyDict>().call1((value,))?,),
    )
}
#[pyfunction]
pub(crate) fn serialize<'p>(_obj: &Obj<'p>, value: &Obj<'p>) -> PyResult<Obj<'p>> {
    value
        .py()
        .import(REV)?
        .call_method1("_json_value", (value,))
}
