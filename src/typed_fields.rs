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
        return reference(m, &name.extract::<String>()?)?
            .call((), Some(node.get_item("kwargs")?.cast::<PyDict>()?));
    }
    if let Some(union) = d.get_item("union")? {
        return field_type(m, &union.get_item(0)?)?
            .call_method1("__or__", (field_type(m, &union.get_item(1)?)?,));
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
    if let Some(exports) = data.cast::<PyDict>()?.get_item("exports")? {
        m.add("__all__", exports)?;
    }
    data.get_item("classes")
}
pub(crate) fn model<'p>(
    m: &Bound<'p, PyModule>,
    specs: &Obj<'p>,
    name: &str,
    after: Option<(&str, Bound<'p, PyCFunction>)>,
    field_rule: Option<(&str, &str, &str, Bound<'p, PyCFunction>)>,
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
        fields.set_item("__base__", m.getattr(base.extract::<String>()?)?)?;
    }
    fields.set_item("__module__", m.name()?)?;
    fields.set_item("__doc__", s.get_item("doc")?)?;
    let validators = PyDict::new(py);
    if let Some((name_, field, mode, func)) = field_rule {
        let kw = PyDict::new(py);
        kw.set_item("mode", mode)?;
        let meth = instance_method(m, name, name_, func.into_any())?;
        let classmethod = py
            .import("builtins")?
            .call_method1("classmethod", (meth,))?;
        validators.set_item(
            name_,
            m.call_method("field_validator", (field,), Some(&kw))?
                .call1((classmethod,))?,
        )?;
    }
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
