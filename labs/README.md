# Run the labs

From the repository root, with Python 3 and stable Rust:

```sh
python3 examples/python/contexts.py --test
rustc --edition=2021 -D warnings --test examples/rust/contexts.rs -o /tmp/sowa-contexts-test
/tmp/sowa-contexts-test
rustc --edition=2021 -D warnings examples/rust/contexts.rs -o /tmp/sowa-contexts
/tmp/sowa-contexts
python3 examples/python/projection.py --test
rustc --edition=2021 -D warnings --test examples/rust/projection.rs -o /tmp/sowa-projection-test
/tmp/sowa-projection-test
rustc --edition=2021 -D warnings examples/rust/projection.rs -o /tmp/sowa-projection
/tmp/sowa-projection
```

These deliberately small models isolate explicit import boundaries and consistent variable bindings. They are teaching examples, not implementations of Sowa’s complete formalisms.