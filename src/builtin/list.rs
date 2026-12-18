use super::*;

builtin! {
  List {
    name: "list",
    arity: BuiltinArity::Exact(1),
    call(payload) {
      let value = payload.arguments.into_iter().next().unwrap();

      Ok(match value {
        Value::List(items) => Value::List(items),
        Value::String(s) => Value::List(
          s.chars()
            .map(|c| Value::String(c.to_string()))
            .collect(),
        ),
        _ => Value::List(once(value).collect()),
      })
    }
  }
}
