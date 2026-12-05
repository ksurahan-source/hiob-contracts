use pyo3::prelude::*;
use pyo3::types::{PyDict, PyList, PyTuple};

pub fn frozen_classes(m: &Bound<'_, PyModule>, schema: &str) -> PyResult<()> {
    let py = m.py();
    let dc = py.import("dataclasses")?;
    let builtins = py.import("builtins")?;
    let specs = py
        .import("json")?
        .call_method1("loads", (schema,))?
        .cast_into::<PyDict>()?;
    for (name, spec) in specs.iter() {
        let fields = PyList::empty(py);
        for field in spec.get_item("fields")?.try_iter()? {
            let field = field?;
            let n = field.get_item(0)?;
            let ty = field.get_item(1)?;
            if field.len()? == 2 {
                fields.append((n, ty))?;
                continue;
            }
            let default = field.get_item(2)?;
            if let Ok(d) = default.cast::<PyDict>() {
                let kw = PyDict::new(py);
                let factory = d
                    .get_item("factory")?
                    .expect("class schema factory")
                    .extract::<String>()?;
                kw.set_item("default_factory", builtins.getattr(factory)?)?;
                fields.append((n, ty, dc.call_method("field", (), Some(&kw))?))?;
            } else {
                fields.append((n, ty, default))?;
            }
        }
        let kw = PyDict::new(py);
        kw.set_item("frozen", true)?;
        let c = dc.call_method("make_dataclass", (&name, fields), Some(&kw))?;
        c.setattr("__module__", m.name()?)?;
        let doc = spec.get_item("doc")?;
        if !doc.is_none() {
            c.setattr("__doc__", doc)?;
        }
        m.add(name.cast_into::<pyo3::types::PyString>()?, c)?;
    }
    Ok(())
}

pub fn literal<'py>(py: Python<'py>, values: &[&str]) -> PyResult<Bound<'py, PyAny>> {
    py.import("typing")?
        .getattr("Literal")?
        .get_item(PyTuple::new(py, values)?)
}

pub fn instance_method<'py>(func: Bound<'py, PyAny>) -> PyResult<Bound<'py, PyAny>> {
    func.py()
        .import("functools")?
        .call_method1("partialmethod", (func,))
}

pub fn namespaces<'py>(
    module: &Bound<'py, PyModule>,
    name: &str,
    base: &Bound<'py, PyAny>,
    ns: &Bound<'py, PyDict>,
) -> PyResult<Bound<'py, PyAny>> {
    ns.set_item("__module__", module.name()?)?;
    let c = module
        .py()
        .import("builtins")?
        .call_method1("type", (name, (base,), ns))?;
    module.add(name, &c)?;
    Ok(c)
}
