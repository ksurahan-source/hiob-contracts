use crate::classes::instance_method;
use pyo3::prelude::*;
use pyo3::types::{PyCFunction, PyDict, PyTuple};
type Obj<'p> = Bound<'p, PyAny>;
pub(crate) fn imports(m: &Bound<'_, PyModule>, path: &str, names: &[&str]) -> PyResult<()> {
    let src = m.py().import(path)?;
    for &name in names {
        m.add(name, src.getattr(name)?)?;
    }
    Ok(())
}
fn reference<'p>(m: &Bound<'p, PyModule>, name: &str) -> PyResult<Obj<'p>> {
    match m.dict().get_item(name)? {
        Some(v) => Ok(v),
        None => m.py().import("builtins")?.getattr(name),
    }
}
fn field_type<'p>(m: &Bound<'p, PyModule>, node: &Obj<'p>) -> PyResult<Obj<'p>> {
    let d = node.cast::<PyDict>()?;
    let py = m.py();
    if let Some(name) = d.get_item("name")? {
        return reference(m, &name.extract::<String>()?);
    }
    if let Some(value) = d.get_item("value")? {
        return Ok(value);
    }
    if let Some(raw) = d.get_item("tuple")? {
        let mut values = Vec::new();
        for member in raw.try_iter()? {
            values.push(field_type(m, &member?)?);
        }
        return Ok(PyTuple::new(py, values)?.into_any());
    }
    if d.contains("ellipsis")? {
        return Ok(py.Ellipsis().into_bound(py));
    }
    if let Some(value) = d.get_item("mapping")? {
        return Ok(value);
    }
    if let Some(name) = d.get_item("constraint")? {
        let kwargs = node.get_item("kwargs")?.cast_into::<PyDict>()?.copy()?;
        if let Some(refs) = d.get_item("refs")? {
            for (key, name) in refs.cast::<PyDict>()? {
                kwargs.set_item(key, reference(m, &name.extract::<String>()?)?)?;
            }
        }
        return reference(m, &name.extract::<String>()?)?.call((), Some(&kwargs));
    }
    if let Some(union) = d.get_item("union")? {
        return py.import("operator")?.call_method1(
            "or_",
            (
                field_type(m, &union.get_item(0)?)?,
                field_type(m, &union.get_item(1)?)?,
            ),
        );
    }
    let typ = reference(m, &node.get_item("generic")?.extract::<String>()?)?;
    let mut args = Vec::new();
    for arg in node.get_item("args")?.try_iter()? {
        args.push(field_type(m, &arg?)?);
    }
    if args.len() == 1 {
        typ.get_item(&args[0])
    } else {
        typ.get_item(PyTuple::new(py, args)?)
    }
}
pub(crate) fn schema<'p>(m: &Bound<'p, PyModule>, raw: &str) -> PyResult<Obj<'p>> {
    let data = m.py().import("json")?.call_method1("loads", (raw,))?;
    for (k, e) in data.get_item("aliases")?.cast::<PyDict>()? {
        m.add(k.extract::<String>()?, field_type(m, &e)?)?;
    }
    data.get_item("classes")
}
pub(crate) fn finish_exports(m: &Bound<'_, PyModule>, schema: &str) -> PyResult<()> {
    let exports = m
        .py()
        .import("json")?
        .call_method1("loads", (schema,))?
        .get_item("exports")?;
    m.setattr("__all__", exports)
}
pub(crate) fn model<'p>(
    m: &Bound<'p, PyModule>,
    specs: &Obj<'p>,
    name: &str,
    after: Option<(&str, Bound<'p, PyCFunction>)>,
    field_rule: Option<(&str, &str, &str, Bound<'p, PyCFunction>)>,
) -> PyResult<Obj<'p>> {
    let validators = PyDict::new(m.py());
    if let Some((method, field, mode, func)) = field_rule {
        field_method(
            m,
            name,
            &validators,
            method,
            &[field],
            FieldMethod::Validate(mode),
            func,
        )?;
    }
    model_with_validators(m, specs, name, after, &validators)
}
pub(crate) enum FieldMethod<'a> {
    Validate(&'a str),
    Serialize,
}
pub(crate) fn field_method<'p>(
    m: &Bound<'p, PyModule>,
    class: &str,
    validators: &Bound<'p, PyDict>,
    method: &str,
    fields: &[&str],
    kind: FieldMethod<'_>,
    func: Bound<'p, PyCFunction>,
) -> PyResult<()> {
    let py = m.py();
    let kw = PyDict::new(py);
    let receiver = instance_method(m, class, method, func.into_any())?;
    let (decorator, receiver) = match kind {
        FieldMethod::Validate(mode) => {
            kw.set_item("mode", mode)?;
            (
                "field_validator",
                py.import("builtins")?
                    .call_method1("classmethod", (receiver,))?,
            )
        }
        FieldMethod::Serialize => {
            kw.set_item("when_used", "always")?;
            ("field_serializer", receiver)
        }
    };
    validators.set_item(
        method,
        m.call_method(decorator, PyTuple::new(py, fields)?, Some(&kw))?
            .call1((receiver,))?,
    )
}
pub(crate) fn model_with_validators<'p>(
    m: &Bound<'p, PyModule>,
    specs: &Obj<'p>,
    name: &str,
    after: Option<(&str, Bound<'p, PyCFunction>)>,
    validators: &Bound<'p, PyDict>,
) -> PyResult<Obj<'p>> {
    let py = m.py();
    let s = specs.get_item(name)?;
    let fields = PyDict::new(py);
    for (k, parts) in s.get_item("fields")?.cast::<PyDict>()? {
        fields.set_item(
            k,
            (
                field_type(m, &parts.get_item(0)?)?,
                field_type(m, &parts.get_item(1)?)?,
            ),
        )?;
    }
    if !s.get_item("config")?.is_none() {
        fields.set_item("__config__", field_type(m, &s.get_item("config")?)?)?;
    }
    if let Some(base) = s.cast::<PyDict>()?.get_item("base")? {
        if let Ok(name) = base.extract::<String>() {
            fields.set_item("__base__", m.getattr(name)?)?;
        } else {
            let names = base.extract::<Vec<String>>()?;
            let bases = names
                .into_iter()
                .map(|n| m.getattr(n))
                .collect::<PyResult<Vec<_>>>()?;
            fields.set_item("__base__", PyTuple::new(py, bases)?)?;
        }
    }
    fields.set_item("__module__", m.name()?)?;
    fields.set_item("__doc__", s.get_item("doc")?)?;
    if let Some((name_, func)) = after {
        let kw = PyDict::new(py);
        kw.set_item("mode", "after")?;
        validators.set_item(
            name_,
            m.call_method("model_validator", (), Some(&kw))?
                .call1((instance_method(m, name, name_, func.into_any())?,))?,
        )?;
    }
    fields.set_item("__validators__", validators)?;
    let cls = py
        .import("pydantic")?
        .call_method("create_model", (name,), Some(&fields))?;
    m.add(name, &cls)?;
    Ok(cls)
}
