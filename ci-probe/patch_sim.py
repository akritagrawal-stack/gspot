# On the runner only: lets the probe say what the pretend model answers.
p = "tests/google-docs/src/lib.rs"
s = open(p, encoding="utf-8").read()
old = "pub fn answer_for(text: &str) -> String {\n"
new = ('pub static PROBE: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);\n    ' + old
       + '        if let Some(a) = PROBE.lock().unwrap().clone() { return a; }\n')
assert s.count(old) == 1
open(p, "w", encoding="utf-8").write(s.replace(old, new))
