// The builder's own probe: it prints what a person would get and asserts nothing.
use gspot_google_docs_tests::{
    commands::{replace_range, run_feature_inner, AppHandle, HostDoc, HostState, MadeFor, Shared, State, PROBE},
    uia::Element,
    world::{desk, docs_clipboard_html, new_desk, Block, Kind, Page, SPAN},
};
use serde_json::{json, Value};
use std::sync::{Arc, Mutex};

fn docs(text: &str, blocks: &[Block], html: Option<String>) -> Page {
    Page { window: 1, kind: Kind::Drawn, above: vec!["", "about:blank", "https://docs.google.com/document/d/1aBcD/edit"], text: text.into(), highlight: (0, text.len()), password: false, view_only: false, copy_takes: 30, paste_takes: 40, stopped_programs: 0, waits_for_owner: 0, grabbed_after_copy: 0, grabbed_after_paste: 0, html, copy_adds: ("", ""), blocks: blocks.to_vec(), reselect_after_paste: None }
}
fn look() -> Shared {
    let doc = HostDoc { id: "box0".into(), active: true, ..Default::default() };
    Arc::new(Mutex::new(HostState { doc: Some(doc), element: Some(Element::of(0)), ..Default::default() }))
}
fn start(shared: &Shared) -> Result<Value, String> {
    let mut f = std::pin::pin!(run_feature_inner(&AppHandle, shared, "paraphrase", json!({})));
    loop {
        if let std::task::Poll::Ready(v) = std::future::Future::poll(f.as_mut(), &mut std::task::Context::from_waker(std::task::Waker::noop())) {
            return v;
        }
    }
}
fn formats() -> Vec<String> {
    let d = desk();
    d.clip.iter().map(|(f, b)| format!("{} ({} bytes)", d.names.get(f).cloned().unwrap_or(f.to_string()), b.len())).filter(|n| !n.starts_with("Exclude")).collect()
}
/// Run the tool, then press Replace on what the panel shows.
fn person(case: &str, page: Page, answer: &str, clipboard: &[(&str, usize)]) {
    let text = page.text.clone();
    new_desk(vec![page]);
    {
        let mut d = desk();
        let items = clipboard.iter().map(|(n, len)| (n.parse().unwrap_or_else(|_| d.register(n)), vec![b'x'; *len])).collect();
        d.set_clip(items);
    }
    *PROBE.lock().unwrap() = Some(answer.into());
    println!("\nPROBE {case}\n  document  {text:?}\n  model     {answer:?}\n  clipboard {:?}", formats());
    let shared = look();
    let out = match start(&shared) {
        Ok(out) => out,
        Err(e) => return println!("  tool      refused: {e}"),
    };
    println!("  warning   {}", out["replace_note"]);
    println!("  panel     {}", out["rewritten"]);
    let made_for: MadeFor = serde_json::from_value(json!({"doc": "box0", "text": "", "start": 0, "end": 0})).unwrap();
    let said = replace_range(AppHandle, State(&shared), 0, 0, out["rewritten"].as_str().unwrap().into(), Some(out["original"].as_str().unwrap().into()), made_for).map(|_| ());
    desk().pass(3_000);
    println!("  Replace   {said:?}");
    println!("  document  {:?}", desk().pages[0].text);
    println!("  clipboard {:?}", formats());
    for paste in &desk().pasted {
        for (name, bytes) in paste.iter().filter(|(n, _)| n == "HTML Format") {
            let html = String::from_utf8_lossy(bytes);
            println!("  pasted {name}: {:?}", html.find("<html>").map_or(&*html, |at| &html[at..]));
        }
    }
}

#[test]
fn probe() {
    let two = [Block::Para, Block::Para];
    person("1 two paragraphs", docs("One line.\nTwo line.", &two, None), "Uno line.\nDos line.", &[("13", 5)]);
    person("2 heading and paragraph", docs("Title\nThe text under it.", &[Block::Heading(2), Block::Para], None), "Name\nThe words under it.", &[("13", 5)]);
    person("2b two paragraphs, no heading", docs("Title\nThe text under it.", &two, None), "Name\nThe words under it.", &[("13", 5)]);
    person("3 Shift+Enter only, one line fewer", docs("A\u{b}B\u{b}C", &[Block::Para], None), "A B\nC", &[("13", 5)]);
    person("4a answer only adds an empty line", docs("First line.\nSecond line.", &two, None), "First line.\n\nSecond line.", &[("13", 5)]);
    person("4b words change and an empty line is added", docs("First line.\nSecond line.", &two, None), "First words.\n\nSecond words.", &[("13", 5)]);
    person("5 clipboard with only OLE's two notes", docs("Some words.", &[Block::Para], None), "Other words.", &[("DataObject", 8), ("Ole Private Data", 120)]);
    let items = [Block::Item(1), Block::Item(1)];
    person("6 list items, the simulator's own HTML", docs("one\ntwo", &items, None), "uno\ndos", &[("13", 5)]);
    // ASSUMED shape, not measured in Google Docs: space above the first item and below the last.
    let p = |top: u8, bottom: u8, weight: &str, words: &str| format!("<li dir=\"ltr\" aria-level=\"1\"><p dir=\"ltr\" style=\"line-height:1.38;margin-top:{top}pt;margin-bottom:{bottom}pt;\"><span style=\"{SPAN}{weight}\">{words}</span></p></li>");
    let margins = docs_clipboard_html(&format!("<ul>{}{}</ul>", p(12, 0, "", "one"), p(0, 12, "", "two")));
    person("6b list items, ASSUMED margins", docs("one\ntwo", &items, Some(margins)), "uno\ndos", &[("13", 5)]);
    let bold = docs_clipboard_html(&format!("<ul>{}{}</ul>", p(12, 0, "", "one"), p(0, 12, "font-weight:700;", "two")));
    person("6c list items, one bold, ASSUMED margins", docs("one\ntwo", &items, Some(bold)), "uno\ndos", &[("13", 5)]);
}
